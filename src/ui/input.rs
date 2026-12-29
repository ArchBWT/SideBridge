use cpui::{IconName, Ui};

use crate::state::SideBridgeApp;
use crate::system;
use crate::ui::components::{
    grouped_card, hairline, keycap, page_header, section_label, setting_row, status_pill,
};

pub fn view(app: &mut SideBridgeApp, ui: &mut Ui<'_>) {
    page_header(
        ui,
        "Input & Layout",
        "Keep keyboard layouts synced and trackpad scrolling consistent across macOS and Hyprland",
    );

    section_label(ui, "Keyboard layout");
    grouped_card(ui, |ui| {
        let layout_label = if app.snapshot.fcitx5_layout.contains("ru") {
            "Russian (fcitx5)"
        } else {
            "English US (fcitx5)"
        };
        setting_row(
            ui,
            "Active layout",
            "Handled via fcitx5 so modifier releases from macOS never reset Russian input",
            |ui| {
                ui.row().gap(8).items_center().children(|ui| {
                    ui.text(layout_label).text_sm().mono();
                    if !app.snapshot.is_macos {
                        if ui
                            .button("Switch")
                            .icon(IconName::Globe)
                            .outline()
                            .small()
                            .clicked()
                        {
                            match system::toggle_layout() {
                                Ok(new_layout) => {
                                    app.snapshot.fcitx5_layout = new_layout;
                                    app.set_notice("Switched active keyboard layout", false);
                                }
                                Err(e) => app.set_notice(e, true),
                            }
                        }
                    }
                });
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "Toggle shortcut",
            "Synced with Hyprland top bar indicator without cursor popup",
            |ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    keycap(ui, "⌘");
                    keycap(ui, "Space");
                });
            },
        );
    });

    section_label(ui, "Trackpad scrolling");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "macOS scroll sign fix",
            if app.snapshot.is_macos {
                "Applied on the Arch Linux receiver in wlroots emulation"
            } else {
                "Custom ~/.local/bin/lan-mouse build negates wl_pointer axis sign"
            },
            |ui| {
                status_pill(
                    ui,
                    app.snapshot.patched_scroll,
                    "Patched binary active",
                    "Stock binary",
                );
            },
        );
    });

    section_label(ui, "macOS permissions checklist");
    grouped_card(ui, |ui| {
        setting_row(
            ui,
            "Accessibility",
            "System Settings -> Privacy & Security -> Accessibility -> enable Lan Mouse and MTMR",
            |ui| {
                let muted = ui.theme().muted_foreground;
                ui.icon(IconName::Shield).text_color(muted);
            },
        );
        hairline(ui);
        setting_row(
            ui,
            "Input Monitoring",
            "Required on macOS Ventura so keyboard presses forward to Arch Linux",
            |ui| {
                let muted = ui.theme().muted_foreground;
                ui.icon(IconName::Keyboard).text_color(muted);
            },
        );
    });
}
