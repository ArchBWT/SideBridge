mod clipboard_sync;
mod mtmr;
mod state;
mod system;
mod ui;

use cpui::{Appearance, BaseColor, Color, Options, Theme};
use cpui_desktop::{Acquired, SingleInstance};

use crate::state::SideBridgeApp;

pub fn build_themes() -> (Theme, Theme) {
    let light = Theme::light()
        .with_base_color(BaseColor::Zinc)
        .with_accent(Color::hex(0x007AFF))
        .with_radius(8.0);
    let dark = Theme::dark()
        .with_base_color(BaseColor::Zinc)
        .with_accent(Color::hex(0x0A84FF))
        .with_radius(8.0);
    (light, dark)
}

pub fn main_window_options() -> Options {
    let (light, dark) = build_themes();
    Options::new("SideBridge")
        .size(980, 640)
        .min_size(820, 540)
        .appearance(Appearance::System)
        .themes(light, dark)
}

fn main() -> Result<(), cpui::Error> {
    let background = std::env::args().any(|a| a == "--background");
    let single_instance = match SingleInstance::acquire("dev.talarc.sidebridge") {
        Ok(Acquired::Held(inst)) => Some(inst),
        Ok(Acquired::Forwarded) => return Ok(()),
        Err(_) => None,
    };

    let options = main_window_options();
    let app = SideBridgeApp::new(single_instance);
    if background {
        cpui::run_in_background(options, app)
    } else {
        cpui::run(options, app)
    }
}

#[cfg(test)]
mod tests {
    use cpui_test::{Harness, Role, Setup};

    use crate::mtmr;
    use crate::state::{SideBridgeApp, Edge, Page};

    #[test]
    fn sidebar_navigates_across_all_pages() {
        let mut h = Harness::with(Setup::new().size(980, 640), SideBridgeApp::for_test());
        assert_eq!(h.app.page, Page::Overview);
        assert!(h.find(Role::Heading, "Overview").is_some());

        h.click(Role::Link, "Input & Layout");
        assert_eq!(h.app.page, Page::Input);
        assert!(h.find(Role::Heading, "Input & Layout").is_some());

        h.click(Role::Link, "Clipboard");
        assert_eq!(h.app.page, Page::Clipboard);
        assert!(h.find(Role::Heading, "Clipboard").is_some());

        h.click(Role::Link, "Touch Bar");
        assert_eq!(h.app.page, Page::TouchBar);
        assert!(h.find(Role::Heading, "Touch Bar").is_some());

        h.click(Role::Link, "Network");
        assert_eq!(h.app.page, Page::Network);
        assert!(h.find(Role::Heading, "Network & Latency").is_some());
    }

    #[test]
    fn overview_edge_selection_updates_state() {
        let mut h = Harness::with(Setup::new().size(980, 640), SideBridgeApp::for_test());
        h.click(Role::Button, "Top");
        assert_eq!(h.app.edge_selection, Edge::Top);
        h.click(Role::Button, "Right");
        assert_eq!(h.app.edge_selection, Edge::Right);
    }

    #[test]
    fn touchbar_toggle_updates_generated_json() {
        let mut h = Harness::with(Setup::new().size(980, 640), SideBridgeApp::for_test());
        h.click(Role::Link, "Touch Bar");
        let before = mtmr::generate_items_json(&h.app.touchbar);
        assert!(before.contains("\"title\": \"1\""));

        h.app.touchbar.workspaces = false;
        let after = mtmr::generate_items_json(&h.app.touchbar);
        assert!(!after.contains("\"title\": \"1\""));
    }

    #[test]
    fn clipboard_page_toggles_sync_state() {
        let mut h = Harness::with(Setup::new().size(980, 640), SideBridgeApp::for_test());
        h.click(Role::Link, "Clipboard");
        assert!(h.app.clipboard.snapshot().enabled);
        h.app.clipboard.set_enabled(false);
        assert!(!h.app.clipboard.snapshot().enabled);
    }

    #[test]
    #[ignore]
    fn render_docs_screenshots() {
        let (_, dark) = crate::build_themes();
        let app = SideBridgeApp::for_test();
        app.clipboard.inner.lock().unwrap().listening = true;
        app.clipboard.inner.lock().unwrap().last_event =
            "Received \"TalArc All\" (1.4 MB) — ready to paste".to_string();

        let mut h = Harness::with(Setup::new().size(980, 640).scale(2.0).theme(dark), app);
        h.assert_snapshot("overview");

        h.app.snapshot.mic_muted = true;
        h.click(Role::Link, "Touch Bar");
        h.assert_snapshot("touchbar");

        h.click(Role::Link, "Clipboard");
        h.assert_snapshot("clipboard");
    }
}
