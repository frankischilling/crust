use super::*;

impl CrustApp {
    pub(super) fn show_workspace_navigation(
        &mut self,
        ctx: &Context,
        moderation_channel: Option<ChannelId>,
        whisper_unread: u32,
    ) {
        let width = (46.0 * t::font_scale()).max(t::icon_btn() + 12.0);
        SidePanel::left("workspace_navigation")
            .resizable(false)
            .exact_width(width)
            .frame(
                Frame::new()
                    .fill(t::bg_surface())
                    .stroke(egui::Stroke::new(1.0_f32, t::border_subtle()))
                    .inner_margin(Margin::symmetric(2, 10)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    chrome::brand_mark(ui, t::icon_btn());
                    ui.add_space(12.0);
                    if rail_button(ui, ChromeIcon::Join, "Join a channel", false) {
                        self.join_dialog.toggle();
                    }
                    if rail_button(
                        ui,
                        ChromeIcon::Search,
                        "Search all channels",
                        self.global_search.open,
                    ) {
                        self.global_search.request_open();
                    }
                    if rail_button(
                        ui,
                        ChromeIcon::Windows,
                        "Chat windows",
                        self.detached_chats.manager_open,
                    ) {
                        self.detached_chats.manager_open = true;
                    }
                    let whisper_label = if whisper_unread > 0 {
                        format!("Open whispers ({whisper_unread} unread)")
                    } else {
                        "Open whispers".to_owned()
                    };
                    let whispers = chrome::icon_button(
                        ui,
                        ChromeIcon::Whisper,
                        &whisper_label,
                        IconButtonState {
                            selected: self.whispers_visible,
                            toggle_state: Some(self.whispers_visible),
                            ..Default::default()
                        },
                    );
                    if whisper_unread > 0 {
                        ui.painter().circle_filled(
                            whispers.rect.right_top() + egui::vec2(-3.0, 3.0),
                            3.0,
                            t::accent(),
                        );
                    }
                    if whispers.clicked() {
                        self.whispers_visible = !self.whispers_visible;
                        if self.whispers_visible {
                            if let Some(login) = self
                                .active_whisper_login
                                .clone()
                                .or_else(|| self.whisper_order.first().cloned())
                            {
                                self.activate_whisper_thread(&login);
                            }
                        }
                    }
                    if let Some(channel) = moderation_channel {
                        if rail_button(
                            ui,
                            ChromeIcon::Shield,
                            "Moderation tools",
                            self.mod_tools_open,
                        ) {
                            self.mod_tools_open = !self.mod_tools_open;
                            if self.mod_tools_open {
                                self.send_cmd(AppCommand::FetchUnbanRequests { channel });
                            }
                        }
                    }
                });
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    self.show_topbar_account_button(ui, true, false, width);
                    if rail_button(
                        ui,
                        ChromeIcon::Settings,
                        "Open application settings",
                        self.settings_open,
                    ) {
                        self.settings_open = true;
                    }
                    chrome::icon_menu_button(
                        ui,
                        ChromeIcon::Menu,
                        "Workspace menu",
                        Default::default(),
                        |ui| {
                            let (_, status) = connection_indicator(
                                &self.state.connection,
                                self.state.auth.logged_in,
                            );
                            ui.label(
                                RichText::new(format!("Twitch · {status}"))
                                    .color(t::text_secondary()),
                            );
                            ui.separator();
                            if ui.button("Switch channel or window").clicked() {
                                self.open_channel_quick_switch();
                                ui.close_menu();
                            }
                            let controls = ChannelLayoutControls::new(
                                self.channel_layout,
                                self.sidebar_visible,
                                false,
                            );
                            if ui.button(controls.sidebar_label).clicked() {
                                self.activate_sidebar_control();
                                ui.close_menu();
                            }
                            if ui
                                .selectable_label(controls.tabs_selected, "Use top tabs")
                                .clicked()
                            {
                                self.set_channel_layout(ChannelLayout::TopTabs);
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .selectable_label(self.analytics_visible, "Chatter analytics")
                                .clicked()
                            {
                                self.toggle_analytics_visible();
                                ui.close_menu();
                            }
                            if ui
                                .selectable_label(self.perf.visible, "Performance")
                                .clicked()
                            {
                                self.perf.visible = !self.perf.visible;
                                ui.close_menu();
                            }
                            if self.irc_beta_enabled
                                && ui
                                    .selectable_label(self.irc_status_visible, "IRC status")
                                    .clicked()
                            {
                                self.toggle_irc_status_visible();
                                ui.close_menu();
                            }
                        },
                    );
                });
            });
    }
}

fn rail_button(ui: &mut egui::Ui, icon: ChromeIcon, label: &str, selected: bool) -> bool {
    chrome::icon_button(
        ui,
        icon,
        label,
        IconButtonState {
            selected,
            ..Default::default()
        },
    )
    .clicked()
}
