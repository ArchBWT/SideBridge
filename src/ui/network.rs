use cpui::{IconName, Ui};

use crate::state::SideBridgeApp;
use crate::system;
use crate::ui::components::{
    grouped_card, hairline, page_header, section_label, setting_row, status_dot, status_pill,
};

pub fn view(app: &mut SideBridgeApp, ui: &mut Ui<'_>) {
    page_header(
        ui,
        "Network & Latency",
        "Monitor local link health and keep input response times low",
    );

    section_label(ui, "Link diagnostics");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Round-trip latency",
            &format!("ICMP echo to {}", app.snapshot.peer_ip),
            |ui| {
                let (text, color) = match app.snapshot.ping_ms {
                    Some(ms) if ms < 10.0 => (format!("{ms:.2} ms"), ui.theme().success),
                    Some(ms) => (format!("{ms:.2} ms"), ui.theme().warning),
                    None => ("No response".to_string(), ui.theme().muted_foreground),
                };
                ui.row().gap(8).items_center().children(|ui| {
                    status_dot(ui, color);
                    ui.text(text).mono();
                });
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "Wi-Fi power saving",
            "Disabled prevents 50–100 ms wake-up spikes on idle UDP packets",
            |ui| match app.snapshot.wifi_power_save {
                Some(false) => status_pill(ui, true, "Off (low latency)", "On"),
                Some(true) => {
                    ui.row().gap(8).items_center().children(|ui| {
                        status_pill(ui, false, "Off", "On (spikes)");
                        if ui
                            .button("Copy fix")
                            .icon(IconName::Copy)
                            .outline()
                            .small()
                            .clicked()
                        {
                            let cmd = "sudo iw dev wlan0 set power_save off";
                            match system::copy_to_clipboard(cmd) {
                                Ok(()) => app.set_notice("Copied Wi-Fi power_save command", false),
                                Err(e) => app.set_notice(e, true),
                            }
                        }
                    });
                }
                None => {
                    ui.text("Not detected").text_sm().muted();
                }
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "Audio output volume",
            "Current PipeWire default sink level on Arch",
            |ui| {
                let vol = match app.snapshot.volume_pct {
                    Some(pct) => format!("{pct}%"),
                    None => "—".to_string(),
                };
                ui.text(vol).mono().muted();
            },
        );
    });

    section_label(ui, "Sub-millisecond option");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Direct Ethernet link",
            "Connect a USB-C Ethernet adapter on MacBook directly to enp5s0 for ~0.3 ms latency without Wi-Fi hops",
            |ui| {
                let muted = ui.theme().muted_foreground;
                ui.icon(IconName::Wifi).text_color(muted);
            },
        );
    });
}
