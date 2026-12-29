use cpui::{IconName, Ui};

use crate::state::SideBridgeApp;
use crate::ui::components::{
    grouped_card, hairline, keycap, page_header, section_label, setting_row, status_pill,
};

pub fn view(app: &mut SideBridgeApp, ui: &mut Ui<'_>) {
    page_header(
        ui,
        "Clipboard",
        "Copy text, files, and folders on one machine and paste them directly on the other over LAN",
    );

    let clip = app.clipboard.snapshot();
    let mut enabled = clip.enabled;

    section_label(ui, "Clipboard sync");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Sync text, files and folders",
            "Automatically transfers copied text and file/folder selections up to 256 MB",
            |ui| {
                if ui.switch(&mut enabled, "").changed() {
                    app.clipboard.set_enabled(enabled);
                }
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "LAN receiver",
            &format!("Accepts transfers from {} on port {}", clip.peer_ip, clip.port),
            |ui| {
                status_pill(
                    ui,
                    clip.listening,
                    &format!("Listening on :{}", clip.port),
                    "Offline",
                );
            },
        );
        hairline(ui);
        setting_row(ui, "Last activity", &clip.last_event, |ui| {
            let muted = ui.theme().muted_foreground;
            ui.icon(IconName::Copy).text_color(muted);
        });
        hairline(ui);
        setting_row(
            ui,
            "Received files folder",
            &clip.received_dir.to_string_lossy(),
            |ui| {
                if ui
                    .button("Open folder")
                    .icon(IconName::Layers)
                    .outline()
                    .small()
                    .clicked()
                {
                    if let Err(e) = app.clipboard.open_received_dir() {
                        app.set_notice(e, true);
                    }
                }
            },
        );
    });

    section_label(ui, "How it works");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Copy files or folders",
            "Select any files or folders in Finder or Nautilus and copy normally",
            |ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    keycap(ui, "⌘");
                    keycap(ui, "C");
                });
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "Paste on the other machine",
            "SideBridge packs folders over LAN into ~/Downloads/SideBridge and loads them into the target clipboard",
            |ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    keycap(ui, "⌘");
                    keycap(ui, "V");
                });
            },
        );
    });
}
