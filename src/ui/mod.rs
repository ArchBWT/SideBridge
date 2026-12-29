pub mod clipboard;
pub mod components;
pub mod input;
pub mod network;
pub mod overview;
pub mod touchbar;

use std::time::Duration;

use cpui::{App, AppControl, Bitmap, IconName, Ui, Window};
use cpui_desktop::{Tray, TrayEvent, TrayItem, TrayMenu};

use crate::main_window_options;
use crate::state::{SideBridgeApp, Page};
use crate::system;
use crate::ui::components::feedback_banner;

fn build_tray_menu(clip_enabled: bool, is_macos: bool) -> TrayMenu {
    let mut menu = TrayMenu::new()
        .item(TrayItem::new("open", "Open SideBridge"))
        .separator()
        .item(TrayItem::new("clip", "Clipboard Sync").checked(clip_enabled));
    if !is_macos {
        menu = menu.item(TrayItem::new("mic", "Toggle Mic Mute"));
    }
    menu.separator().item(TrayItem::new("quit", "Quit"))
}

impl App for SideBridgeApp {
    fn update(&mut self, app: &mut AppControl<'_>) {
        if self.headless_mode {
            return;
        }

        if let Some(instance) = &self.single_instance {
            instance.wake_with(app.waker());
            for _activation in instance.activations() {
                app.open_window(Window::MAIN, main_window_options());
                app.focus_window(Window::MAIN);
            }
        }

        if !self.tray_initialized {
            self.tray_initialized = true;
            if let Ok(icon) = Bitmap::from_png(include_bytes!("../../assets/logo.png")) {
                match Tray::new("dev.talarc.sidebridge", &icon) {
                    Ok(tray) => {
                        tray.wake_with(app.waker());
                        tray.set_tooltip("SideBridge");
                        let clip_on = self.clipboard.snapshot().enabled;
                        self.tray_clip_checked = clip_on;
                        tray.set_menu(&build_tray_menu(clip_on, self.snapshot.is_macos));
                        self.tray = Some(tray);
                    }
                    Err(_) => {
                        app.open_window(Window::MAIN, main_window_options());
                    }
                }
            }
        }

        let events: Vec<TrayEvent> = self.tray.iter().flat_map(Tray::events).collect();
        for event in events {
            match event {
                TrayEvent::Clicked => {
                    app.open_window(Window::MAIN, main_window_options());
                }
                TrayEvent::Menu(id) if id == "open" => {
                    app.open_window(Window::MAIN, main_window_options());
                }
                TrayEvent::Menu(id) if id == "clip" => {
                    let enabled = self.clipboard.toggle_enabled();
                    self.tray_clip_checked = enabled;
                    if let Some(tray) = &self.tray {
                        tray.set_menu(&build_tray_menu(enabled, self.snapshot.is_macos));
                    }
                }
                TrayEvent::Menu(id) if id == "mic" => {
                    if let Ok(muted) = system::toggle_mic_mute() {
                        self.snapshot.mic_muted = muted;
                    }
                }
                TrayEvent::Menu(id) if id == "quit" => {
                    app.quit();
                }
                _ => {}
            }
        }

        // Sync tray checkmark if toggled from inside the Clipboard UI page
        let clip_now = self.clipboard.snapshot().enabled;
        if clip_now != self.tray_clip_checked {
            self.tray_clip_checked = clip_now;
            if let Some(tray) = &self.tray {
                tray.set_menu(&build_tray_menu(clip_now, self.snapshot.is_macos));
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.poll_background();

        if !self.headless_mode && self.last_refresh.elapsed() >= Duration::from_secs(3) {
            self.trigger_probe(ui.waker());
        }
        if !self.headless_mode {
            ui.request_repaint_after(Duration::from_secs(3));
        }

        let t = ui.theme();
        let sidebar_bg = if t.is_dark() {
            t.background.mix(t.surface, 0.45)
        } else {
            t.muted
        };

        ui.row().fill().children(|ui| {
            // Apple HIG 240px sidebar
            ui.column()
                .w(240)
                .h_fill()
                .p(16)
                .gap(4)
                .bg(sidebar_bg)
                .children(|ui| {
                    // Product header: TalArc wordmark + platform subtitle
                    ui.column()
                        .w_fill()
                        .px(8)
                        .pt(4)
                        .pb(16)
                        .gap(6)
                        .children(|ui| {
                            let logo = if t.is_dark() {
                                &self.logo_dark
                            } else {
                                &self.logo_light
                            };
                            if let Some(img) = logo {
                                ui.image(img).size(128, 28);
                            } else {
                                ui.heading("SideBridge");
                            }
                            ui.text("SideBridge · made by TalArc").text_sm();
                            ui.text(self.snapshot.platform_name).text_sm().muted();
                        });

                    ui.sidebar_label("Workspace");
                    ui.sidebar_item(&mut self.page, Page::Overview, "Overview")
                        .icon(IconName::Link);
                    ui.sidebar_item(&mut self.page, Page::Input, "Input & Layout")
                        .icon(IconName::Keyboard);
                    ui.sidebar_item(&mut self.page, Page::Clipboard, "Clipboard")
                        .icon(IconName::Copy);
                    ui.sidebar_item(&mut self.page, Page::TouchBar, "Touch Bar")
                        .icon(IconName::Layers);
                    ui.sidebar_item(&mut self.page, Page::Network, "Network")
                        .icon(IconName::Wifi);

                    ui.spacer();

                    // Quiet footer showing peer IP + refresh trigger
                    ui.row()
                        .w_fill()
                        .px(8)
                        .pt(12)
                        .justify_between()
                        .items_center()
                        .children(|ui| {
                            ui.text(&self.snapshot.peer_ip).text_sm().mono().muted();
                            if ui.button("Refresh").ghost().small().clicked() {
                                self.trigger_probe(ui.waker());
                            }
                        });
                });

            // 1px vertical hairline between sidebar and main canvas
            ui.column().w(1).h_fill().bg(t.border);

            // Main scrollable fluid content column (Apple HIG inset grouped)
            ui.scroll().fill().children(|ui| {
                ui.column()
                    .w_fill()
                    .max_w(860)
                    .p(28)
                    .gap(12)
                    .children(|ui| {
                        if let Some((msg, is_err)) = self.status_banner.clone() {
                            feedback_banner(ui, &msg, is_err);
                        }

                        match self.page {
                            Page::Overview => overview::view(self, ui),
                            Page::Input => input::view(self, ui),
                            Page::Clipboard => clipboard::view(self, ui),
                            Page::TouchBar => touchbar::view(self, ui),
                            Page::Network => network::view(self, ui),
                        }
                    });
            });
        });
    }
}
