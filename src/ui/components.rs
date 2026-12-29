use cpui::{Color, IconName, Rect, Ui};

/// Apple HIG + unslop page header: quiet title + single subtitle line, zero exclamation marks.
pub fn page_header(ui: &mut Ui<'_>, title: &str, subtitle: &str) {
    ui.column().w_fill().gap(4).pb(8).children(|ui| {
        ui.title(title);
        ui.text(subtitle).muted();
    });
}

/// Sentence-case section label sitting closer to its own card than the section above (16 above, 8 below).
pub fn section_label(ui: &mut Ui<'_>, label: &str) {
    ui.row().w_fill().pt(12).pb(4).px(4).children(|ui| {
        ui.text(label).text_sm().muted();
    });
}

/// 1px hairline divider inside grouped Apple HIG inset cards.
pub fn hairline(ui: &mut Ui<'_>) {
    let border = ui.theme().border;
    ui.row().w_fill().h(1).bg(border);
}

/// Apple HIG grouped inset card: raised surface, 1px hairline border, 12px radius, zero shadow/glow.
pub fn grouped_card(ui: &mut Ui<'_>, body: impl FnOnce(&mut Ui<'_>)) {
    let t = ui.theme();
    ui.column()
        .w_fill()
        .bg(t.surface)
        .border(1, t.border)
        .rounded(12)
        .children(body);
}

/// Single aligned setting row inside a grouped card (16px horizontal padding, 12px vertical padding).
pub fn setting_row(
    ui: &mut Ui<'_>,
    title: &str,
    description: &str,
    trailing: impl FnOnce(&mut Ui<'_>),
) {
    ui.row()
        .w_fill()
        .px(16)
        .py(12)
        .gap(16)
        .items_center()
        .children(|ui| {
            ui.column().w_fill().gap(2).children(|ui| {
                ui.text(title);
                if !description.is_empty() {
                    ui.text(description).text_sm().muted();
                }
            });
            trailing(ui);
        });
}

/// Signature live status dot (8px circle, restrained semantic palette).
pub fn status_dot(ui: &mut Ui<'_>, color: Color) {
    ui.canvas(8, 8).paint(move |p| {
        p.rounded(Rect::new(0.0, 0.0, 8.0, 8.0), 4.0, color);
    });
}

/// Signature monochrome keycap (e.g., `⌘ Space`, `Super F6`).
pub fn keycap(ui: &mut Ui<'_>, label: &str) {
    let t = ui.theme();
    ui.row()
        .px(8)
        .py(4)
        .bg(t.muted)
        .border(1, t.border)
        .rounded(6)
        .children(|ui| {
            ui.text(label).text_sm().mono();
        });
}

/// Small muted status pill with a dot and label (no glow, no uppercase tracking).
pub fn status_pill(ui: &mut Ui<'_>, active: bool, active_text: &str, inactive_text: &str) {
    let t = ui.theme();
    let dot_color = if active {
        t.success
    } else {
        t.muted_foreground
    };
    ui.row()
        .px(10)
        .py(4)
        .gap(8)
        .items_center()
        .bg(t.muted)
        .border(1, t.border)
        .rounded(8)
        .children(|ui| {
            status_dot(ui, dot_color);
            ui.text(if active { active_text } else { inactive_text })
                .text_sm();
        });
}

/// Inline banner for feedback messages after user actions.
pub fn feedback_banner(ui: &mut Ui<'_>, message: &str, is_error: bool) {
    let t = ui.theme();
    let tone = if is_error { t.danger } else { t.accent };
    let bg = t.surface.mix(tone, 0.10);
    let border = t.border.mix(tone, 0.35);
    ui.row()
        .w_fill()
        .px(12)
        .py(8)
        .gap(8)
        .items_center()
        .bg(bg)
        .border(1, border)
        .rounded(8)
        .children(|ui| {
            ui.icon(if is_error {
                IconName::Shield
            } else {
                IconName::Check
            })
            .text_color(tone);
            ui.text(message).text_sm();
        });
}
