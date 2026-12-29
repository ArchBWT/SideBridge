use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const DEFAULT_CLIP_PORT: u16 = 14244;
pub const MAX_TRANSFER_BYTES: u64 = 256 * 1024 * 1024; // 256 MB cap

#[derive(Debug, Clone)]
pub struct ClipboardSyncState {
    pub enabled: bool,
    pub peer_ip: String,
    pub port: u16,
    pub listening: bool,
    pub last_event: String,
    pub last_received_hash: u64,
    pub last_seen_hash: u64,
    pub received_dir: PathBuf,
}

#[derive(Clone)]
pub struct ClipboardSyncHandle {
    pub inner: Arc<Mutex<ClipboardSyncState>>,
}

impl ClipboardSyncHandle {
    pub fn new(peer_ip: String) -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let received_dir = home.join("Downloads/SideBridge");
        Self {
            inner: Arc::new(Mutex::new(ClipboardSyncState {
                enabled: true,
                peer_ip,
                port: DEFAULT_CLIP_PORT,
                listening: false,
                last_event: "Idle — waiting for copy events".to_string(),
                last_received_hash: 0,
                last_seen_hash: 0,
                received_dir,
            })),
        }
    }

    pub fn snapshot(&self) -> ClipboardSyncState {
        self.inner.lock().unwrap().clone()
    }

    pub fn set_enabled(&self, enabled: bool) {
        if let Ok(mut s) = self.inner.lock() {
            s.enabled = enabled;
            s.last_event = if enabled {
                "Clipboard sync enabled".to_string()
            } else {
                "Clipboard sync paused".to_string()
            };
        }
    }

    pub fn toggle_enabled(&self) -> bool {
        if let Ok(mut s) = self.inner.lock() {
            s.enabled = !s.enabled;
            let on = s.enabled;
            s.last_event = if on {
                "Clipboard sync enabled".to_string()
            } else {
                "Clipboard sync paused".to_string()
            };
            on
        } else {
            false
        }
    }

    pub fn set_peer_ip(&self, ip: String) {
        if let Ok(mut s) = self.inner.lock() {
            s.peer_ip = ip;
        }
    }

    pub fn open_received_dir(&self) -> Result<(), String> {
        let dir = self.snapshot().received_dir;
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        #[cfg(target_os = "macos")]
        let cmd = "open";
        #[cfg(not(target_os = "macos"))]
        let cmd = "xdg-open";
        Command::new(cmd)
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub fn hash_bytes(data: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    h.finish()
}

pub fn encode_file_uri(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut out = String::from("file://");
    for b in raw.as_bytes() {
        let keep = matches!(
            *b,
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~'
        );
        if keep {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

pub fn decode_file_uri(uri: &str) -> Option<PathBuf> {
    let trimmed = uri.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let rest = trimmed.strip_prefix("file://")?;
    let path_part = if let Some(after_host) = rest.strip_prefix("localhost/") {
        format!("/{after_host}")
    } else if rest.starts_with('/') {
        rest.to_string()
    } else {
        return None;
    };

    let bytes = path_part.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
            if let Ok(val) = u8::from_str_radix(hex, 16) {
                decoded.push(val);
                i += 3;
                continue;
            }
        }
        decoded.push(bytes[i]);
        i += 1;
    }
    let s = String::from_utf8(decoded).ok()?;
    Some(PathBuf::from(s))
}

fn dir_size(path: &Path, limit: u64) -> u64 {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if meta.is_file() {
        return meta.len();
    }
    if meta.is_dir() {
        let mut total = 0u64;
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                total = total.saturating_add(dir_size(&entry.path(), limit));
                if total > limit {
                    return total;
                }
            }
        }
        return total;
    }
    0
}

pub fn pack_paths_to_tar(paths: &[PathBuf]) -> Result<Vec<u8>, String> {
    if paths.is_empty() {
        return Err("No paths to pack".to_string());
    }
    let mut total_size = 0u64;
    for p in paths {
        if !p.exists() {
            return Err(format!("Path does not exist: {}", p.display()));
        }
        total_size = total_size.saturating_add(dir_size(p, MAX_TRANSFER_BYTES));
        if total_size > MAX_TRANSFER_BYTES {
            return Err("Selection exceeds 256 MB clipboard transfer limit".to_string());
        }
    }

    let mut cmd = Command::new("tar");
    cmd.arg("-cf").arg("-");
    for p in paths {
        let parent = p.parent().unwrap_or_else(|| Path::new("/"));
        let name = p
            .file_name()
            .ok_or_else(|| format!("Invalid path: {}", p.display()))?;
        cmd.arg("-C").arg(parent).arg(name);
    }

    let out = cmd.output().map_err(|e| format!("tar pack failed: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "tar exited with error: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    if out.stdout.len() as u64 > MAX_TRANSFER_BYTES {
        return Err("Archive exceeds 256 MB limit".to_string());
    }
    Ok(out.stdout)
}

pub fn extract_tar_to_dir(tar_bytes: &[u8], dest: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let mut child = Command::new("tar")
        .args(["-xf", "-", "-C"])
        .arg(dest)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("tar extract spawn failed: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(tar_bytes)
            .map_err(|e| format!("tar stdin write failed: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("tar wait failed: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "tar extract error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let mut items = Vec::new();
    for entry in fs::read_dir(dest).map_err(|e| e.to_string())?.flatten() {
        items.push(entry.path());
    }
    items.sort();
    Ok(items)
}

fn format_bytes(n: usize) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

fn set_local_text_clipboard(text: &[u8]) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    let mut child = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = text;
        return Err("Unsupported OS".to_string());
    }

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text).map_err(|e| e.to_string())?;
    }
    let _ = child.wait();
    Ok(())
}

fn set_local_files_clipboard(paths: &[PathBuf]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        let mut uri_list = String::new();
        for p in paths {
            uri_list.push_str(&encode_file_uri(p));
            uri_list.push_str("\r\n");
        }
        let mut child = Command::new("wl-copy")
            .args(["--type", "text/uri-list"])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(uri_list.as_bytes())
                .map_err(|e| e.to_string())?;
        }
        let _ = child.wait();
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let json_paths = serde_json::to_string(
            &paths
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<_>>(),
        )
        .map_err(|e| e.to_string())?;
        let script = format!(
            r#"ObjC.import('AppKit');
const paths = {json_paths};
const pb = $.NSPasteboard.generalPasteboard;
pb.clearContents;
const urls = $.NSMutableArray.alloc.init;
for (const p of paths) {{
  urls.addObject($.NSURL.fileURLWithPath(p));
}}
pb.writeObjects(urls);"#
        );
        let status = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", &script])
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("macOS NSPasteboard writeObjects failed".to_string())
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = paths;
        Err("Unsupported OS".to_string())
    }
}

enum LocalClipboardPayload {
    Text(Vec<u8>),
    Files(Vec<PathBuf>),
}

fn read_local_clipboard() -> Option<LocalClipboardPayload> {
    #[cfg(target_os = "linux")]
    {
        let types_out = Command::new("wl-paste")
            .arg("--list-types")
            .output()
            .ok()?;
        if !types_out.status.success() {
            return None;
        }
        let types = String::from_utf8_lossy(&types_out.stdout);
        if types.lines().any(|l| l.trim() == "text/uri-list") {
            let uri_out = Command::new("wl-paste")
                .args(["--type", "text/uri-list"])
                .output()
                .ok()?;
            if uri_out.status.success() {
                let text = String::from_utf8_lossy(&uri_out.stdout);
                let paths: Vec<PathBuf> = text
                    .lines()
                    .filter_map(decode_file_uri)
                    .filter(|p| p.exists())
                    .collect();
                if !paths.is_empty() {
                    return Some(LocalClipboardPayload::Files(paths));
                }
            }
        }
        if types
            .lines()
            .any(|l| l.trim().starts_with("text/plain") || l.trim() == "UTF8_STRING")
        {
            let text_out = Command::new("wl-paste")
                .arg("--no-newline")
                .output()
                .ok()?;
            if text_out.status.success() && !text_out.stdout.is_empty() {
                return Some(LocalClipboardPayload::Text(text_out.stdout));
            }
        }
        None
    }

    #[cfg(target_os = "macos")]
    {
        let script = r#"ObjC.import('AppKit');
const pb = $.NSPasteboard.generalPasteboard;
const classes = $.NSArray.arrayWithObject($.NSURL);
const opts = $.NSDictionary.dictionaryWithObjectForKey(true, $.NSPasteboardURLReadingFileURLsOnlyKey);
const objs = pb.readObjectsForClassesOptions(classes, opts);
if (objs && objs.count > 0) {
  const arr = [];
  for (let i = 0; i < objs.count; i++) {
    arr.push(ObjC.unwrap(objs.objectAtIndex(i).path));
  }
  JSON.stringify({ kind: "files", paths: arr });
} else {
  const s = pb.stringForType($.NSPasteboardTypeString);
  if (s && ObjC.unwrap(s).length > 0) {
    JSON.stringify({ kind: "text", text: ObjC.unwrap(s) });
  } else {
    "";
  }
}"#;
        let out = Command::new("osascript")
            .args(["-l", "JavaScript", "-e", script])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let raw = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if raw.is_empty() {
            return None;
        }
        let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
        match v["kind"].as_str()? {
            "files" => {
                let paths: Vec<PathBuf> = v["paths"]
                    .as_array()?
                    .iter()
                    .filter_map(|p| p.as_str().map(PathBuf::from))
                    .filter(|p| p.exists())
                    .collect();
                if paths.is_empty() {
                    None
                } else {
                    Some(LocalClipboardPayload::Files(paths))
                }
            }
            "text" => {
                let text = v["text"].as_str()?;
                Some(LocalClipboardPayload::Text(text.as_bytes().to_vec()))
            }
            _ => None,
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

fn post_to_peer(peer_ip: &str, port: u16, path: &str, body: &[u8], item_name: &str) -> Result<(), String> {
    let addr = format!("{peer_ip}:{port}");
    let mut stream = TcpStream::connect_timeout(
        &addr.parse().map_err(|e| format!("Invalid peer addr {addr}: {e}"))?,
        Duration::from_millis(800),
    )
    .map_err(|e| format!("Peer unreachable ({addr}): {e}"))?;
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));

    let header = format!(
        "POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Length: {}\r\nX-Item-Name: {}\r\nConnection: close\r\n\r\n",
        body.len(),
        item_name.replace(['\r', '\n'], " ")
    );
    stream
        .write_all(header.as_bytes())
        .map_err(|e| e.to_string())?;
    stream.write_all(body).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;

    let mut resp = [0u8; 64];
    let n = stream.read(&mut resp).unwrap_or(0);
    let head = String::from_utf8_lossy(&resp[..n]);
    if head.contains("200") {
        Ok(())
    } else {
        Err(format!("Peer rejected transfer: {}", head.trim()))
    }
}

fn handle_client(mut stream: TcpStream, handle: &ClipboardSyncHandle) {
    let peer_ip = stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_default();
    if peer_ip != "127.0.0.1" && !peer_ip.starts_with("192.168.1.") {
        let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
        return;
    }

    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let mut reader = BufReader::new(stream.try_clone().unwrap());

    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    let mut content_len: usize = 0;
    let mut item_name = String::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_len = v.trim().parse().unwrap_or(0);
            } else if k.eq_ignore_ascii_case("x-item-name") {
                item_name = v.trim().to_string();
            }
        }
    }

    if method == "GET" && path == "/clip/health" {
        let body = b"sidebridge-clipboard";
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        let _ = stream.write_all(body);
        return;
    }

    if content_len as u64 > MAX_TRANSFER_BYTES {
        let _ = stream.write_all(b"HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\n\r\n");
        return;
    }

    let mut body = vec![0u8; content_len];
    if content_len > 0 && reader.read_exact(&mut body).is_err() {
        let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
        return;
    }

    let enabled = handle.snapshot().enabled;
    if !enabled {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\npaused");
        return;
    }

    let result = match (method, path) {
        ("POST", "/clip/text") => {
            let h = hash_bytes(&body);
            if let Ok(mut st) = handle.inner.lock() {
                st.last_received_hash = h;
                st.last_seen_hash = h;
                st.last_event = format!(
                    "Received text ({}) from {peer_ip}",
                    format_bytes(body.len())
                );
            }
            set_local_text_clipboard(&body)
        }
        ("POST", "/clip/files") => {
            let base_dir = handle.snapshot().received_dir;
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let dest = base_dir.join(format!("transfer-{ts}"));
            match extract_tar_to_dir(&body, &dest) {
                Ok(extracted) => {
                    let uri_key = extracted
                        .iter()
                        .map(|p| encode_file_uri(p))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let h = hash_bytes(uri_key.as_bytes());
                    let label = if !item_name.is_empty() {
                        item_name
                    } else if extracted.len() == 1 {
                        extracted[0]
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "item".to_string())
                    } else {
                        format!("{} items", extracted.len())
                    };
                    if let Ok(mut st) = handle.inner.lock() {
                        st.last_received_hash = h;
                        st.last_seen_hash = h;
                        st.last_event = format!(
                            "Received \"{label}\" ({}) — ready to paste",
                            format_bytes(body.len())
                        );
                    }
                    set_local_files_clipboard(&extracted)
                }
                Err(e) => Err(e),
            }
        }
        _ => {
            let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            return;
        }
    };

    match result {
        Ok(()) => {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok");
        }
        Err(err) => {
            if let Ok(mut st) = handle.inner.lock() {
                st.last_event = format!("Receive error: {err}");
            }
            let _ = stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\n\r\n");
        }
    }
}

pub fn start_services(handle: ClipboardSyncHandle) {
    // 1. Embedded LAN clipboard HTTP receiver
    let srv_handle = handle.clone();
    std::thread::spawn(move || {
        let port = srv_handle.snapshot().port;
        let listener = match TcpListener::bind(("0.0.0.0", port)) {
            Ok(l) => {
                if let Ok(mut st) = srv_handle.inner.lock() {
                    st.listening = true;
                }
                l
            }
            Err(e) => {
                if let Ok(mut st) = srv_handle.inner.lock() {
                    st.listening = false;
                    st.last_event = format!("Clipboard server bind failed on :{port}: {e}");
                }
                return;
            }
        };

        for conn in listener.incoming().flatten() {
            let h = srv_handle.clone();
            std::thread::spawn(move || handle_client(conn, &h));
        }
    });

    // 2. Local clipboard watcher (text + files & folders)
    let watch_handle = handle;
    std::thread::spawn(move || {
        // Seed initial hash so existing clipboard contents aren't pushed on startup
        if let Some(payload) = read_local_clipboard() {
            let initial_hash = match &payload {
                LocalClipboardPayload::Text(b) => hash_bytes(b),
                LocalClipboardPayload::Files(paths) => {
                    let key = paths
                        .iter()
                        .map(|p| encode_file_uri(p))
                        .collect::<Vec<_>>()
                        .join("\n");
                    hash_bytes(key.as_bytes())
                }
            };
            if let Ok(mut st) = watch_handle.inner.lock() {
                st.last_seen_hash = initial_hash;
            }
        }

        loop {
            std::thread::sleep(Duration::from_millis(700));
            let snap = watch_handle.snapshot();
            if !snap.enabled || snap.peer_ip.trim().is_empty() {
                continue;
            }

            let Some(payload) = read_local_clipboard() else {
                continue;
            };

            match payload {
                LocalClipboardPayload::Text(bytes) => {
                    let h = hash_bytes(&bytes);
                    if h == snap.last_seen_hash || h == snap.last_received_hash {
                        continue;
                    }
                    if let Ok(mut st) = watch_handle.inner.lock() {
                        st.last_seen_hash = h;
                    }
                    match post_to_peer(&snap.peer_ip, snap.port, "/clip/text", &bytes, "text") {
                        Ok(()) => {
                            if let Ok(mut st) = watch_handle.inner.lock() {
                                st.last_event = format!(
                                    "Sent text ({}) to {}",
                                    format_bytes(bytes.len()),
                                    snap.peer_ip
                                );
                            }
                        }
                        Err(_) => {
                            // Peer app may not be running yet; stay quiet without spamming errors
                        }
                    }
                }
                LocalClipboardPayload::Files(paths) => {
                    let key = paths
                        .iter()
                        .map(|p| encode_file_uri(p))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let h = hash_bytes(key.as_bytes());
                    if h == snap.last_seen_hash || h == snap.last_received_hash {
                        continue;
                    }
                    if let Ok(mut st) = watch_handle.inner.lock() {
                        st.last_seen_hash = h;
                    }

                    let label = if paths.len() == 1 {
                        paths[0]
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "item".to_string())
                    } else {
                        format!("{} items", paths.len())
                    };

                    match pack_paths_to_tar(&paths) {
                        Ok(archive) => {
                            match post_to_peer(
                                &snap.peer_ip,
                                snap.port,
                                "/clip/files",
                                &archive,
                                &label,
                            ) {
                                Ok(()) => {
                                    if let Ok(mut st) = watch_handle.inner.lock() {
                                        st.last_event = format!(
                                            "Sent \"{label}\" ({}) to {}",
                                            format_bytes(archive.len()),
                                            snap.peer_ip
                                        );
                                    }
                                }
                                Err(_) => {}
                            }
                        }
                        Err(e) => {
                            if let Ok(mut st) = watch_handle.inner.lock() {
                                st.last_event = format!("Skipped files: {e}");
                            }
                        }
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_roundtrip_handles_spaces_and_cyrillic() {
        let p = PathBuf::from("/home/smith/Downloads/Telegram Desktop/стикеры.pdf");
        let uri = encode_file_uri(&p);
        assert!(uri.starts_with("file:///home/smith/Downloads/Telegram%20Desktop/"));
        let decoded = decode_file_uri(&uri).expect("decode uri");
        assert_eq!(decoded, p);
    }

    #[test]
    fn tar_pack_and_extract_preserves_nested_folders() {
        let base = std::env::temp_dir().join(format!(
            "sidebridge-tar-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let src_folder = base.join("src/My Folder");
        let dest = base.join("dest");
        fs::create_dir_all(src_folder.join("sub")).unwrap();
        fs::write(src_folder.join("hello.txt"), b"hello sidebridge").unwrap();
        fs::write(src_folder.join("sub/nested.txt"), b"nested ok").unwrap();

        let archive = pack_paths_to_tar(&[src_folder]).expect("pack tar");
        let extracted = extract_tar_to_dir(&archive, &dest).expect("extract tar");
        assert_eq!(extracted.len(), 1);
        assert_eq!(extracted[0].file_name().unwrap(), "My Folder");
        assert_eq!(
            fs::read_to_string(dest.join("My Folder/hello.txt")).unwrap(),
            "hello sidebridge"
        );
        assert_eq!(
            fs::read_to_string(dest.join("My Folder/sub/nested.txt")).unwrap(),
            "nested ok"
        );

        let _ = fs::remove_dir_all(&base);
    }
}
