use std::collections::HashMap;

use egui::{Color32, Context, Frame, RichText, TopBottomPanel};

use crust_core::model::ChannelId;
use crust_core::plugins::{PluginUiHostSlot, PluginUiSnapshot};
use crust_core::AppState;

use crate::theme as t;

use super::plugin_ui::{
    has_host_panels_for_slot, render_host_panels_for_slot, PluginUiSessionState,
};

/// Stream status snapshot for one channel, populated via FetchUserProfile.
#[derive(Clone)]
pub struct StreamStatusInfo {
    pub is_live: bool,
    pub title: Option<String>,
    pub game: Option<String>,
    pub viewers: Option<u64>,
}

pub fn show_channel_info_bars(
    ctx: &Context,
    state: &AppState,
    stream_statuses: &HashMap<String, StreamStatusInfo>,
    channel_points: &HashMap<ChannelId, u64>,
    plugin_ui: &PluginUiSnapshot,
    plugin_ui_session: &mut PluginUiSessionState,
) {
    // Shows live/offline status, viewer count and stream title for the
    // currently active channel. Hidden when no channel is active.
    if let Some(active_ch) = state.active_channel.as_ref() {
        // Virtual views have no stream status or channel-specific bars.
        if active_ch.is_virtual() {
            return;
        }
        if !active_ch.is_twitch() {
            let topic = state.channels.get(active_ch).and_then(|channel| channel.topic.as_deref()).unwrap_or("");
            if !topic.is_empty() || has_host_panels_for_slot(plugin_ui, PluginUiHostSlot::ChannelHeader) {
            TopBottomPanel::top("stream_info_bar")
                .frame(
                    Frame::new()
                        .fill(t::bg_surface())
                        .inner_margin(egui::Margin {
                            left: 8,
                            right: 8,
                            top: 0,
                            bottom: 2,
                        })
                        .stroke(egui::Stroke::NONE),
                )
                .show(ctx, |ui| {
                    let prefix = if active_ch.is_irc_query() {
                        "@"
                    } else if active_ch.is_kick() || active_ch.is_irc_server_tab() {
                        ""
                    } else {
                        "#"
                    };
                    let platform = if active_ch.is_kick() { "Kick" } else { "IRC" };
                    let bar_w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("{prefix}{}", active_ch.display_name()))
                                    .strong()
                                    .font(t::small())
                                    .color(t::text_primary()),
                            )
                            .truncate(),
                        );
                        if bar_w > 120.0 {
                            ui.label(
                                RichText::new(platform)
                                    .font(t::small())
                                    .color(t::text_secondary()),
                            );
                        }
                        if !topic.is_empty() && bar_w > 200.0 {
                            ui.label(RichText::new("-").font(t::small()).color(t::text_muted()));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(topic)
                                        .font(t::small())
                                        .color(t::text_secondary()),
                                )
                                .truncate(),
                            );
                        }
                    });
                    if has_host_panels_for_slot(plugin_ui, PluginUiHostSlot::ChannelHeader) {
                        ui.add_space(6.0);
                        render_host_panels_for_slot(
                            ui,
                            plugin_ui,
                            plugin_ui_session,
                            PluginUiHostSlot::ChannelHeader,
                        );
                    }
                });
            }
        } else {
            let login = active_ch.display_name().to_ascii_lowercase();
            let status = stream_statuses.get(&login);
            // Subtle red tint on the bar background when the channel is live.
            let bar_is_live = status.map(|s| s.is_live).unwrap_or(false);
            let bar_fill = if bar_is_live {
                t::live_tint_bg()
            } else {
                t::bg_surface()
            };
            TopBottomPanel::top("stream_info_bar")
                .frame(
                    Frame::new()
                        .fill(bar_fill)
                        .inner_margin(egui::Margin {
                            left: 8,
                            right: 8,
                            top: 0,
                            bottom: 2,
                        })
                        .stroke(egui::Stroke::NONE),
                )
                .show(ctx, |ui| {
                    let bar_w = ui.available_width();
                    let compact = bar_w < 640.0;
                    let ultra_compact = bar_w < 360.0;
                    let show_viewers = bar_w >= 420.0;
                    let show_game = bar_w >= 700.0;
                    let show_title = bar_w >= 260.0;

                    // Thin accent stripe on the very left edge when live.
                    if bar_is_live {
                        let br = ui.max_rect();
                        let strip =
                            egui::Rect::from_min_size(br.left_top(), egui::vec2(3.0, br.height()));
                        ui.painter().rect_filled(strip, 0.0, t::red());
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = if ultra_compact { 4.0 } else { 8.0 };
                        let points = channel_points.get(active_ch).copied();
                        match status {
                            None => {
                                // Not fetched yet - show the channel name only.
                                let ch_prefix =
                                    if active_ch.is_irc_query() {
                                        "@"
                                    } else if active_ch.is_kick() || active_ch.is_irc_server_tab() {
                                        ""
                                    } else {
                                        "#"
                                    };
                                ui.label(
                                    RichText::new(format!(
                                        "{ch_prefix}{}",
                                        active_ch.display_name()
                                    ))
                                    .strong()
                                    .font(t::small())
                                    .color(t::text_primary()),
                                );
                                if let Some(pts) = points {
                                    points_pill(ui, pts, bar_fill);
                                }
                                if !ultra_compact {
                                    ui.label(
                                        RichText::new("Fetching stream status...")
                                            .font(t::small())
                                            .color(t::text_secondary()),
                                    );
                                }
                            }
                            Some(s) => {
                                let status_text = if s.is_live { "LIVE" } else { "OFFLINE" };
                                let status_col = if s.is_live { t::red() } else { t::text_muted() };
                                let status_bg = if s.is_live {
                                    t::danger_soft_bg()
                                } else {
                                    t::alpha(t::text_muted(), 20)
                                };
                                let status_text_color = t::readable_text_color(
                                    status_col,
                                    bar_fill.blend(status_bg),
                                );

                                egui::Frame::new()
                                    .fill(status_bg)
                                    .stroke(egui::Stroke::new(1.0_f32, status_col.gamma_multiply(0.5)))
                                    .corner_radius(t::RADIUS_SM)
                                    .inner_margin(egui::Margin::symmetric(6, 1))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            ui.label(
                                                RichText::new("●")
                                                    .font(t::small())
                                                    .color(status_text_color),
                                            );
                                            if !ultra_compact {
                                                ui.label(
                                                    RichText::new(status_text)
                                                        .font(t::small())
                                                        .color(status_text_color)
                                                        .strong(),
                                                );
                                            }
                                        });
                                    });

                                let ch_prefix2 =
                                    if active_ch.is_irc_query() {
                                        "@"
                                    } else if active_ch.is_kick() || active_ch.is_irc_server_tab() {
                                        ""
                                    } else {
                                        "#"
                                    };
                                ui.label(
                                    RichText::new(format!(
                                        "{ch_prefix2}{}",
                                        active_ch.display_name()
                                    ))
                                    .strong()
                                    .font(t::small())
                                    .color(t::text_primary()),
                                );

                                if let Some(pts) = points {
                                    points_pill(ui, pts, bar_fill);
                                }

                                // Viewer count (live only)
                                if s.is_live {
                                    if show_viewers {
                                        if let Some(viewers) = s.viewers {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} viewers",
                                                    fmt_viewers(viewers)
                                                ))
                                                .font(t::small())
                                                .color(t::text_secondary()),
                                            );
                                        }
                                    }

                                    // Game
                                    if show_game {
                                        if let Some(ref game) = s.game {
                                            if !game.is_empty() {
                                                ui.label(
                                                    RichText::new(game.as_str())
                                                        .font(t::small())
                                                        .color(t::text_secondary()),
                                                );
                                            }
                                        }
                                    }

                                    // Stream title uses any remaining horizontal space.
                                    if show_title {
                                        if let Some(ref title) = s.title {
                                            if !title.is_empty() {
                                                let rem = ui.available_width();
                                                let min_title_w = if ultra_compact {
                                                    24.0
                                                } else if compact {
                                                    56.0
                                                } else {
                                                    140.0
                                                };
                                                if rem > min_title_w {
                                                    ui.add_sized(
                                                        [rem, 16.0],
                                                        egui::Label::new(
                                                            RichText::new(title.as_str())
                                                                .font(t::small())
                                                                .color(t::text_secondary()),
                                                        )
                                                        .truncate(),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                } else if let Some(ref title) = s.title {
                                    if !title.is_empty() && show_title {
                                        let rem = ui.available_width();
                                        let min_title_w = if ultra_compact {
                                            24.0
                                        } else if compact {
                                            56.0
                                        } else {
                                            80.0
                                        };
                                        if rem > min_title_w {
                                            ui.add_sized(
                                                [rem, 16.0],
                                                egui::Label::new(
                                                    RichText::new(title.as_str())
                                                        .font(t::small())
                                                        .color(t::text_secondary()),
                                                )
                                                .truncate(),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    });
                    if has_host_panels_for_slot(plugin_ui, PluginUiHostSlot::ChannelHeader) {
                        ui.add_space(6.0);
                        render_host_panels_for_slot(
                            ui,
                            plugin_ui,
                            plugin_ui_session,
                            PluginUiHostSlot::ChannelHeader,
                        );
                    }
                });

            // Twitch room modes wrap below the stream information when the
            // active labels need more than one row.
            let room = state.channels.get(active_ch).map(|ch| &ch.room_state);
            let live_viewers = status.and_then(|s| if s.is_live { s.viewers } else { None });
            let has_active_modes = room
                .map(|rs| {
                    rs.emote_only
                        || rs.subscribers_only
                        || rs.r9k
                        || rs.followers_only.map(|v| v >= 0).unwrap_or(false)
                        || rs.slow_mode.map(|v| v > 0).unwrap_or(false)
                })
                .unwrap_or(false)
                || live_viewers.is_some();
            if has_active_modes {
                TopBottomPanel::top("room_state_bar")
                    .min_height((t::pills_font_size() + 10.0).max(20.0 * t::font_scale()))
                    .frame(
                        Frame::new()
                            .fill(t::bg_base())
                            .inner_margin(egui::Margin::symmetric(8, 2))
                            .stroke(egui::Stroke::NONE),
                    )
                    .show(ctx, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.spacing_mut().item_spacing.y = 4.0;
                            if let Some(rs) = room {
                                if rs.emote_only {
                                    room_state_pill(ui, "Emote Only", t::accent());
                                }
                                if rs.subscribers_only {
                                    room_state_pill(ui, "Sub Only", t::gold());
                                }
                                if let Some(slow) = rs.slow_mode {
                                    if slow > 0 {
                                        room_state_pill(ui, &format!("Slow {slow}s"), t::yellow());
                                    }
                                }
                                if let Some(fol) = rs.followers_only {
                                    if fol >= 0 {
                                        let label = format_followers_only_label(fol);
                                        room_state_pill(ui, &label, t::text_secondary());
                                    }
                                }
                                if rs.r9k {
                                    room_state_pill(ui, "R9K", t::text_muted());
                                }
                            }
                            if let Some(viewers) = live_viewers {
                                room_state_pill(
                                    ui,
                                    &format!("Viewers {}", fmt_viewers(viewers)),
                                    t::raid_cyan(),
                                );
                            }
                        });
                    });
            }
        }

        // Pinned message strip (Twitch/Kick pinned/elevated messages).
        // Show the latest pinned message near the top of chat.
        let latest_pinned = state.channels.get(active_ch).and_then(|ch| {
            ch.messages
                .iter()
                .rev()
                .find(|m| m.flags.is_pinned && !m.flags.is_deleted)
                .map(|m| (m.sender.display_name.clone(), m.raw_text.clone()))
        });
        if let Some((sender, text)) = latest_pinned {
            let fill = t::warning_soft_bg();
            let background = t::bg_base().blend(fill);
            TopBottomPanel::top("pinned_message_bar")
                .exact_height((24.0 * t::font_scale()).max(t::chat_font_size() + 8.0))
                .frame(
                    Frame::new()
                        .fill(fill)
                        .inner_margin(egui::Margin::symmetric(8, 3))
                        .stroke(egui::Stroke::new(1.0_f32, t::gold().gamma_multiply(0.45))),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        ui.label(
                            RichText::new("📌 Pinned")
                                .font(t::small())
                                .strong()
                                .color(t::readable_text_color(t::gold(), background)),
                        );
                        ui.label(RichText::new("|").font(t::small()).color(t::text_muted()));
                        ui.label(
                            RichText::new(format!("{sender}:"))
                                .font(t::small())
                                .strong()
                                .color(t::text_primary()),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(text)
                                    .font(t::small())
                                    .color(t::readable_text_color(t::text_secondary(), background)),
                            )
                            .truncate(),
                        );
                    });
                });
        }
    }
}

/// Channel-points balance pill shown next to the channel name in the info
/// bar. Uses the accent palette so it reads as a viewer-focused metric, not
/// a room-state or moderation flag.
fn points_pill(ui: &mut egui::Ui, balance: u64, background: Color32) {
    let color = t::gold();
    let fill = t::alpha(color, 22);
    let text_color = t::readable_text_color(color, background.blend(fill));
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, color.gamma_multiply(0.5)))
        .corner_radius(t::RADIUS_SM)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("★ {} pts", fmt_points(balance)))
                    .font(t::small())
                    .color(text_color)
                    .strong(),
            )
            .on_hover_text(format!("Channel points balance: {balance}"));
        });
}

fn fmt_points(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 10_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Render a tiny colored pill label (used for room-state modes in the stream bar).
fn room_state_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let fill = t::alpha(color, 20);
    let text_color = t::readable_text_color(color, t::bg_base().blend(fill));
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0_f32, color.gamma_multiply(0.4)))
        .corner_radius(t::RADIUS_SM)
        .inner_margin(egui::Margin::symmetric(5, 0));
    let margin = frame.total_margin().sum();
    let width = (ui.max_rect().width() - margin.x).max(1.0);
    let galley = ui
        .painter()
        .layout(text.to_owned(), t::pills_font(), text_color, width);
    // Reserve the whole pill before drawing so the row can wrap it as one item.
    ui.allocate_ui_with_layout(
        galley.size() + margin,
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            frame.show(ui, |ui| {
                ui.add(egui::Label::new(galley));
            });
        },
    );
}

fn fmt_viewers(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_followers_only_label(minutes: i32) -> String {
    if minutes <= 0 {
        return "Followers-only".to_owned();
    }

    let total = minutes as i64;
    let days = total / 1_440;
    let hours = (total % 1_440) / 60;
    let mins = total % 60;

    let mut parts: Vec<String> = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 && parts.len() < 2 {
        parts.push(format!("{hours}h"));
    }
    if mins > 0 && parts.len() < 2 {
        parts.push(format!("{mins}m"));
    }
    if parts.is_empty() {
        parts.push("0m".to_owned());
    }

    format!("Followers-only {}", parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_room_modes_wrap_without_clipping_the_chat_header() {
        let channel = ChannelId::new("room");
        let mut state = AppState::default();
        state.join_channel(channel.clone());
        state.channels.get_mut(&channel).unwrap().room_state = crust_core::model::RoomState {
            emote_only: true,
            subscribers_only: true,
            slow_mode: Some(120),
            followers_only: Some(10_000),
            r9k: true,
        };
        let expected = [
            "Emote Only",
            "Sub Only",
            "Slow 120s",
            "Followers-only 6d 22h",
            "R9K",
        ];
        for width in [150.0, 280.0, 480.0] {
            let ctx = Context::default();
            for frame in 0..3 {
                let mut header_bottom = 0.0;
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 600.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        show_channel_info_bars(
                            ctx,
                            &state,
                            &HashMap::new(),
                            &HashMap::new(),
                            &PluginUiSnapshot::default(),
                            &mut PluginUiSessionState::default(),
                        );
                        header_bottom = ctx.available_rect().top();
                    },
                );
                if frame < 2 {
                    continue;
                }
                for label in expected {
                    let text = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                            _ => None,
                        })
                        .unwrap_or_else(|| panic!("mode {label:?} is missing at width {width}"));
                    let rect = text.galley.rect.translate(text.pos.to_vec2());
                    assert!(
                        rect.left() >= 0.0 && rect.right() <= width + 1.0,
                        "{label} escapes a {width}-point header: {rect:?}"
                    );
                    assert!(rect.bottom() <= header_bottom + 1.0,
                        "{label} overlaps chat below the header: {rect:?}, header bottom {header_bottom}");
                    let natural_width = ctx.fonts(|fonts| {
                        fonts.layout_no_wrap(label.to_owned(), t::pills_font(), Color32::WHITE).size().x
                    });
                    if natural_width <= width - 28.0 {
                        assert_eq!(
                            text.galley.rows.len(), 1,
                            "a whole pill must move to the next row before splitting its label"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn virtual_views_do_not_render_channel_status_bars() {
        for channel in [
            ChannelId::live_feed(),
            ChannelId::mentions(),
            ChannelId::new("room"),
        ] {
            let ctx = Context::default();
            let mut state = AppState::default();
            state.join_channel(channel.clone());
            let mut remaining_height = 0.0;
            let output = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1000.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    show_channel_info_bars(
                        ctx,
                        &state,
                        &HashMap::new(),
                        &HashMap::new(),
                        &PluginUiSnapshot::default(),
                        &mut PluginUiSessionState::default(),
                    );
                    remaining_height = ctx.available_rect().height();
                },
            );
            let has_loading_status = output.shapes.iter().any(|shape| {
                matches!(&shape.shape, egui::Shape::Text(text)
                    if text.galley.text() == "Fetching stream status...")
            });
            if channel.is_virtual() {
                assert_eq!(
                    remaining_height, 600.0,
                    "virtual views need no stream header"
                );
                assert!(!has_loading_status);
            } else {
                assert!(remaining_height < 600.0);
                assert!(
                    has_loading_status,
                    "a joined channel retains its loading status"
                );
            }
        }
    }
}
