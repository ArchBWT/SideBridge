use serde_json::{Value, json};

use crate::state::TouchBarConfig;

fn keycode_button(
    title: &str,
    width: u32,
    align: &str,
    background: &str,
    keycode: u32,
    modifiers: &str,
) -> Value {
    let script = format!(
        "tell application \"System Events\" to key code {keycode} using {{{modifiers}}}"
    );
    json!({
        "type": "staticButton",
        "title": title,
        "width": width,
        "align": align,
        "bordered": false,
        "background": background,
        "action": "appleScript",
        "actionAppleScript": { "inline": script }
    })
}

pub fn generate_items_json(cfg: &TouchBarConfig) -> String {
    let mut items: Vec<Value> = Vec::new();
    let dark = "#1E222B";
    let close_bg = "#4A2322";

    if cfg.workspaces {
        for (idx, code) in [(1, 18), (2, 19), (3, 20), (4, 21)] {
            items.push(keycode_button(
                &idx.to_string(),
                34,
                "left",
                dark,
                code,
                "command down",
            ));
        }
    }

    if cfg.terminal {
        items.push(keycode_button(
            ">_",
            38,
            "center",
            dark,
            36,
            "command down",
        ));
    }

    if cfg.screenshot {
        items.push(keycode_button(
            "⌖",
            38,
            "center",
            dark,
            1,
            "command down, shift down",
        ));
    }

    if cfg.language {
        items.push(keycode_button(
            "Aa",
            40,
            "center",
            dark,
            49,
            "command down",
        ));
    }

    if cfg.window_controls {
        items.push(keycode_button("⤢", 38, "center", dark, 3, "command down"));
        items.push(keycode_button("❐", 38, "center", dark, 0, "command down"));
        items.push(keycode_button(
            "✕",
            38,
            "center",
            close_bg,
            12,
            "command down",
        ));
    }

    if cfg.media {
        items.push(keycode_button("‹", 34, "right", dark, 98, "command down"));
        items.push(keycode_button("▶", 36, "right", dark, 100, "command down"));
        items.push(keycode_button("›", 34, "right", dark, 101, "command down"));
    }

    if cfg.mic_live {
        let ip = cfg.arch_ip.trim();
        let host = if ip.is_empty() { "192.168.1.118" } else { ip };
        let port = cfg.bridge_port;
        let status_cmd = format!(
            "curl -s --max-time 0.3 http://{host}:{port}/mic || echo MIC"
        );
        let toggle_url = format!("http://{host}:{port}/mic/toggle");
        items.push(json!({
            "type": "shellScriptTitledButton",
            "width": 46,
            "align": "right",
            "bordered": false,
            "background": dark,
            "refreshInterval": 1,
            "source": { "inline": status_cmd },
            "action": "shellScript",
            "executablePath": "/usr/bin/curl",
            "shellArguments": ["-s", "--max-time", "0.3", toggle_url]
        }));
    }

    if cfg.volume {
        items.push(keycode_button("−", 34, "right", dark, 103, "command down"));
        items.push(keycode_button(
            "MUTE",
            48,
            "right",
            dark,
            109,
            "command down",
        ));
        items.push(keycode_button("+", 34, "right", dark, 111, "command down"));
    }

    serde_json::to_string_pretty(&items).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_produces_17_valid_mtmr_items() {
        let cfg = TouchBarConfig::default();
        let raw = generate_items_json(&cfg);
        let parsed: Vec<Value> = serde_json::from_str(&raw).expect("valid json");
        assert_eq!(parsed.len(), 17);
        let mic = parsed
            .iter()
            .find(|v| v["type"] == "shellScriptTitledButton")
            .expect("live mic button");
        assert_eq!(mic["executablePath"], "/usr/bin/curl");
        assert!(
            mic["source"]["inline"]
                .as_str()
                .unwrap()
                .contains("192.168.1.118:14243/mic")
        );
    }

    #[test]
    fn toggling_groups_updates_item_count() {
        let cfg = TouchBarConfig {
            workspaces: false,
            media: false,
            volume: false,
            ..TouchBarConfig::default()
        };
        let raw = generate_items_json(&cfg);
        let parsed: Vec<Value> = serde_json::from_str(&raw).expect("valid json");
        // terminal(1) + screenshot(1) + language(1) + window(3) + mic(1) = 7
        assert_eq!(parsed.len(), 7);
    }
}
