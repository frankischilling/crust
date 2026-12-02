use egui::{Align2, Color32, CornerRadius, Frame, Margin, Response, RichText, Sense, Stroke, Ui};

use crate::theme as t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChromeIcon {
    Join,
    Sidebar,
    Windows,
    Shield,
    Tabs,
    Settings,
    Analytics,
    Whisper,
    Irc,
    Perf,
    Menu,
    Search,
    Close,
    Account,
    Emotes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconButtonState {
    /// Visual emphasis, including an open menu's highlight.
    pub selected: bool,
    /// The current state of a toggle; ordinary action buttons leave this unset.
    pub toggle_state: Option<bool>,
    pub compact: bool,
    pub danger: bool,
}

impl Default for IconButtonState {
    fn default() -> Self {
        Self {
            selected: false,
            toggle_state: None,
            compact: false,
            danger: false,
        }
    }
}

pub fn icon_button(
    ui: &mut Ui,
    icon: ChromeIcon,
    tooltip: &str,
    state: IconButtonState,
) -> Response {
    let size = if state.compact {
        t::icon_btn_sm()
    } else {
        t::icon_btn()
    };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::click());
    finish_icon_button(ui, rect, resp, icon, tooltip, state)
}

pub(crate) fn close_channel_at(ui: &Ui, rect: egui::Rect, id: egui::Id) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    finish_icon_button(ui, rect, response, ChromeIcon::Close, "Close channel", IconButtonState {
        compact: true,
        ..Default::default()
    })
}

fn finish_icon_button(
    ui: &Ui, rect: egui::Rect, resp: Response, icon: ChromeIcon, tooltip: &str, state: IconButtonState,
) -> Response {
    resp.widget_info(|| match state.toggle_state {
        Some(selected) => {
            egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, tooltip)
        }
        None => egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tooltip),
    });
    let hovered = resp.hovered();
    let focused = resp.has_focus();
    let fill = if state.danger {
        if hovered || focused {
            t::danger_bg().gamma_multiply(1.2)
        } else {
            t::danger_bg()
        }
    } else if state.selected {
        t::tab_selected_bg()
    } else if hovered || focused {
        t::tab_hover_bg()
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if focused {
        Stroke::new(2.0_f32, t::accent())
    } else if state.selected {
        Stroke::new(1.0_f32, t::border_accent())
    } else if state.danger {
        Stroke::new(1.0_f32, t::red().gamma_multiply(0.4))
    } else {
        Stroke::NONE
    };
    ui.painter()
        .rect(rect, t::RADIUS_SM, fill, stroke, egui::StrokeKind::Middle);
    paint_icon(
        ui,
        rect.shrink(if state.compact { 4.0 } else { 4.5 }),
        icon,
        state,
    );
    resp.on_hover_text(tooltip)
}

pub fn toolbar_group_frame() -> Frame {
    Frame::new()
        .fill(Color32::TRANSPARENT)
        .corner_radius(t::RADIUS)
        .inner_margin(Margin::symmetric(6, 3))
}

pub fn icon_menu_button<R>(
    ui: &mut Ui,
    icon: ChromeIcon,
    tooltip: &str,
    mut state: IconButtonState,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let menu_id = ui.make_persistent_id(("icon_menu", tooltip));
    let mut menu = egui::menu::BarState::load(ui.ctx(), menu_id);
    state.selected |= menu.is_some();
    let response = icon_button(ui, icon, tooltip, state);
    let contents = menu.bar_menu(&response, add_contents);
    menu.store(ui.ctx(), menu_id);
    egui::InnerResponse::new(contents.map(|contents| contents.inner), response)
}

pub fn brand_mark(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let points = (0..=28).map(|i| {
        let angle = 0.48 + (std::f32::consts::TAU - 0.96) * i as f32 / 28.0;
        rect.center() + egui::Vec2::angled(angle) * size * 0.34
    }).collect();
    ui.painter().add(egui::Shape::line(points, Stroke::new(size * 0.19, t::accent())));
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(t::bg_card())
        .stroke(Stroke::new(1.0_f32, t::border_subtle()))
        .corner_radius(t::RADIUS)
        .inner_margin(t::CARD_MARGIN)
}

pub(crate) fn search_overlay<R>(
    ctx: &egui::Context,
    id: egui::Id,
    bounds: egui::Rect,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let width = bounds.width().clamp(1.0, 660.0);
    let top = (bounds.height() * 0.13).clamp(4.0, 84.0);
    let height = (bounds.height() - top).clamp(1.0, 460.0);
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(bounds.center().x - width * 0.5, bounds.top() + top))
        .constrain_to(bounds)
        .default_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.set_max_height(height);
            card_frame()
                .fill(t::bg_dialog())
                .corner_radius(CornerRadius::same(11))
                .inner_margin(Margin::symmetric(9, 5))
                .stroke(Stroke::new(1.0_f32, t::border_accent()))
                .shadow(ui.visuals().popup_shadow)
                .show(ui, add_contents)
                .inner
        })
}

fn search_row_height(ui: &Ui) -> f32 {
    (t::body().size + 12.0).max(ui.spacing().interact_size.y).max(28.0)
}

pub(crate) fn search_bar_row(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), search_row_height(ui)),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            add_contents(ui);
        },
    );
}

pub(crate) fn search_action_width(ui: &Ui, label: &str) -> f32 {
    let text = ui.painter().layout_no_wrap(label.to_owned(), t::small(), t::text_primary());
    (text.size().x + ui.spacing().button_padding.x * 2.0).ceil().max(ui.spacing().interact_size.x)
}

pub(crate) fn search_action(ui: &mut Ui, label: &str, width: f32, selected: bool) -> Response {
    ui.add_sized(
        [width, search_row_height(ui) - 4.0],
        egui::Button::new(RichText::new(label).font(t::small())).selected(selected),
    )
}

pub(crate) fn search_close_width(ui: &Ui) -> f32 {
    if ui.available_width() < (t::body().size * 15.0).max(180.0) {
        t::icon_btn_sm().max(22.0)
    } else {
        search_action_width(ui, "Close")
    }
}

pub(crate) fn search_close(ui: &mut Ui, width: f32) -> Response {
    let compact = width < search_action_width(ui, "Close");
    let button = search_action(ui, if compact { "×" } else { "Close" }, width, false);
    if compact {
        button.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "Close search"));
    }
    button.on_hover_text("Close search (Esc)")
}

pub(crate) fn search_bar_input(
    ui: &mut Ui,
    id: egui::Id,
    text: &mut String,
    prompt: &str,
    width: f32,
) -> Response {
    let height = search_row_height(ui);
    let icon_size = t::icon_btn_sm();
    let input_width = if width >= icon_size + 52.0 {
        let (icon, _) = ui.allocate_exact_size(egui::vec2(icon_size, height), Sense::hover());
        paint_icon(
            ui,
            egui::Rect::from_center_size(icon.center(), egui::Vec2::splat(icon_size)),
            ChromeIcon::Search,
            IconButtonState::default(),
        );
        width - icon_size - ui.spacing().item_spacing.x
    } else {
        width
    };
    let response = ui.add_sized(
        [input_width.max(1.0), height],
        egui::TextEdit::singleline(text)
            .id(id)
            .hint_text(prompt)
            .font(t::body())
            .margin(Margin::symmetric(3, 4))
            .desired_width((input_width - 6.0).max(1.0))
            .frame(false),
    );
    ui.ctx().accesskit_node_builder(id, |node| node.set_label(prompt));
    response
}

pub(crate) fn focus_search_input(
    ui: &Ui,
    response: &Response,
    text: &str,
    pending: &mut bool,
) {
    if !*pending {
        return;
    }
    // A click that opened the bar can still clear focus outside the clicked button.
    if ui.is_sizing_pass() || ui.input(|input| input.pointer.any_released()) {
        ui.ctx().request_repaint();
        return;
    }
    *pending = false;
    response.request_focus();
    if let Some(mut editor) = egui::TextEdit::load_state(ui.ctx(), response.id) {
        editor.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(text.chars().count()),
        )));
        egui::TextEdit::store_state(ui.ctx(), response.id, editor);
    }
}

pub fn dialog_header(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.label(
        RichText::new(title)
            .font(egui::FontId::proportional((t::body().size + 5.0).min(32.0)))
            .strong()
            .color(t::text_primary()),
    );
    if let Some(subtitle) = subtitle {
        ui.label(
            RichText::new(subtitle)
                .font(t::small())
                .color(t::text_helper()),
        );
    }
}

pub fn pill(ui: &mut Ui, text: impl AsRef<str>, fg: Color32, bg: Color32) -> Response {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.35)))
        .corner_radius(t::RADIUS_SM)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(text.as_ref())
                    .font(t::small())
                    .strong()
                    .color(fg),
            );
        })
        .response
}

fn paint_icon(ui: &Ui, rect: egui::Rect, icon: ChromeIcon, state: IconButtonState) {
    let stroke_color = if state.danger {
        t::red()
    } else if state.selected {
        t::text_primary()
    } else {
        t::text_secondary()
    };
    let stroke = Stroke::new(if state.compact { 1.4_f32 } else { 1.6_f32 }, stroke_color);
    let painter = ui.painter();
    match icon {
        ChromeIcon::Join => {
            painter.line_segment(
                [
                    egui::pos2(rect.center().x, rect.top()),
                    egui::pos2(rect.center().x, rect.bottom()),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left(), rect.center().y),
                    egui::pos2(rect.right(), rect.center().y),
                ],
                stroke,
            );
        }
        ChromeIcon::Windows => {
            let offset = rect.size() * 0.22;
            for pane in [egui::Rect::from_min_max(rect.min + egui::vec2(offset.x, 0.0),
                    rect.max - egui::vec2(0.0, offset.y)),
                egui::Rect::from_min_max(rect.min + egui::vec2(0.0, offset.y),
                    rect.max - egui::vec2(offset.x, 0.0))] {
                painter.rect(pane, 2.0, t::bg_surface(), stroke, egui::StrokeKind::Middle);
            }
        }
        ChromeIcon::Shield => {
            let p = |x, y| egui::pos2(rect.left() + x * rect.width(), rect.top() + y * rect.height());
            painter.add(egui::Shape::closed_line(vec![p(0.5, 0.0), p(0.9, 0.16),
                p(0.85, 0.62), p(0.5, 1.0), p(0.15, 0.62), p(0.1, 0.16)], stroke));
        }
        ChromeIcon::Sidebar => {
            painter.rect_stroke(
                rect,
                CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Outside,
            );
            let x = rect.left() + rect.width() * 0.34;
            painter.line_segment(
                [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                stroke,
            );
        }
        ChromeIcon::Tabs => {
            painter.rect_stroke(
                rect,
                CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Outside,
            );
            let tab_bottom = rect.top() + rect.height() * 0.36;
            painter.line_segment(
                [
                    egui::pos2(rect.left(), tab_bottom),
                    egui::pos2(rect.right(), tab_bottom),
                ],
                stroke,
            );
            for fraction in [0.36, 0.7] {
                let x = rect.left() + rect.width() * fraction;
                painter.line_segment(
                    [egui::pos2(x, rect.top()), egui::pos2(x, tab_bottom)],
                    stroke,
                );
            }
        }
        ChromeIcon::Settings => {
            let teeth = (0..32)
                .map(|index| {
                    let angle = index as f32 * std::f32::consts::TAU / 32.0;
                    let radius = if index % 4 < 2 { 0.46 } else { 0.34 };
                    rect.center() + egui::vec2(angle.cos(), angle.sin()) * rect.width() * radius
                })
                .collect();
            painter.add(egui::Shape::closed_line(teeth, stroke));
            painter.circle_stroke(rect.center(), rect.width() * 0.16, stroke);
        }
        ChromeIcon::Analytics => {
            let widths = [0.2, 0.45, 0.7];
            for (idx, factor) in widths.into_iter().enumerate() {
                let x = rect.left() + 2.0 + idx as f32 * (rect.width() / 3.0);
                let bar = egui::Rect::from_min_size(
                    egui::pos2(x, rect.bottom() - rect.height() * factor),
                    egui::vec2(rect.width() / 5.0, rect.height() * factor - 1.0),
                );
                painter.rect_filled(bar, CornerRadius::same(1), stroke_color);
            }
        }
        ChromeIcon::Whisper => {
            // An envelope distinguishes private messages from public chat.
            let envelope = rect.shrink2(egui::vec2(0.5, 2.5));
            painter.rect_stroke(
                envelope,
                CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            let fold = egui::pos2(
                envelope.center().x,
                envelope.top() + envelope.height() * 0.56,
            );
            painter.line_segment([envelope.left_top() + egui::vec2(0.7, 0.8), fold], stroke);
            painter.line_segment([fold, envelope.right_top() + egui::vec2(-0.7, 0.8)], stroke);
            painter.line_segment(
                [
                    envelope.left_bottom() + egui::vec2(0.7, -0.8),
                    egui::pos2(
                        envelope.left() + envelope.width() * 0.34,
                        envelope.center().y,
                    ),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(
                        envelope.right() - envelope.width() * 0.34,
                        envelope.center().y,
                    ),
                    envelope.right_bottom() + egui::vec2(-0.7, -0.8),
                ],
                stroke,
            );
        }
        ChromeIcon::Irc => {
            painter.rect_stroke(
                rect,
                CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Outside,
            );
            let left = rect.left() + 3.0;
            let cy = rect.center().y;
            painter.line_segment(
                [egui::pos2(left + 2.0, cy - 3.0), egui::pos2(left, cy)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(left, cy), egui::pos2(left + 2.0, cy + 3.0)],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(left + 5.0, cy + 4.0),
                    egui::pos2(left + 9.0, cy + 4.0),
                ],
                stroke,
            );
        }
        ChromeIcon::Perf => {
            let p0 = egui::pos2(rect.left(), rect.center().y);
            let p1 = egui::pos2(rect.left() + rect.width() * 0.22, rect.center().y);
            let p2 = egui::pos2(
                rect.left() + rect.width() * 0.38,
                rect.center().y - rect.height() * 0.24,
            );
            let p3 = egui::pos2(
                rect.left() + rect.width() * 0.52,
                rect.center().y + rect.height() * 0.18,
            );
            let p4 = egui::pos2(
                rect.left() + rect.width() * 0.68,
                rect.center().y - rect.height() * 0.34,
            );
            let p5 = egui::pos2(rect.right(), rect.center().y - rect.height() * 0.05);
            painter.line_segment([p0, p1], stroke);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p4], stroke);
            painter.line_segment([p4, p5], stroke);
        }
        ChromeIcon::Menu => {
            let radius = (rect.width() * 0.1).max(0.7);
            for fraction in [-0.3_f32, 0.0, 0.3] {
                painter.circle_filled(
                    rect.center() + egui::vec2(rect.width() * fraction, 0.0),
                    radius,
                    stroke_color,
                );
            }
        }
        ChromeIcon::Search => {
            let c = rect.center() + egui::vec2(-1.0, -1.0);
            painter.circle_stroke(c, rect.width() * 0.22, stroke);
            painter.line_segment(
                [
                    c + egui::vec2(rect.width() * 0.15, rect.width() * 0.15),
                    rect.right_bottom() - egui::vec2(1.5, 1.5),
                ],
                stroke,
            );
        }
        ChromeIcon::Close => {
            painter.line_segment([rect.left_top(), rect.right_bottom()], stroke);
            painter.line_segment([rect.right_top(), rect.left_bottom()], stroke);
        }
        ChromeIcon::Account => {
            let head_r = rect.width() * 0.18;
            let head = rect.center_top() + egui::vec2(0.0, rect.height() * 0.25);
            painter.circle_stroke(head, head_r, stroke);
            let body = egui::Rect::from_center_size(
                rect.center_bottom() - egui::vec2(0.0, rect.height() * 0.18),
                egui::vec2(rect.width() * 0.62, rect.height() * 0.32),
            );
            painter.rect_stroke(
                body,
                CornerRadius::same(3),
                stroke,
                egui::StrokeKind::Outside,
            );
        }
        ChromeIcon::Emotes => {
            let radius = rect.width().min(rect.height()) * 0.44;
            let center = rect.center();
            painter.circle_stroke(center, radius, stroke);
            for direction in [-1.0, 1.0] {
                painter.circle_filled(
                    center + egui::vec2(direction * radius * 0.35, -radius * 0.25),
                    1.0,
                    stroke_color,
                );
            }
            let smile: Vec<_> = (0..=8)
                .map(|step| {
                    let angle = std::f32::consts::PI * (0.2 + step as f32 * 0.6 / 8.0);
                    center + egui::vec2(angle.cos(), angle.sin()) * radius * 0.55
                })
                .collect();
            painter.add(egui::Shape::line(smile, stroke));
        }
    }
    let _ = Align2::CENTER_CENTER;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> (egui::FullOutput, [Response; 2]) {
        let mut responses = None;
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 200.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        responses = Some([
                            icon_button(
                                ui,
                                ChromeIcon::Settings,
                                "Open application settings",
                                IconButtonState::default(),
                            ),
                            icon_button(
                                ui,
                                ChromeIcon::Account,
                                "Open accounts",
                                IconButtonState::default(),
                            ),
                        ]);
                    });
                });
            },
        );
        (output, responses.unwrap())
    }

    fn key(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn action_icons_and_toggles_publish_distinct_accessible_states() {
        for (icon, selected, toggle_state, enabled) in [
            (ChromeIcon::Close, false, None, true),
            (ChromeIcon::Join, false, None, true),
            (ChromeIcon::Menu, true, None, true),
            (ChromeIcon::Search, false, Some(false), true),
            (ChromeIcon::Search, true, Some(true), true),
            (ChromeIcon::Search, true, Some(true), false),
        ] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let frame = |events| {
                let mut response = None;
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(400.0, 200.0),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            response = Some(
                                ui.add_enabled_ui(enabled, |ui| {
                                    icon_button(
                                        ui,
                                        icon,
                                        "Named action",
                                        IconButtonState {
                                            selected,
                                            toggle_state,
                                            ..Default::default()
                                        },
                                    )
                                })
                                .inner,
                            );
                        });
                    },
                );
                (output, response.unwrap())
            };
            let (output, response) = frame(Vec::new());
            let nodes = output.platform_output.accesskit_update.unwrap().nodes;
            let (target, node) = nodes
                .iter()
                .find(|(_, node)| node.label() == Some("Named action"))
                .expect("the icon exposes its action name");
            assert_eq!(node.role(), egui::accesskit::Role::Button);
            assert_eq!(
                node.toggled(),
                toggle_state.map(|selected| if selected {
                    egui::accesskit::Toggled::True
                } else {
                    egui::accesskit::Toggled::False
                })
            );
            assert_eq!(response.enabled(), enabled);
            if enabled {
                assert!(node.supports_action(egui::accesskit::Action::Click));
            }
            let (_, response) = frame(vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target: *target,
                    data: None,
                },
            )]);
            assert_eq!(response.clicked(), enabled, "icon: {icon:?}");
        }
    }

    #[test]
    fn icon_buttons_show_keyboard_focus_and_publish_named_activation_events() {
        let ctx = egui::Context::default();
        let _ = frame(&ctx, Vec::new());
        let (_, buttons) = frame(&ctx, vec![key(egui::Key::Tab, true)]);
        assert!(ctx.memory(|memory| memory.has_focus(buttons[0].id)));

        let (output, buttons) = frame(
            &ctx,
            vec![key(egui::Key::Tab, false), key(egui::Key::Tab, true)],
        );
        assert!(buttons[1].has_focus());
        assert!(!buttons[0].has_focus());
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::epaint::Shape::Rect(rect) if rect.rect == buttons[1].rect
                && rect.stroke.width == 2.0 && rect.stroke.color == t::accent())));
        assert!(output
            .platform_output
            .events
            .iter()
            .any(|event| matches!(event,
            egui::output::OutputEvent::FocusGained(info)
                if info.typ == egui::WidgetType::Button && info.enabled
                    && info.label.as_deref() == Some("Open accounts"))));

        let (output, buttons) = frame(
            &ctx,
            vec![key(egui::Key::Tab, false), key(egui::Key::Enter, true)],
        );
        assert!(buttons[1].clicked());
        assert!(!buttons[0].clicked());
        assert!(output
            .platform_output
            .events
            .iter()
            .any(|event| matches!(event,
            egui::output::OutputEvent::Clicked(info)
                if info.typ == egui::WidgetType::Button
                    && info.label.as_deref() == Some("Open accounts"))));
    }
}
