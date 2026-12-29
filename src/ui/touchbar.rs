use cpui::{Color, IconName, Ui};

use crate::mtmr;
use crate::state::SideBridgeApp;
use crate::system;
use crate::ui::components::{
    grouped_card, hairline, page_header, section_label, setting_row, status_pill,
};

pub fn view(app: &mut SideBridgeApp, ui: &mut Ui<'_>) {
    page_header(
        ui,
        "Touch Bar",
        "Configure the MacBook Pro Touch Bar layout for MTMR and monitor the live microphone bridge",
    );

    // Focal Moment 2: Live OLED Touch Bar strip preview
    section_label(ui, "Live Touch Bar preview");
    grouped_card(ui, |ui| {
        ui.column().w_fill().p(16).gap(12).children(|ui| {
            oled_touchbar_strip(app, ui);

            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .children(|ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        status_pill(
                            ui,
                            app.snapshot.bridge_active,
                            "Bridge active (:14243)",
                            "Bridge idle",
                        );
                        if !app.snapshot.is_macos {
                            let label = if app.snapshot.mic_muted {
                                "Unmute mic"
                            } else {
                                "Mute mic"
                            };
                            let btn = if app.snapshot.mic_muted {
                                ui.button(label).icon(IconName::MicOff).danger().small()
                            } else {
                                ui.button(label).icon(IconName::Mic).outline().small()
                            };
                            if btn.clicked() {
                                match system::toggle_mic_mute() {
                                    Ok(muted) => {
                                        app.snapshot.mic_muted = muted;
                                        app.set_notice(
                                            if muted {
                                                "Microphone muted"
                                            } else {
                                                "Microphone live"
                                            },
                                            false,
                                        );
                                    }
                                    Err(e) => app.set_notice(e, true),
                                }
                            }
                        }
                    });

                    ui.row().gap(8).children(|ui| {
                        if ui
                            .button("Copy JSON")
                            .icon(IconName::Copy)
                            .outline()
                            .small()
                            .clicked()
                        {
                            let json = mtmr::generate_items_json(&app.touchbar);
                            match system::copy_to_clipboard(&json) {
                                Ok(()) => app.set_notice("Copied MTMR items.json to clipboard", false),
                                Err(e) => app.set_notice(e, true),
                            }
                        }
                        let save_label = if app.snapshot.is_macos {
                            "Apply to MTMR"
                        } else {
                            "Export items.json"
                        };
                        if ui
                            .button(save_label)
                            .icon(IconName::Check)
                            .primary()
                            .small()
                            .clicked()
                        {
                            let json = mtmr::generate_items_json(&app.touchbar);
                            match system::save_mtmr_items(&json) {
                                Ok(path) => app.set_notice(
                                    format!("Saved {}", path.display()),
                                    false,
                                ),
                                Err(e) => app.set_notice(e, true),
                            }
                        }
                    });
                });
        });
    });

    section_label(ui, "Visible button groups");
    grouped_card(ui, |ui| {
        setting_row(ui, "Workspaces 1–4", "Switch Hyprland workspaces (Super + 1..4)", |ui| {
            ui.switch(&mut app.touchbar.workspaces, "");
        });
        hairline(ui);
        setting_row(ui, "Terminal", "Launch kitty terminal (Super + Return)", |ui| {
            ui.switch(&mut app.touchbar.terminal, "");
        });
        hairline(ui);
        setting_row(ui, "Screenshot", "Capture screen region (Super + Shift + S)", |ui| {
            ui.switch(&mut app.touchbar.screenshot, "");
        });
        hairline(ui);
        setting_row(ui, "Language toggle", "Switch English and Russian (Super + Space)", |ui| {
            ui.switch(&mut app.touchbar.language, "");
        });
        hairline(ui);
        setting_row(ui, "Window controls", "Fullscreen, floating toggle, and close window", |ui| {
            ui.switch(&mut app.touchbar.window_controls, "");
        });
        hairline(ui);
        setting_row(ui, "Media controls", "Previous, play/pause, and next via playerctl", |ui| {
            ui.switch(&mut app.touchbar.media, "");
        });
        hairline(ui);
        setting_row(ui, "Live microphone indicator", "Polls Arch every 1s and lights red when muted", |ui| {
            ui.switch(&mut app.touchbar.mic_live, "");
        });
        hairline(ui);
        setting_row(ui, "Arch volume controls", "Mute and adjust output sink volume by 5%", |ui| {
            ui.switch(&mut app.touchbar.volume, "");
        });
        hairline(ui);
        setting_row(ui, "Arch bridge address", "IPv4 target embedded into the live MIC button", |ui| {
            ui.text_input(&mut app.touchbar.arch_ip)
                .placeholder("192.168.1.118")
                .mono()
                .w(180);
        });
    });
}

fn oled_touchbar_strip(app: &SideBridgeApp, ui: &mut Ui<'_>) {
    let strip_bg = Color::hex(0x0B0C10);
    let key_bg = Color::hex(0x1E222B);
    let close_bg = Color::hex(0x4A2322);
    let mic_muted_bg = Color::hex(0x991B1B);
    let key_fg = Color::hex(0xF4F4F5);

    let cfg = &app.touchbar;
    let mic_bg = if app.snapshot.mic_muted {
        mic_muted_bg
    } else {
        key_bg
    };

    ui.row()
        .w_fill()
        .h(48)
        .px(12)
        .py(8)
        .gap(8)
        .items_center()
        .justify_between()
        .bg(strip_bg)
        .border(1, Color::hex(0x27272A))
        .rounded(10)
        .children(|ui| {
            // Left zone: workspaces
            ui.row().gap(4).items_center().children(|ui| {
                if cfg.workspaces {
                    for label in ["1", "2", "3", "4"] {
                        tb_key(ui, label, key_bg, key_fg, 28);
                    }
                }
            });

            // Center zone: actions & windows
            ui.row().gap(4).items_center().children(|ui| {
                if cfg.terminal {
                    tb_key(ui, ">_", key_bg, key_fg, 32);
                }
                if cfg.screenshot {
                    tb_key(ui, "⌖", key_bg, key_fg, 30);
                }
                if cfg.language {
                    tb_key(ui, "Aa", key_bg, key_fg, 34);
                }
                if cfg.window_controls {
                    tb_key(ui, "⤢", key_bg, key_fg, 30);
                    tb_key(ui, "❐", key_bg, key_fg, 30);
                    tb_key(ui, "✕", close_bg, key_fg, 30);
                }
            });

            // Right zone: media, live mic, volume
            ui.row().gap(4).items_center().children(|ui| {
                if cfg.media {
                    tb_key(ui, "‹", key_bg, key_fg, 26);
                    tb_key(ui, "▶", key_bg, key_fg, 28);
                    tb_key(ui, "›", key_bg, key_fg, 26);
                }
                if cfg.mic_live {
                    tb_key(ui, "MIC", mic_bg, key_fg, 40);
                }
                if cfg.volume {
                    tb_key(ui, "−", key_bg, key_fg, 26);
                    tb_key(ui, "MUTE", key_bg, key_fg, 42);
                    tb_key(ui, "+", key_bg, key_fg, 26);
                }
            });
        });
}

fn tb_key(ui: &mut Ui<'_>, label: &str, bg: Color, fg: Color, width: u32) {
    ui.row()
        .w(width)
        .h(30)
        .center()
        .bg(bg)
        .rounded(6)
        .children(|ui| {
            ui.text(label).text_sm().text_color(fg);
        });
}
