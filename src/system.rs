use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::state::{Edge, SystemSnapshot};

#[derive(Debug, Clone)]
pub struct LanMouseConfigSummary {
    pub peer_ip: String,
    pub peer_hostname: String,
    pub edge: Edge,
    pub peer_fingerprint: String,
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn lan_mouse_config_path() -> PathBuf {
    home_dir().join(".config/lan-mouse/config.toml")
}

pub fn lan_mouse_cert_path() -> PathBuf {
    home_dir().join(".config/lan-mouse/lan-mouse.pem")
}

pub fn mtmr_config_path() -> PathBuf {
    if cfg!(target_os = "macos") {
        home_dir().join("Library/Application Support/MTMR/items.json")
    } else {
        home_dir().join(".config/sidebridge/mtmr-items.json")
    }
}

pub fn read_lan_mouse_config() -> Option<LanMouseConfigSummary> {
    let raw = fs::read_to_string(lan_mouse_config_path()).ok()?;
    let val: toml::Value = raw.parse().ok()?;

    let mut peer_ip = String::new();
    let mut peer_hostname = String::new();
    let mut edge = if cfg!(target_os = "macos") {
        Edge::Right
    } else {
        Edge::Left
    };

    if let Some(clients) = val.get("clients").and_then(|v| v.as_array()) {
        if let Some(first) = clients.first() {
            if let Some(ips) = first.get("ips").and_then(|v| v.as_array()) {
                if let Some(ip) = ips.first().and_then(|v| v.as_str()) {
                    peer_ip = ip.to_string();
                }
            }
            if let Some(host) = first.get("hostname").and_then(|v| v.as_str()) {
                peer_hostname = host.to_string();
            }
            if let Some(pos) = first.get("position").and_then(|v| v.as_str()) {
                edge = Edge::parse(pos);
            }
        }
    }

    let mut peer_fingerprint = String::new();
    if let Some(fps) = val
        .get("authorized_fingerprints")
        .and_then(|v| v.as_table())
    {
        if let Some((fp, _)) = fps.iter().next() {
            peer_fingerprint = fp.clone();
        }
    }

    Some(LanMouseConfigSummary {
        peer_ip,
        peer_hostname,
        edge,
        peer_fingerprint,
    })
}

pub fn write_lan_mouse_config(
    peer_ip: &str,
    peer_hostname: &str,
    edge: Edge,
    peer_fingerprint: &str,
) -> Result<(), String> {
    let path = lan_mouse_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let mut fingerprints: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(existing) = fs::read_to_string(&path) {
        if let Ok(val) = existing.parse::<toml::Value>() {
            if let Some(tbl) = val
                .get("authorized_fingerprints")
                .and_then(|v| v.as_table())
            {
                for (k, v) in tbl {
                    if let Some(name) = v.as_str() {
                        fingerprints.insert(k.clone(), name.to_string());
                    }
                }
            }
        }
    }

    let fp_clean = peer_fingerprint.trim().to_ascii_lowercase();
    if !fp_clean.is_empty() {
        let label = if peer_hostname.trim().is_empty() {
            "peer".to_string()
        } else {
            peer_hostname.trim().to_string()
        };
        fingerprints.insert(fp_clean, label);
    }

    let mut out = String::new();
    out.push_str("[[clients]]\n");
    if !peer_hostname.trim().is_empty() {
        out.push_str(&format!("hostname = {:?}\n", peer_hostname.trim()));
    }
    if !peer_ip.trim().is_empty() {
        out.push_str(&format!("ips = [{:?}]\n", peer_ip.trim()));
    } else {
        out.push_str("ips = []\n");
    }
    out.push_str(&format!("position = {:?}\n", edge.as_str()));
    out.push_str("activate_on_startup = true\n");

    if !fingerprints.is_empty() {
        out.push_str("\n[authorized_fingerprints]\n");
        for (fp, name) in fingerprints {
            out.push_str(&format!("{:?} = {:?}\n", fp, name));
        }
    }

    fs::write(&path, out).map_err(|e| e.to_string())
}

pub fn read_local_fingerprint() -> Option<String> {
    let cert = lan_mouse_cert_path();
    if !cert.exists() {
        return None;
    }
    let out = Command::new("openssl")
        .args([
            "x509",
            "-in",
            cert.to_str()?,
            "-noout",
            "-fingerprint",
            "-sha256",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split('=')
        .nth(1)
        .map(|s| s.trim().to_ascii_lowercase())
}

pub fn detect_local_ip() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let out = Command::new("ip")
            .args(["-4", "-br", "addr", "show", "scope", "global"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            if line.contains("UP") && !line.starts_with("docker") && !line.starts_with("br-") {
                if let Some(cidr) = line.split_whitespace().nth(2) {
                    if let Some(ip) = cidr.split('/').next() {
                        return Some(ip.to_string());
                    }
                }
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        for iface in ["en0", "en1"] {
            if let Ok(out) = Command::new("ipconfig").args(["getifaddr", iface]).output() {
                if out.status.success() {
                    let ip = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !ip.is_empty() {
                        return Some(ip);
                    }
                }
            }
        }
        None
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

pub fn probe_snapshot(mut snap: SystemSnapshot) -> SystemSnapshot {
    if let Some(ip) = detect_local_ip() {
        snap.local_ip = ip;
    }
    if let Some(fp) = read_local_fingerprint() {
        snap.local_fingerprint = fp;
    }

    #[cfg(target_os = "linux")]
    {
        let patched_bin = home_dir().join(".local/bin/lan-mouse");
        snap.patched_scroll = patched_bin.exists();
        snap.lan_mouse_installed =
            patched_bin.exists() || PathBuf::from("/usr/bin/lan-mouse").exists();

        snap.lan_mouse_active = Command::new("systemctl")
            .args(["--user", "is-active", "--quiet", "lan-mouse.service"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        snap.bridge_active = Command::new("systemctl")
            .args(["--user", "is-active", "--quiet", "touchbar-bridge.service"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);

        if let Ok(out) = Command::new("iw")
            .args(["dev", "wlan0", "get", "power_save"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
            if text.contains("off") {
                snap.wifi_power_save = Some(false);
            } else if text.contains("on") {
                snap.wifi_power_save = Some(true);
            }
        }

        if let Ok(out) = Command::new("fcitx5-remote").arg("-n").output() {
            if out.status.success() {
                let layout = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !layout.is_empty() {
                    snap.fcitx5_layout = layout;
                }
            }
        }

        if let Ok(out) = Command::new("wpctl")
            .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            snap.mic_muted = text.contains("[MUTED]");
        }

        if let Ok(out) = Command::new("wpctl")
            .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(num) = text.split_whitespace().nth(1) {
                if let Ok(v) = num.parse::<f64>() {
                    snap.volume_pct = Some((v * 100.0).round() as u32);
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        snap.lan_mouse_installed = PathBuf::from("/Applications/Lan Mouse.app").exists();
        snap.lan_mouse_active = Command::new("pgrep")
            .args(["-x", "lan-mouse"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        snap.bridge_active = false;
    }

    if !snap.peer_ip.is_empty() {
        snap.ping_ms = measure_ping(&snap.peer_ip);
    }

    snap
}

fn measure_ping(ip: &str) -> Option<f64> {
    #[cfg(target_os = "macos")]
    let args = ["-c", "1", "-W", "1000", ip];
    #[cfg(not(target_os = "macos"))]
    let args = ["-c", "1", "-W", "1", ip];

    let out = Command::new("ping").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for token in text.split_whitespace() {
        if let Some(ms) = token.strip_prefix("time=") {
            if let Ok(v) = ms.trim_end_matches("ms").parse::<f64>() {
                return Some(v);
            }
        }
    }
    None
}

pub fn control_lan_mouse(action: &str) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let status = Command::new("systemctl")
            .args(["--user", action, "lan-mouse.service"])
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(format!("lan-mouse.service: {action} ok"))
        } else {
            Err(format!("systemctl --user {action} failed"))
        }
    }
    #[cfg(target_os = "macos")]
    {
        match action {
            "start" | "restart" => {
                if action == "restart" {
                    let _ = Command::new("pkill").args(["-x", "lan-mouse"]).status();
                }
                Command::new("open")
                    .args(["-a", "Lan Mouse"])
                    .status()
                    .map_err(|e| e.to_string())?;
                Ok("Launched Lan Mouse".to_string())
            }
            "stop" => {
                let _ = Command::new("pkill").args(["-x", "lan-mouse"]).status();
                Ok("Stopped Lan Mouse".to_string())
            }
            _ => Err(format!("Unsupported action: {action}")),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = action;
        Err("Unsupported platform".to_string())
    }
}

pub fn toggle_mic_mute() -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        let status = Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("wpctl toggle failed".to_string());
        }
        let out = Command::new("wpctl")
            .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
            .output()
            .map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&out.stdout).contains("[MUTED]"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err("Mic mute toggle runs on Arch Linux".to_string())
    }
}

pub fn toggle_layout() -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        let script = home_dir().join(".local/bin/toggle-layout");
        if script.exists() {
            let _ = Command::new(&script).status();
        } else {
            let _ = Command::new("fcitx5-remote").arg("-t").status();
        }
        let out = Command::new("fcitx5-remote")
            .arg("-n")
            .output()
            .map_err(|e| e.to_string())?;
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err("Layout toggle runs on Arch Linux".to_string())
    }
}

pub fn save_mtmr_items(json: &str) -> Result<PathBuf, String> {
    let path = mtmr_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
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
    return Err("Clipboard unsupported".to_string());

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    let _ = child.wait();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_opposite_is_symmetric() {
        for e in Edge::ALL {
            assert_eq!(e.opposite().opposite(), e);
        }
    }
}
