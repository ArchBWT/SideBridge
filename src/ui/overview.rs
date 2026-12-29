use cpui::{Color, IconName, Rect, Sizing, Ui};

use crate::state::{SideBridgeApp, Edge};
use crate::system;
use crate::ui::components::{
    grouped_card, hairline, page_header, section_label, setting_row, status_dot, status_pill,
};

pub fn view(app: &mut SideBridgeApp, ui: &mut Ui<'_>) {
    page_header(
        ui,
        "Overview",
        "Pair your MacBook and Arch workstation over local network",
    );

    // Focal Moment 1: Interactive Desk Map showing both displays and active crossing edge.
    section_label(ui, "Desk arrangement");
    grouped_card(ui, |ui| {
        ui.column().w_fill().p(20).gap(16).children(|ui| {
            desk_map_canvas(app, ui);

            ui.row()
                .w_fill()
                .gap(8)
                .items_center()
                .justify_between()
                .children(|ui| {
                    ui.row().gap(8).items_center().children(|ui| {
                        ui.text("Crossing edge").text_sm().muted();
                        for edge in Edge::ALL {
                            let selected = app.edge_selection == edge;
                            let btn = if selected {
                                ui.button(edge.label()).primary().small()
                            } else {
                                ui.button(edge.label()).outline().small()
                            };
                            if btn.clicked() {
                                app.edge_selection = edge;
                            }
                        }
                    });

                    let ping_label = match app.snapshot.ping_ms {
                        Some(ms) => format!("{ms:.1} ms"),
                        None => "Unreachable".to_string(),
                    };
                    let dot_color = match app.snapshot.ping_ms {
                        Some(ms) if ms < 10.0 => ui.theme().success,
                        Some(_) => ui.theme().warning,
                        None => ui.theme().muted_foreground,
                    };
                    ui.row().gap(8).items_center().children(|ui| {
                        status_dot(ui, dot_color);
                        ui.text(ping_label).text_sm().mono();
                    });
                });
        });
    });

    section_label(ui, "Daemon service");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Lan Mouse",
            if app.snapshot.is_macos {
                "Shares MacBook mouse and keyboard to Arch"
            } else {
                "Receives pointer and keyboard via wlroots backend"
            },
            |ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    status_pill(
                        ui,
                        app.snapshot.lan_mouse_active,
                        "Running",
                        "Stopped",
                    );
                    if app.snapshot.lan_mouse_active {
                        if ui.button("Restart").outline().small().clicked() {
                            match system::control_lan_mouse("restart") {
                                Ok(msg) => app.set_notice(msg, false),
                                Err(err) => app.set_notice(err, true),
                            }
                        }
                        if ui.button("Stop").ghost().small().clicked() {
                            match system::control_lan_mouse("stop") {
                                Ok(msg) => {
                                    app.snapshot.lan_mouse_active = false;
                                    app.set_notice(msg, false);
                                }
                                Err(err) => app.set_notice(err, true),
                            }
                        }
                    } else if ui
                        .button("Start")
                        .icon(IconName::Power)
                        .primary()
                        .small()
                        .clicked()
                    {
                        match system::control_lan_mouse("start") {
                            Ok(msg) => {
                                app.snapshot.lan_mouse_active = true;
                                app.set_notice(msg, false);
                            }
                            Err(err) => app.set_notice(err, true),
                        }
                    }
                });
            },
        );
    });

    section_label(ui, "Peer connection");
    grouped_card(ui, |ui| {
        setting_row(ui, "Peer IP address", "Local network IPv4 address of the other machine", |ui| {
            ui.text_input(&mut app.peer_ip_input)
                .placeholder("192.168.1.107")
                .mono()
                .w(200);
        });
        hairline(ui);
        setting_row(ui, "Peer hostname", "mDNS hostname used for automatic rediscovery", |ui| {
            ui.text_input(&mut app.peer_host_input)
                .placeholder("MacBook-Pro-Max.local")
                .mono()
                .w(200);
        });
        hairline(ui);
        setting_row(ui, "Peer fingerprint", "Authorized DTLS SHA-256 certificate fingerprint", |ui| {
            ui.text_input(&mut app.peer_fp_input)
                .placeholder("aa:bb:cc:...")
                .mono()
                .w(240);
        });
        hairline(ui);
        setting_row(
            ui,
            "This machine",
            &format!("{} ({})", app.snapshot.platform_name, app.snapshot.local_ip),
            |ui| {
                ui.row().gap(8).children(|ui| {
                    let has_fp = !app.snapshot.local_fingerprint.is_empty();
                    if ui
                        .button("Copy fingerprint")
                        .icon(IconName::Copy)
                        .outline()
                        .small()
                        .disabled(!has_fp)
                        .clicked()
                    {
                        match system::copy_to_clipboard(&app.snapshot.local_fingerprint) {
                            Ok(()) => app.set_notice("Copied local SHA-256 fingerprint", false),
                            Err(e) => app.set_notice(e, true),
                        }
                    }
                    if ui
                        .button("Save configuration")
                        .icon(IconName::Check)
                        .primary()
                        .small()
                        .clicked()
                    {
                        match system::write_lan_mouse_config(
                            &app.peer_ip_input,
                            &app.peer_host_input,
                            app.edge_selection,
                            &app.peer_fp_input,
                        ) {
                            Ok(()) => {
                                app.snapshot.peer_ip = app.peer_ip_input.clone();
                                app.clipboard.set_peer_ip(app.peer_ip_input.clone());
                                app.snapshot.peer_hostname = app.peer_host_input.clone();
                                app.snapshot.edge = app.edge_selection;
                                app.snapshot.peer_fingerprint = app.peer_fp_input.clone();
                                if app.snapshot.is_macos {
                                    app.touchbar.arch_ip = app.peer_ip_input.clone();
                                }
                                let _ = system::control_lan_mouse("restart");
                                app.set_notice(
                                    "Saved ~/.config/lan-mouse/config.toml and restarted service",
                                    false,
                                );
                            }
                            Err(e) => app.set_notice(e, true),
                        }
                    }
                });
            },
        );
    });
}

fn desk_map_canvas(app: &SideBridgeApp, ui: &mut Ui<'_>) {
    let edge = app.edge_selection;
    let active = app.snapshot.lan_mouse_active;
    let is_macos = app.snapshot.is_macos;

    ui.canvas(Sizing::FILL, 148).paint(move |p| {
        let (w, h) = p.size();
        let t = p.theme();
        let muted_fg = t.muted_foreground;

        let stage_bg = if t.is_dark() {
            Color::hex(0x111216)
        } else {
            Color::hex(0xF3F4F6)
        };
        let panel_fill = t.surface;
        let panel_border = t.border_strong;
        let accent = t.accent;
        let link_color = if active { t.success } else { muted_fg };

        // Stage backdrop
        p.rounded(Rect::new(0.0, 0.0, w, h), 10.0, stage_bg);

        // Display dimensions
        let arch_w = 136.0;
        let arch_h = 84.0;
        let mac_w = 104.0;
        let mac_h = 66.0;
        let gap = 36.0;

        let cx = w * 0.5;
        let cy = h * 0.5;

        // Compute relative placement of peer vs local host
        let (arch_rect, mac_rect, edge_from, edge_to) = match edge {
            Edge::Left => {
                let total_w = mac_w + gap + arch_w;
                let left = cx - total_w * 0.5;
                let mac = Rect::new(left, cy - mac_h * 0.5 + 8.0, mac_w, mac_h);
                let arch = Rect::new(left + mac_w + gap, cy - arch_h * 0.5, arch_w, arch_h);
                let line_x = arch.x;
                (
                    arch,
                    mac,
                    (line_x, arch.y + 10.0),
                    (line_x, arch.y + arch.h - 10.0),
                )
            }
            Edge::Right => {
                let total_w = arch_w + gap + mac_w;
                let left = cx - total_w * 0.5;
                let arch = Rect::new(left, cy - arch_h * 0.5, arch_w, arch_h);
                let mac = Rect::new(left + arch_w + gap, cy - mac_h * 0.5 + 8.0, mac_w, mac_h);
                let line_x = arch.x + arch.w;
                (
                    arch,
                    mac,
                    (line_x, arch.y + 10.0),
                    (line_x, arch.y + arch.h - 10.0),
                )
            }
            Edge::Top => {
                let arch = Rect::new(cx - arch_w * 0.5, cy - 2.0, arch_w, 64.0);
                let mac = Rect::new(cx - mac_w * 0.5, cy - 64.0, mac_w, 46.0);
                (
                    arch,
                    mac,
                    (arch.x + 12.0, arch.y),
                    (arch.x + arch.w - 12.0, arch.y),
                )
            }
            Edge::Bottom => {
                let arch = Rect::new(cx - arch_w * 0.5, cy - 64.0, arch_w, 64.0);
                let mac = Rect::new(cx - mac_w * 0.5, cy + 16.0, mac_w, 46.0);
                (
                    arch,
                    mac,
                    (arch.x + 12.0, arch.y + arch.h),
                    (arch.x + arch.w - 12.0, arch.y + arch.h),
                )
            }
        };

        // Draw connecting bridge line between centers
        let c1 = (arch_rect.x + arch_rect.w * 0.5, arch_rect.y + arch_rect.h * 0.5);
        let c2 = (mac_rect.x + mac_rect.w * 0.5, mac_rect.y + mac_rect.h * 0.5);
        p.line(c1, c2, 1.5, link_color);

        // Draw Arch monitor shell + stand
        p.rounded(arch_rect, 8.0, panel_border);
        p.rounded(arch_rect.inset(1.5, 1.5), 6.5, panel_fill);
        let stand = Rect::new(
            arch_rect.x + arch_rect.w * 0.5 - 18.0,
            arch_rect.y + arch_rect.h + 4.0,
            36.0,
            4.0,
        );
        p.rounded(stand, 2.0, panel_border);
        p.icon(
            IconName::Monitor,
            Rect::new(
                arch_rect.x + arch_rect.w * 0.5 - 12.0,
                arch_rect.y + arch_rect.h * 0.5 - 12.0,
                24.0,
                24.0,
            ),
            if !is_macos { accent } else { muted_fg },
        );

        // Draw MacBook shell + base
        p.rounded(mac_rect, 7.0, panel_border);
        p.rounded(mac_rect.inset(1.5, 1.5), 5.5, panel_fill);
        let base = Rect::new(mac_rect.x - 8.0, mac_rect.y + mac_rect.h + 2.0, mac_rect.w + 16.0, 4.0);
        p.rounded(base, 2.0, panel_border);
        p.icon(
            IconName::Laptop,
            Rect::new(
                mac_rect.x + mac_rect.w * 0.5 - 11.0,
                mac_rect.y + mac_rect.h * 0.5 - 11.0,
                22.0,
                22.0,
            ),
            if is_macos { accent } else { muted_fg },
        );

        // Highlight active crossing edge in crisp accent
        p.line(edge_from, edge_to, 3.0, accent);
    });
}
