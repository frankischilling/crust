use std::collections::VecDeque;

use egui::{Button, Context, Id, RichText, ScrollArea, Ui};
use regex::{Regex, RegexBuilder};

use crust_core::model::{ChannelId, ChatMessage};
use crust_core::search::contains_ignore_case;

use crate::theme as t;

use super::chrome;

#[derive(Default, Clone)]
pub struct MessageSearchState {
    pub open: bool,
    pub username: String,
    pub keyword: String,
    pub regex: String,
    pub local_history_exhausted: bool,
    request_load_more_local: bool,
    compiled_regex: Option<Regex>,
    compiled_pattern: String,
    regex_error: Option<String>,
    filters_open: bool,
    focus_keyword: bool,
    focused_control: Option<Id>,
    pane: Option<u64>,
}

#[derive(Debug, Clone, Copy)]
pub struct SearchMatchStats {
    pub matched: usize,
    pub total: usize,
}

impl MessageSearchState {
    pub fn settings(&self) -> crust_core::model::PaneSearchSettings {
        crust_core::model::PaneSearchSettings {
            open: self.open, username: self.username.clone(), keyword: self.keyword.clone(), regex: self.regex.clone(),
        }
    }

    pub fn from_settings(settings: &crust_core::model::PaneSearchSettings, pane: Option<u64>) -> Self {
        let mut search = Self {
            open: settings.open, username: settings.username.clone(), keyword: settings.keyword.clone(),
            regex: settings.regex.clone(), pane, ..Default::default()
        };
        search.ensure_regex();
        search
    }

    pub fn for_pane(pane: u64) -> Self {
        Self { pane: Some(pane), ..Default::default() }
    }

    pub fn set_pane(&mut self, pane: Option<u64>) {
        if self.pane != pane {
            self.pane = pane;
            self.focused_control = None;
        }
    }

    fn scope_id(&self, id: Id) -> Id {
        self.pane.map_or(id, |pane| id.with(pane))
    }

    pub(crate) fn field_id(&self, channel: &ChannelId, key: &str) -> Id {
        self.scope_id(search_field_id(channel, key))
    }

    pub fn request_open(&mut self) {
        self.open = true;
        self.focus_keyword = true;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.focus_keyword = false;
        self.focused_control = None;
    }

    pub(crate) fn owns_keyboard(&self, ctx: &Context) -> bool {
        self.open && self.focused_control.is_some_and(|id| {
            ctx.memory(|memory| {
                memory.has_focus(id)
                    || (memory.focused().is_none() && memory.had_focus_last_frame(id))
            }) && ctx.read_response(id).is_some()
        })
    }

    pub fn clear_filters(&mut self) {
        self.username.clear();
        self.keyword.clear();
        self.regex.clear();
        self.request_load_more_local = false;
        self.compiled_regex = None;
        self.compiled_pattern.clear();
        self.regex_error = None;
        self.focus_keyword = true;
    }

    pub fn request_load_more_local(&mut self) {
        self.request_load_more_local = true;
    }

    pub fn take_load_more_local_request(&mut self) -> bool {
        std::mem::take(&mut self.request_load_more_local)
    }

    pub fn is_filtering(&self) -> bool {
        self.open
            && (!self.username.trim().is_empty()
                || !self.keyword.trim().is_empty()
                || !self.regex.trim().is_empty())
    }

    pub fn regex_error(&self) -> Option<&str> {
        self.regex_error.as_deref()
    }

    pub fn active_filter_count(&self) -> usize {
        [
            !self.username.trim().is_empty(),
            !self.keyword.trim().is_empty(),
            !self.regex.trim().is_empty(),
        ]
        .into_iter()
        .filter(|active| *active)
        .count()
    }

    pub fn stats(&mut self, messages: &VecDeque<ChatMessage>) -> SearchMatchStats {
        self.ensure_regex();
        let matched = if self.active_filter_count() == 0 {
            messages.len()
        } else {
            messages.iter().filter(|msg| self.matches(msg)).count()
        };
        SearchMatchStats {
            matched,
            total: messages.len(),
        }
    }

    pub fn matches(&self, msg: &ChatMessage) -> bool {
        let username = self.username.trim();
        if !username.is_empty()
            && !contains_ignore_case(&msg.sender.login, username)
            && !contains_ignore_case(&msg.sender.display_name, username)
        {
            return false;
        }

        let keyword = self.keyword.trim();
        let regex = self.regex.trim();
        if keyword.is_empty() && regex.is_empty() {
            return true;
        }
        let text = msg.plain_text();
        if !keyword.is_empty() && !contains_ignore_case(&text, keyword) {
            return false;
        }

        if regex.is_empty() {
            return true;
        }

        match &self.compiled_regex {
            Some(re) => re.is_match(&text),
            None => false,
        }
    }

    pub fn ensure_regex(&mut self) {
        let pattern = self.regex.trim();
        if pattern == self.compiled_pattern {
            return;
        }

        self.compiled_pattern = pattern.to_owned();
        self.compiled_regex = None;
        self.regex_error = None;

        if pattern.is_empty() {
            return;
        }

        match RegexBuilder::new(pattern).build() {
            Ok(re) => {
                self.compiled_regex = Some(re);
            }
            Err(err) => {
                self.regex_error = Some(err.to_string());
            }
        }
    }
}

pub fn show_message_search_bar(
    ctx: &Context,
    bounds: egui::Rect,
    channel: &ChannelId,
    messages: &VecDeque<ChatMessage>,
    search: &mut MessageSearchState,
) {
    let bounds = bounds.intersect(ctx.screen_rect()).shrink(8.0);
    if !bounds.is_positive() {
        return;
    }
    let id = search.scope_id(Id::new("channel_search_bar").with(channel));
    let keyword_id = search.field_id(channel, "keyword");
    let area = chrome::search_overlay(ctx, id, bounds, |ui| {
        let target = channel.display_name();
        let prompt = if channel.is_irc_server_tab() {
            format!("Search {target}")
        } else if channel.is_irc_query() {
            format!("Search @{target}")
        } else {
            format!("Search #{target}")
        };
        chrome::search_bar_row(ui, |ui| {
            let filters_width = chrome::search_action_width(ui, "Filters");
            let close_width = chrome::search_close_width(ui);
            let width = ui.available_width() - filters_width - close_width - ui.spacing().item_spacing.x * 2.0;
            let field = chrome::search_bar_input(ui, keyword_id, &mut search.keyword, &prompt, width);
            chrome::focus_search_input(ui, &field, &search.keyword, &mut search.focus_keyword);

            let filters_active = search.filters_open || !search.username.is_empty() || !search.regex.is_empty();
            if chrome::search_action(ui, "Filters", filters_width, filters_active)
                .on_hover_text("Search by sender or regular expression").clicked()
            {
                search.filters_open = !search.filters_open;
            }
            if chrome::search_close(ui, close_width).clicked() {
                search.close();
            }
        });
        if !search.open {
            return;
        }
        if search.filters_open {
            ui.separator();
            let filters_height = (ui.available_height() - 24.0).clamp(24.0, 170.0);
            ScrollArea::vertical()
                .id_salt("filters")
                .max_height(filters_height)
                .min_scrolled_height(0.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let username = search.field_id(channel, "username");
                    let regex = search.field_id(channel, "regex");
                    search_field(ui, username, "Sender", "Username", &mut search.username, false);
                    search_field(ui, regex, "Regex", r"^!|https?://", &mut search.regex, true);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Clear").on_hover_text("Clear the query and filters").clicked() {
                            search.clear_filters();
                        }
                        let label = if search.local_history_exhausted { "No older messages" } else { "Load older messages" };
                        if ui.add_enabled(!search.local_history_exhausted, Button::new(label))
                            .on_hover_text("Search earlier messages saved on this computer").clicked()
                        {
                            search.request_load_more_local();
                        }
                    });
                });
        }
        search.ensure_regex();
        if let Some(error) = search.regex_error() {
            ui.add(egui::Label::new(RichText::new("Invalid regular expression")
                .font(t::small()).color(t::red())).truncate()).on_hover_text(error);
        } else if search.is_filtering() {
            let stats = search.stats(messages);
            let summary = if stats.matched == 0 {
                "No matches in loaded messages".to_owned()
            } else {
                format!("{} of {} messages", stats.matched, stats.total)
            };
            ui.add(egui::Label::new(RichText::new(summary)
                .font(t::tiny()).color(t::text_muted())).truncate());
        }
    }).response;

    search.focused_control = ctx.memory(|memory| memory.focused()).filter(|id| {
        search.open && ctx.read_response(*id).is_some_and(|response| {
            response.layer_id == area.layer_id && area.rect.contains_rect(response.rect)
        })
    });
}

fn search_field(
    ui: &mut Ui, id: Id, label: &str, hint: &str, text: &mut String, code: bool,
) {
    ui.horizontal(|ui| {
        let label_width = (ui.available_width() * 0.30).min(68.0);
        let field_width = (ui.available_width() - label_width - ui.spacing().item_spacing.x).max(1.0);
        let caption = ui.add_sized(
            [label_width, 23.0],
            egui::Label::new(RichText::new(label).font(t::small())).truncate(),
        );
        let mut edit = egui::TextEdit::singleline(text).id(id).hint_text(hint)
            .margin(egui::Margin::symmetric(5, 3)).desired_width((field_width - 10.0).max(1.0));
        if code {
            edit = edit.code_editor().lock_focus(false);
        }
        ui.add_sized([field_width, 23.0], edit).labelled_by(caption.id);
    });
}

fn search_field_id(channel: &ChannelId, key: &str) -> Id {
    Id::new("message_search_field").with(channel.as_str()).with(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(
        ctx: &Context, search: &mut MessageSearchState, width: f32, events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 300.0))),
            events,
            ..Default::default()
        }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                if search.open {
                    show_message_search_bar(
                        ctx, ui.available_rect_before_wrap(),
                        &ChannelId::new("rustlang"), &VecDeque::new(), search,
                    );
                }
                ui.label("Transcript row");
            });
        })
    }

    #[test]
    fn channel_search_stays_in_its_viewport_and_tucks_filters_away() {
        for width in [180.0, 360.0, 1200.0] {
            let ctx = Context::default();
            ctx.set_embed_viewports(false);
            let mut search = MessageSearchState::default();
            search.request_open();
            frame(&ctx, &mut search, width, Vec::new());
            let output = frame(&ctx, &mut search, width, Vec::new());
            assert_eq!(output.viewport_output.len(), 1);
            let field = |key| search_field_id(&ChannelId::new("rustlang"), key);
            assert!(ctx.memory(|m| m.has_focus(field("keyword"))));
            assert!(ctx.read_response(field("username")).is_none());
            assert!(ctx.read_response(field("regex")).is_none());
            let edit = ctx.read_response(field("keyword")).unwrap().rect;
            assert!(edit.width() > 30.0 && edit.left() >= 0.0 && edit.right() <= width,
                "search field {edit:?} should fit at width {width}");
            search.filters_open = true;
            frame(&ctx, &mut search, width, Vec::new());
            assert!(ctx.read_response(field("username")).is_some());
            assert!(ctx.read_response(field("regex")).is_some());
        }
    }

    #[test]
    fn floating_search_preserves_transcript_position_and_aligns_actions() {
        let ctx = Context::default();
        let mut search = MessageSearchState::default();
        let width = 1200.0;
        let painted_text = |output: &egui::FullOutput, label: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    Some(egui::Rect::from_min_size(text.pos, text.galley.size()))
                }
                _ => None,
            }).unwrap()
        };
        let before = frame(&ctx, &mut search, width, Vec::new());
        search.request_open();
        frame(&ctx, &mut search, width, Vec::new());
        let after = frame(&ctx, &mut search, width, Vec::new());
        assert_eq!(painted_text(&before, "Transcript row"), painted_text(&after, "Transcript row"));
        let filters = painted_text(&after, "Filters");
        let close = painted_text(&after, "Close");
        assert!((filters.center().y - close.center().y).abs() <= 1.0);
        let search_layer = egui::LayerId::new(
            egui::Order::Foreground,
            Id::new("channel_search_bar").with(ChannelId::new("rustlang")),
        );
        assert_eq!(ctx.layer_id_at(filters.center()), Some(search_layer));
        assert_ne!(ctx.layer_id_at(egui::pos2(30.0, filters.center().y)), Some(search_layer));
        assert_ne!(ctx.layer_id_at(egui::pos2(width * 0.5, filters.bottom() + 30.0)), Some(search_layer));
    }

    #[test]
    fn opening_with_a_click_keeps_the_focus_request_until_the_next_frame() {
        let ctx = Context::default();
        let mut search = MessageSearchState::default();
        search.request_open();
        frame(&ctx, &mut search, 360.0, [true, false].map(|pressed| egui::Event::PointerButton {
            pos: egui::pos2(4.0, 4.0),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }).to_vec());
        assert!(search.focus_keyword);
        frame(&ctx, &mut search, 360.0, Vec::new());
        frame(&ctx, &mut search, 360.0, vec![egui::Event::Text("needle".into())]);
        assert_eq!(search.keyword, "needle");
    }

    #[test]
    fn closing_search_disables_filters_and_reopening_restores_them() {
        let mut search = MessageSearchState::default();
        search.request_open();
        search.keyword = "needle".to_owned();
        assert!(search.is_filtering());
        search.close();
        assert!(!search.is_filtering());
        assert_eq!(search.keyword, "needle");
        search.request_open();
        assert!(search.is_filtering());
    }

    #[test]
    fn reopening_search_selects_the_existing_keyword() {
        let ctx = Context::default();
        let mut search = MessageSearchState::default();
        search.keyword = "café 🙂".into();
        search.request_open();
        frame(&ctx, &mut search, 1000.0, Vec::new());
        frame(&ctx, &mut search, 1000.0, Vec::new());
        frame(&ctx, &mut search, 1000.0, vec![egui::Event::Text("replacement".into())]);
        assert_eq!(search.keyword, "replacement");
        search.request_open();
        frame(&ctx, &mut search, 420.0, Vec::new());
        frame(&ctx, &mut search, 420.0, vec![egui::Event::Text("updated".into())]);
        assert_eq!(search.keyword, "updated");
    }

    #[test]
    fn search_fields_keep_focus_while_typing_and_resizing() {
        let ctx = Context::default();
        let channel = ChannelId::new("rustlang");
        let mut search = MessageSearchState::default();
        search.request_open();
        search.filters_open = true;
        frame(&ctx, &mut search, 1000.0, Vec::new());
        frame(&ctx, &mut search, 1000.0, Vec::new());
        assert!(ctx.memory(|m| m.has_focus(search_field_id(&channel, "keyword"))));

        for (key, first, second) in [("username", "alice", "bob"), ("regex", "^test", "$" )] {
            ctx.memory_mut(|m| m.request_focus(search_field_id(&channel, key)));
            frame(&ctx, &mut search, 1000.0, vec![egui::Event::Text(first.to_owned())]);
            assert!(ctx.memory(|m| m.has_focus(search_field_id(&channel, key))),
                "focus lost before resize in {key}: {:?}; values = {:?}, {:?}, {:?}",
                ctx.memory(|m| m.focused()), search.username, search.keyword, search.regex);
            frame(&ctx, &mut search, 420.0, vec![egui::Event::Text(second.to_owned())]);
            assert!(ctx.memory(|m| m.has_focus(search_field_id(&channel, key))),
                "focus lost after resize in {key}: {:?}; values = {:?}, {:?}, {:?}",
                ctx.memory(|m| m.focused()), search.username, search.keyword, search.regex);
        }
        assert_eq!(search.username, "alicebob");
        assert_eq!(search.regex, "^test$");
        assert!(search.keyword.is_empty());
        assert_eq!(search.compiled_pattern, "^test$");

        search.clear_filters();
        frame(&ctx, &mut search, 420.0, Vec::new());
        assert!(ctx.memory(|m| m.has_focus(search_field_id(&channel, "keyword"))));
    }
}
