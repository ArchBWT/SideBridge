use std::sync::mpsc::Receiver;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::clipboard_sync::{self, ClipboardSyncHandle};
use crate::system;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Input,
    Clipboard,
    TouchBar,
    Network,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    pub const ALL: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];

    pub fn as_str(self) -> &'static str {
        match self {
            Edge::Left => "left",
            Edge::Right => "right",
            Edge::Top => "top",
            Edge::Bottom => "bottom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Edge::Left => "Left",
            Edge::Right => "Right",
            Edge::Top => "Top",
            Edge::Bottom => "Bottom",
        }
    }

    pub fn opposite(self) -> Edge {
        match self {
            Edge::Left => Edge::Right,
            Edge::Right => Edge::Left,
            Edge::Top => Edge::Bottom,
            Edge::Bottom => Edge::Top,
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "right" => Edge::Right,
            "top" => Edge::Top,
            "bottom" => Edge::Bottom,
            _ => Edge::Left,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TouchBarConfig {
    pub workspaces: bool,
    pub terminal: bool,
    pub screenshot: bool,
    pub language: bool,
    pub window_controls: bool,
    pub media: bool,
    pub mic_live: bool,
    pub volume: bool,
    pub arch_ip: String,
    pub bridge_port: u16,
}

impl Default for TouchBarConfig {
    fn default() -> Self {
        Self {
            workspaces: true,
            terminal: true,
            screenshot: true,
            language: true,
            window_controls: true,
            media: true,
            mic_live: true,
            volume: true,
            arch_ip: "192.168.1.118".to_string(),
            bridge_port: 14243,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub platform_name: &'static str,
    pub is_macos: bool,
    pub lan_mouse_active: bool,
    pub lan_mouse_installed: bool,
    pub ping_ms: Option<f64>,
    pub local_ip: String,
    pub peer_ip: String,
    pub peer_hostname: String,
    pub edge: Edge,
    pub local_fingerprint: String,
    pub peer_fingerprint: String,
    pub wifi_power_save: Option<bool>,
    pub fcitx5_layout: String,
    pub mic_muted: bool,
    pub volume_pct: Option<u32>,
    pub bridge_active: bool,
    pub patched_scroll: bool,
}

impl Default for SystemSnapshot {
    fn default() -> Self {
        let is_macos = cfg!(target_os = "macos");
        Self {
            platform_name: if is_macos {
                "macOS"
            } else {
                "Arch Linux (Hyprland)"
            },
            is_macos,
            lan_mouse_active: false,
            lan_mouse_installed: false,
            ping_ms: None,
            local_ip: if is_macos {
                "192.168.1.107".to_string()
            } else {
                "192.168.1.118".to_string()
            },
            peer_ip: if is_macos {
                "192.168.1.118".to_string()
            } else {
                "192.168.1.107".to_string()
            },
            peer_hostname: if is_macos {
                "Arch.local".to_string()
            } else {
                "MacBook-Pro-Max.local".to_string()
            },
            edge: if is_macos { Edge::Right } else { Edge::Left },
            local_fingerprint: String::new(),
            peer_fingerprint: String::new(),
            wifi_power_save: None,
            fcitx5_layout: "keyboard-us".to_string(),
            mic_muted: false,
            volume_pct: None,
            bridge_active: false,
            patched_scroll: false,
        }
    }
}

pub struct SideBridgeApp {
    pub page: Page,
    pub snapshot: SystemSnapshot,
    pub touchbar: TouchBarConfig,
    pub peer_ip_input: String,
    pub peer_host_input: String,
    pub peer_fp_input: String,
    pub edge_selection: Edge,
    pub status_banner: Option<(String, bool)>,
    pub last_refresh: Instant,
    pub probe_rx: Option<Receiver<SystemSnapshot>>,
    pub probing: bool,
    pub headless_mode: bool,
    pub logo_dark: Option<cpui::Bitmap>,
    pub logo_light: Option<cpui::Bitmap>,
    pub clipboard: ClipboardSyncHandle,
    pub tray: Option<cpui_desktop::Tray>,
    pub tray_initialized: bool,
    pub tray_clip_checked: bool,
    pub single_instance: Option<cpui_desktop::SingleInstance>,
}

impl SideBridgeApp {
    pub fn new(single_instance: Option<cpui_desktop::SingleInstance>) -> Self {
        let mut snap = SystemSnapshot::default();
        if let Some(cfg) = system::read_lan_mouse_config() {
            if !cfg.peer_ip.is_empty() {
                snap.peer_ip = cfg.peer_ip;
            }
            if !cfg.peer_hostname.is_empty() {
                snap.peer_hostname = cfg.peer_hostname;
            }
            snap.edge = cfg.edge;
            if !cfg.peer_fingerprint.is_empty() {
                snap.peer_fingerprint = cfg.peer_fingerprint;
            }
        }
        if let Some(local_ip) = system::detect_local_ip() {
            snap.local_ip = local_ip;
        }
        if let Some(fp) = system::read_local_fingerprint() {
            snap.local_fingerprint = fp;
        }

        let mut touchbar = TouchBarConfig::default();
        if snap.is_macos {
            touchbar.arch_ip = snap.peer_ip.clone();
        } else {
            touchbar.arch_ip = snap.local_ip.clone();
        }

        let peer_ip_input = snap.peer_ip.clone();
        let peer_host_input = snap.peer_hostname.clone();
        let peer_fp_input = snap.peer_fingerprint.clone();
        let edge_selection = snap.edge;
        let clipboard = ClipboardSyncHandle::new(snap.peer_ip.clone());
        clipboard_sync::start_services(clipboard.clone());

        Self {
            page: Page::Overview,
            snapshot: snap,
            touchbar,
            peer_ip_input,
            peer_host_input,
            peer_fp_input,
            edge_selection,
            status_banner: None,
            last_refresh: Instant::now() - std::time::Duration::from_secs(10),
            probe_rx: None,
            probing: false,
            headless_mode: false,
            logo_dark: cpui::Bitmap::from_png(include_bytes!("../assets/talarc-logo-white.png"))
                .ok(),
            logo_light: cpui::Bitmap::from_png(include_bytes!("../assets/talarc-logo-dark.png"))
                .ok(),
            clipboard,
            tray: None,
            tray_initialized: false,
            tray_clip_checked: true,
            single_instance,
        }
    }

    #[cfg(test)]
    pub fn for_test() -> Self {
        let snap = SystemSnapshot {
            lan_mouse_active: true,
            lan_mouse_installed: true,
            ping_ms: Some(2.8),
            local_fingerprint: "61:6f:9c:fa:d5:cc:8d:00".to_string(),
            peer_fingerprint: "3e:87:c9:df:80:77:6c:8f".to_string(),
            wifi_power_save: Some(false),
            fcitx5_layout: "keyboard-us".to_string(),
            mic_muted: false,
            volume_pct: Some(40),
            bridge_active: true,
            patched_scroll: true,
            ..SystemSnapshot::default()
        };
        let peer_ip_input = snap.peer_ip.clone();
        let peer_host_input = snap.peer_hostname.clone();
        let peer_fp_input = snap.peer_fingerprint.clone();
        let edge_selection = snap.edge;
        Self {
            page: Page::Overview,
            snapshot: snap,
            touchbar: TouchBarConfig::default(),
            peer_ip_input,
            peer_host_input,
            peer_fp_input,
            edge_selection,
            status_banner: None,
            last_refresh: Instant::now(),
            probe_rx: None,
            probing: false,
            headless_mode: true,
            logo_dark: cpui::Bitmap::from_png(include_bytes!("../assets/talarc-logo-white.png"))
                .ok(),
            logo_light: cpui::Bitmap::from_png(include_bytes!("../assets/talarc-logo-dark.png"))
                .ok(),
            clipboard: ClipboardSyncHandle::new("192.168.1.107".to_string()),
            tray: None,
            tray_initialized: true,
            tray_clip_checked: true,
            single_instance: None,
        }
    }

    pub fn set_notice(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_banner = Some((msg.into(), is_error));
    }

    pub fn poll_background(&mut self) {
        if let Some(rx) = &self.probe_rx {
            if let Ok(new_snap) = rx.try_recv() {
                self.snapshot = new_snap;
                self.probing = false;
                self.probe_rx = None;
            }
        }
    }

    pub fn trigger_probe(&mut self, waker: cpui::Waker) {
        if self.headless_mode || self.probing {
            return;
        }
        self.probing = true;
        self.last_refresh = Instant::now();
        let seed = self.snapshot.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.probe_rx = Some(rx);
        std::thread::spawn(move || {
            let updated = system::probe_snapshot(seed);
            let _ = tx.send(updated);
            waker.wake();
        });
    }
}
