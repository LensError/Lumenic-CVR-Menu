mod group_detail;
mod user_detail;

pub use group_detail::{render_group_detail_view, render_group_invite_modal};
pub use user_detail::render_user_detail_view;

use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, TextAlign, UiContext};

use crate::content_browser::render_instance_detail_view;
use crate::icons;
use crate::state::{AppState, FriendEntryItem, RecentUserEntryItem, UiAction};
use crate::theme::{
    push_click, tint_alpha, border_subtle, card_bg, card_inner_bg, EMERALD, RED,
    SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
    TILE_DISABLED_BG,
};

/// Renders the Phase 3C Friends page (Online / All / Offline filter + search + quick actions).
pub fn render_friends_page(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    if let Some(inst) = state.host.content.instance_detail.take() {
        render_instance_detail_view(ui, state, &inst, accent, actions);
        state.host.content.instance_detail = Some(inst);
        return;
    }
    if let Some(gd) = state.host.social.group_detail.take() {
        render_group_detail_view(ui, state, &gd, accent, actions);
        state.host.social.group_detail = Some(gd);
        return;
    }
    if let Some(detail) = state.host.social.user_detail.take() {
        render_user_detail_view(ui, state, &detail, accent, actions);
        state.host.social.user_detail = Some(detail);
        return;
    }

    let online_count = state
        .host
        .social
        .friends
        .iter()
        .filter(|f| f.is_online)
        .count();
    let total_count = state.host.social.friends.len();
    let recent_count = state.host.social.recent_users.len();
    if !state.host.enable_recent_history && state.main_menu.friends_filter == 3 {
        state.main_menu.friends_filter = 0;
    }
    let is_recent_tab = state.host.enable_recent_history && state.main_menu.friends_filter == 3;

    ui.col(|ui| {
        // Header bar: Title + Filter + Search + Refresh
        ui.row(|ui| {
            icons::icon(ui, icons::PLAYERS, 17.0).fg(accent);
            let header_title = if is_recent_tab {
                format!("Recently Seen ({recent_count})")
            } else {
                format!("Friends ({online_count} / {total_count})")
            };
            ui.txt(&header_title)
                .sz(crate::theme::fs(15.0))
                .bold()
                .fg(TEXT_PRIMARY);

            ui.col(|_| {}).grow(1.0);

            for (idx, lbl_key) in [
                (0usize, "common.online"),
                (1usize, "common.all"),
                (2usize, "common.offline"),
                (3usize, "social.recently_seen"),
            ] {
                if idx == 3 && !state.host.enable_recent_history {
                    continue;
                }
                let lbl = crate::i18n::t(lbl_key);
                let active = state.main_menu.friends_filter == idx;
                if ui
                    .tap_btn_with(&format!("mm_fr_f_{idx}"), |ui| {
                        ui.txt(lbl.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                            .grow(1.0);
                    })
                    .px(10.0)
                    .py(5.5)
                    .bg(if active {
                        crate::theme::tint_bg(accent, 50)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(5.5, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    state.main_menu.friends_filter = idx;
                }
            }

            if ui
                .tap_btn_with("mm_fr_refresh", |ui| {
                    icons::icon(ui, icons::RELOAD, 14.0).fg(TEXT_PRIMARY);
                })
                .center()
                .p(6.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(5.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::SocialRefreshFriends);
            }
        })
        .align_center()
        .px(12.0)
        .py(8.0)
        .gap(7.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.0, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        // Friends Grid (3 columns) or Recently Seen Users Grid (2 columns)
        ui.col(|ui| {
            let q = crate::main_menu::page_filter_query(state);
            let filter_mode = state.main_menu.friends_filter;
            if filter_mode == 3 {
                let filtered_recent: Vec<RecentUserEntryItem> = state
                    .host
                    .social
                    .recent_users
                    .iter()
                    .filter(|u| {
                        q.is_empty()
                            || u.name.to_ascii_lowercase().contains(&q)
                            || u.world_name.to_ascii_lowercase().contains(&q)
                            || u.instance_name.to_ascii_lowercase().contains(&q)
                            || u.instance_privacy.to_ascii_lowercase().contains(&q)
                            || u.rank.to_ascii_lowercase().contains(&q)
                    })
                    .cloned()
                    .collect();

                if !q.is_empty() && !state.host.social.recent_users.is_empty() {
                    ui.row(|ui| {
                        ui.txt(&crate::i18n::tf(
                            "friends.showing_recent",
                            &[
                                ("shown", &filtered_recent.len().to_string()),
                                ("total", &state.host.social.recent_users.len().to_string()),
                            ],
                        ))
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .grow(1.0);
                        if ui
                            .tap_btn_with("mm_fr_recent_reset", |ui| {
                                ui.txt(crate::i18n::t("friends.clear_search").as_ref())
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(accent);
                            })
                            .min_h(tap_h())
                            .px(10.0)
                            .bg(crate::theme::tint_bg(accent, 26))
                            .hover_bg(crate::theme::tint_bg(accent, 52))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(5.0, 1.0)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.search_input.set_text("");
                        }
                    })
                    .align_center()
                    .px(4.0);
                }

                if filtered_recent.is_empty() {
                    let has_q = !q.is_empty();
                    let clear_lbl = crate::i18n::t("friends.clear_search");
                    let none_yet = state.host.social.recent_users.is_empty();
                    let title = crate::i18n::t(if none_yet {
                        "friends.recent_empty_title"
                    } else {
                        "friends.recent_nomatch_title"
                    });
                    let sub = crate::i18n::t(if has_q {
                        "friends.recent_nomatch_sub"
                    } else {
                        "friends.recent_empty_sub"
                    });
                    if empty_state(
                        ui,
                        icons::PLAYERS,
                        title.as_ref(),
                        sub.as_ref(),
                        if has_q {
                            Some(("mm_fr_recent_empty_clr", clear_lbl.as_ref()))
                        } else {
                            None
                        },
                        accent,
                        actions,
                    ) {
                        state.main_menu.search_input.set_text("");
                    }
                } else {
                    let recent_rect = ui
                        .scroll("mm_fr_recent_grid", |ui| {
                            for chunk in filtered_recent.chunks(2) {
                                ui.row(|ui| {
                                    for u in chunk {
                                        render_recent_user_card(ui, state, u, accent, actions);
                                    }
                                    for _ in chunk.len()..2 {
                                        ui.col(|_| {}).grow(1.0);
                                    }
                                })
                                .gap(8.0);
                            }
                        })
                        .grow(1.0)
                        .gap(8.0)
                        .prev_rect();
                    crate::widgets::scroll_to_top_overlay(
                        ui,
                        "mm_fr_recent_grid",
                        "mm_fr_recent_top",
                        recent_rect,
                        accent,
                        actions,
                    );
                }
            } else {
                let filtered: Vec<FriendEntryItem> = state
                    .host
                    .social
                    .friends
                    .iter()
                    .filter(|f| {
                        let match_status = match filter_mode {
                            0 => f.is_online,
                            2 => !f.is_online,
                            _ => true,
                        };
                        let match_q = q.is_empty()
                            || f.name.to_ascii_lowercase().contains(&q)
                            || f.instance_name.to_ascii_lowercase().contains(&q)
                            || f.instance_privacy.to_ascii_lowercase().contains(&q);
                        match_status && match_q
                    })
                    .cloned()
                    .collect();

                if !q.is_empty() && !state.host.social.friends.is_empty() {
                    ui.row(|ui| {
                        ui.txt(&crate::i18n::tf(
                            "friends.showing_friends",
                            &[
                                ("shown", &filtered.len().to_string()),
                                ("total", &state.host.social.friends.len().to_string()),
                            ],
                        ))
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .grow(1.0);
                        if ui
                            .tap_btn_with("mm_fr_filter_reset", |ui| {
                                ui.txt(crate::i18n::t("friends.clear_search").as_ref())
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(accent);
                            })
                            .min_h(tap_h())
                            .px(10.0)
                            .bg(crate::theme::tint_bg(accent, 26))
                            .hover_bg(crate::theme::tint_bg(accent, 52))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(5.0, 1.0)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.search_input.set_text("");
                        }
                    })
                    .align_center()
                    .px(4.0);
                }

                if filtered.is_empty() {
                    let has_q = !q.is_empty();
                    let no_friends = state.host.social.friends.is_empty();
                    let clear_lbl = crate::i18n::t("friends.clear_search");
                    let all_lbl = crate::i18n::t("friends.show_all");
                    let refresh_lbl = crate::i18n::t("common.refresh");
                    let (title, sub, btn) = if has_q {
                        (
                            crate::i18n::t("friends.nomatch_title"),
                            crate::i18n::t("friends.nomatch_sub"),
                            Some(("mm_fr_empty_clr", clear_lbl.as_ref())),
                        )
                    } else if no_friends {
                        (
                            crate::i18n::t("friends.none_title"),
                            crate::i18n::t("friends.none_sub"),
                            Some(("mm_fr_empty_refresh", refresh_lbl.as_ref())),
                        )
                    } else if filter_mode == 0 {
                        (
                            crate::i18n::t("friends.none_online_title"),
                            crate::i18n::t("friends.none_online_sub"),
                            Some(("mm_fr_empty_all", all_lbl.as_ref())),
                        )
                    } else {
                        (
                            crate::i18n::t("friends.none_offline_title"),
                            crate::i18n::t("friends.none_offline_sub"),
                            Some(("mm_fr_empty_all", all_lbl.as_ref())),
                        )
                    };
                    if empty_state(
                        ui,
                        icons::PLAYERS,
                        title.as_ref(),
                        sub.as_ref(),
                        btn,
                        accent,
                        actions,
                    ) {
                        if has_q {
                            state.main_menu.search_input.set_text("");
                        } else if no_friends {
                            actions.push(UiAction::SocialRefreshFriends);
                        } else {
                            state.main_menu.friends_filter = 1;
                        }
                    }
                } else {
                    let fr_rect = ui
                        .scroll("mm_fr_grid", |ui| {
                            let cols = if crate::theme::text_box(1.0) > 1.2 { 2 } else { 3 };
                            for chunk in filtered.chunks(cols) {
                                ui.row(|ui| {
                                    for fr in chunk {
                                        render_friend_card(ui, state, fr, accent, actions);
                                    }
                                    for _ in chunk.len()..cols {
                                        ui.col(|_| {}).grow(1.0);
                                    }
                                })
                                .gap(8.0);
                            }
                        })
                        .grow(1.0)
                        .gap(8.0)
                        .prev_rect();
                    crate::widgets::scroll_to_top_overlay(
                        ui,
                        "mm_fr_grid",
                        "mm_fr_top",
                        fr_rect,
                        accent,
                        actions,
                    );
                }
            }
        })
        .grow(1.0)
        .p(10.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();
    })
    .grow(1.0)
    .gap(9.0);
}

/// Minimum VR-pointer-friendly button height that still grows with the text-size setting.
pub(super) fn tap_h() -> f32 {
    crate::theme::text_box(32.0).max(32.0)
}

/// Like `widgets::empty_state`, but keeps the recovery button content-sized and centered
/// instead of stretched across the whole card.
fn empty_state(
    ui: &mut UiContext,
    icon: &str,
    title: &str,
    subtitle: &str,
    action_btn: Option<(&str, &str)>,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> bool {
    let mut clicked = false;
    ui.col(|ui| {
        icons::icon(ui, icon, 30.0).fg(TEXT_DIM);
        ui.txt(title)
            .sz(crate::theme::fs(13.0))
            .semibold()
            .fg(TEXT_PRIMARY);
        ui.txt(subtitle)
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_MUTED)
            .align(TextAlign::Center)
            .wrap();
        if let Some((btn_id, btn_lbl)) = action_btn {
            ui.row(|ui| {
                if ui
                    .tap_btn_with(btn_id, |ui| {
                        ui.txt(btn_lbl)
                            .sz(crate::theme::fs(11.5))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .min_h(tap_h())
                    .px(18.0)
                    .bg(crate::theme::tint_bg(accent, 45))
                    .hover_bg(crate::theme::tint_bg(accent, 78))
                    .bd(1.0, tint_alpha(accent, 175))
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    clicked = true;
                }
            })
            .center();
        }
    })
    .center()
    .grow(1.0)
    .gap(8.0)
    .p(16.0);
    clicked
}

/// Chains the shared floating hover hint onto a button.
pub(super) trait ButtonTip: Sized {
    fn tip(self, state: &mut AppState, text: &str) -> Self;
}

impl ButtonTip for lumenic::ButtonResponse<'_> {
    fn tip(self, state: &mut AppState, text: &str) -> Self {
        if self.hovered() {
            state.main_menu.hovered_tooltip.clear();
            state.main_menu.hovered_tooltip.push_str(text);
        }
        self
    }
}

fn privacy_badge_color(privacy: &str, accent: Color) -> Color {
    crate::widgets::privacy_badge_color(privacy, accent)
}

fn render_recent_user_card(
    ui: &mut UiContext,
    state: &mut AppState,
    u: &RecentUserEntryItem,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let priv_col = privacy_badge_color(&u.instance_privacy, accent);
    let unknown_world = crate::i18n::t("friends.unknown_world");
    let loc_label = if !u.world_name.is_empty() {
        u.world_name.as_str()
    } else if !u.instance_name.is_empty() {
        u.instance_name.as_str()
    } else {
        unknown_world.as_ref()
    };

    if ui
        .tap_btn_with(&format!("mm_recent_u_{}", u.id), |ui| {
            ui.row(|ui| {
                // Avatar PFP
                crate::widgets::hex_avatar(
                    ui,
                    state.main_textures.get(&u.image_key),
                    &u.name,
                    '?',
                    46.0,
                    accent,
                    1.5,
                );

                // Details column: Name + Rank + Timestamp, World + Privacy badge
                ui.col(|ui| {
                    ui.row(|ui| {
                        ui.txt(&u.name)
                            .sz(crate::theme::fs(13.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis()
                            .grow(1.0);

                        if crate::theme::is_special_rank(&u.rank) {
                            ui.row(|ui| {
                                ui.txt(&u.rank)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY);
                            })
                            .px(6.5)
                            .py(2.0)
                            .bg(crate::theme::tint_bg(accent, 36))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(4.5, 1.0);
                        }

                        if !u.last_seen_text.is_empty() {
                            ui.txt(&u.last_seen_text)
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_DIM);
                        }
                    })
                    .align_center()
                    .gap(6.0);

                    ui.row(|ui| {
                        icons::icon(ui, icons::WORLD, 11.5).fg(TEXT_DIM);
                        ui.txt(loc_label)
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_MUTED)
                            .ellipsis()
                            .grow(1.0);

                        if !u.instance_privacy.is_empty() {
                            ui.row(|ui| {
                                ui.txt(&u.instance_privacy)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(priv_col);
                            })
                            .px(6.5)
                            .py(2.0)
                            .bg(crate::theme::tint_bg(priv_col, 26))
                            .bd(1.0, tint_alpha(priv_col, 120))
                            .bevel_rounded(4.0, 1.0);
                        }
                    })
                    .align_center()
                    .gap(5.0);
                })
                .gap(5.0)
                .grow(1.0);
            })
            .align_center()
            .gap(10.0)
            .grow(1.0);
        })
        .grow(1.0)
        .min_h(tap_h())
        .p(9.0)
        .bg(card_inner_bg())
        .hover_bg(tile_idle_hover())
        .bd(1.0, border_subtle())
        .bevel_rounded(8.5, 1.5)
        .clicked()
    {
        push_click(actions);
        crate::main_menu::push_nav_history(state);
        state.main_menu.user_detail_tab = 0;
        actions.push(UiAction::SocialLoadUserDetail {
            user_id: u.id.clone(),
        });
    }
}

pub(super) const ICON_JOIN: &str = "login";
pub(super) const ICON_INVITE: &str = "send";
pub(super) const ICON_REQUEST: &str = "move_to_inbox";
const ICON_LOCK: &str = "lock";

#[derive(Clone, Copy, PartialEq)]
pub(super) enum FriendBtnStyle {
    Primary,
    Accent(Color),
    Secondary,
    Disabled,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn friend_action_btn(
    ui: &mut UiContext,
    state: &mut AppState,
    id: &str,
    icon: &str,
    label: &str,
    tip: &str,
    style: FriendBtnStyle,
    grow: f32,
) -> bool {
    let (fg, bg, hover, bd) = match style {
        FriendBtnStyle::Primary => (
            TEXT_PRIMARY,
            crate::theme::tint_bg(EMERALD, 45),
            crate::theme::tint_bg(EMERALD, 75),
            tint_alpha(EMERALD, 180),),
        FriendBtnStyle::Accent(c) => (
            TEXT_PRIMARY,
            crate::theme::tint_bg(c, 48),
            crate::theme::tint_bg(c, 80),
            border_subtle(),),
        FriendBtnStyle::Secondary => (TEXT_PRIMARY, tile_idle_bg(), tile_idle_hover(), border_subtle()),
        FriendBtnStyle::Disabled => (TEXT_DIM, TILE_DISABLED_BG, TILE_DISABLED_BG, border_subtle()),
    };
    let btn = ui
        .tap_btn_with(id, |ui| {
            ui.row(|ui| {
                icons::icon(ui, icon, 13.0).fg(fg);
                ui.txt(label)
                    .sz(crate::theme::fs(11.0))
                    .bold()
                    .fg(fg)
                    .ellipsis();
            })
            .center()
            .gap(5.0)
            .grow(1.0);
        })
        .min_h(tap_h())
        .grow(grow)
        .px(8.0)
        .bg(bg)
        .hover_bg(hover)
        .bd(1.0, bd)
        .bevel_rounded(5.0, 1.3);
    if btn.hovered() {
        state.main_menu.hovered_tooltip = tip.to_owned();
    }
    btn.clicked() && style != FriendBtnStyle::Disabled
}

fn render_friend_card(
    ui: &mut UiContext,
    state: &mut AppState,
    fr: &FriendEntryItem,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let status_col = if fr.is_online { EMERALD } else { TEXT_DIM };
    let user = fr.name.as_str();
    ui.col(|ui| {
        let profile = ui
            .tap_btn_with(&format!("mm_frc_{}", fr.id), |ui| {
                ui.row(|ui| {
                    crate::widgets::hex_avatar(
                        ui,
                        state.main_textures.get(&fr.image_key),
                        &fr.name,
                        '?',
                        44.0,
                        status_col,
                        1.5,
                    );
                    ui.col(|ui| {
                        ui.txt(&fr.name)
                            .sz(crate::theme::fs(13.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis();
                        ui.row(|ui| {
                            ui.col(|_| {})
                                .w(8.0)
                                .h(8.0)
                                .r(4.0)
                                .bg(status_col);
                            let status = crate::i18n::t(if fr.is_online {
                                "common.online"
                            } else {
                                "common.offline"
                            });
                            ui.txt(status.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(status_col);
                        })
                        .align_center()
                        .gap(5.0);
                    })
                    .gap(3.0)
                    .grow(1.0);
                    icons::icon(ui, icons::CHEVRON_RIGHT, 14.0).fg(TEXT_MUTED);
                })
                .align_center()
                .gap(10.0)
                .grow(1.0);
            })
            .min_h(tap_h())
            .p(6.0)
            .bg(Color::TRANSPARENT)
            .hover_bg(tile_idle_hover())
            .borderless()
            .bevel_rounded(6.0, 1.3);
        if profile.hovered() {
            state.main_menu.hovered_tooltip =
                crate::i18n::tf("friends.open_profile_tip", &[("user", user)]);
        }
        if profile.clicked() {
            push_click(actions);
            crate::main_menu::push_nav_history(state);
            state.main_menu.user_detail_tab = 0;
            actions.push(UiAction::SocialLoadUserDetail {
                user_id: fr.id.clone(),
            });
        }

        if !fr.is_online {
            return;
        }

        let has_instance = !fr.instance_id.is_empty();
        let loc = if !fr.instance_name.is_empty() {
            fr.instance_name.clone()
        } else if fr.is_connected {
            crate::i18n::t("friends.private_instance").into_owned()
        } else {
            crate::i18n::t("friends.location_hidden").into_owned()
        };
        let pcol = privacy_badge_color(&fr.instance_privacy, accent);
        let loc_btn = ui
            .tap_btn_with(&format!("mm_fr_inst_{}", fr.id), |ui| {
                ui.row(|ui| {
                    icons::icon(
                        ui,
                        if has_instance { icons::WORLD } else { ICON_LOCK },
                        14.0,
                    )
                    .fg(if has_instance { accent } else { TEXT_DIM });
                    ui.txt(&loc)
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(if has_instance { TEXT_PRIMARY } else { TEXT_MUTED })
                        .ellipsis()
                        .grow(1.0);
                    if !fr.instance_privacy.is_empty() {
                        ui.txt(&fr.instance_privacy)
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(pcol)
                            .px(6.0)
                            .py(2.0)
                            .bg(crate::theme::tint_bg(pcol, 24))
                            .bd(1.0, tint_alpha(pcol, 115))
                            .bevel_rounded(4.0, 1.0);
                    }
                    if has_instance {
                        icons::icon(ui, icons::CHEVRON_RIGHT, 14.0).fg(TEXT_MUTED);
                    }
                })
                .align_center()
                .gap(6.0)
                .grow(1.0);
            })
            .min_h(tap_h())
            .w_frac(1.0)
            .px(8.0)
            .bg(tile_idle_bg())
            .hover_bg(if has_instance {
                tile_idle_hover()
            } else {
                tile_idle_bg()
            })
            .bd(1.0, border_subtle())
            .bevel_rounded(6.0, 1.3);
        if loc_btn.hovered() && has_instance {
            state.main_menu.hovered_tooltip = crate::i18n::t("friends.open_instance_tip").into_owned();
        }
        if loc_btn.clicked() && has_instance {
            push_click(actions);
            crate::main_menu::push_nav_history(state);
            actions.push(UiAction::ContentLoadInstanceDetail {
                instance_id: fr.instance_id.clone(),
            });
        }

        ui.row(|ui| {
            let join_lbl = crate::i18n::t("common.join");
            let (join_style, join_tip) = if has_instance {
                (
                    FriendBtnStyle::Primary,
                    crate::i18n::tf("friends.join_tip", &[("user", user)]),
                )
            } else {
                (
                    FriendBtnStyle::Disabled,
                    crate::i18n::tf("friends.join_unavailable", &[("user", user)]),
                )
            };
            if friend_action_btn(
                ui,
                state,
                &format!("mm_fr_join_{}", fr.id),
                ICON_JOIN,
                join_lbl.as_ref(),
                &join_tip,
                join_style,
                1.0,
            ) {
                push_click(actions);
                actions.push(UiAction::ContentJoinInstance {
                    instance_id: fr.instance_id.clone(),
                });
            }

            let inv_lbl = crate::i18n::t("social.invite");
            let inv_tip = crate::i18n::tf("friends.invite_tip", &[("user", user)]);
            if friend_action_btn(
                ui,
                state,
                &format!("mm_fr_inv_{}", fr.id),
                ICON_INVITE,
                inv_lbl.as_ref(),
                &inv_tip,
                FriendBtnStyle::Secondary,
                1.0,
            ) {
                push_click(actions);
                actions.push(UiAction::SocialInvitePlayer {
                    user_id: fr.id.clone(),
                });
            }

            let req_lbl = crate::i18n::t("social.request_invite");
            let req_tip = crate::i18n::tf("friends.request_invite_tip", &[("user", user)]);
            if friend_action_btn(
                ui,
                state,
                &format!("mm_fr_req_{}", fr.id),
                ICON_REQUEST,
                req_lbl.as_ref(),
                &req_tip,
                FriendBtnStyle::Secondary,
                1.6,
            ) {
                push_click(actions);
                actions.push(UiAction::SocialRequestInvite {
                    user_id: fr.id.clone(),
                });
            }
        })
        .gap(5.0);
    })
    .grow(1.0)
    .p(7.0)
    .gap(5.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.0, 1.3);
}

const MESSAGE_CATEGORIES: [(&str, &str, &str); 6] = [
    ("all", icons::APPS, "common.all"),
    ("Invite", icons::MAIL, "social.invites"),
    ("InviteRequests", icons::BELL, "friends.invite_requests"),
    ("FriendRequests", icons::PLAYERS, "friends.friend_requests"),
    ("Votes", icons::CHECK, "social.votes"),
    ("SystemNotif", icons::INFO, "cb.system"),
];

/// Renders the Phase 3C Messages / Invites / Friend Requests page.
pub fn render_messages_page(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    if let Some(inst) = state.host.content.instance_detail.take() {
        render_instance_detail_view(ui, state, &inst, accent, actions);
        state.host.content.instance_detail = Some(inst);
        return;
    }
    if let Some(gd) = state.host.social.group_detail.take() {
        render_group_detail_view(ui, state, &gd, accent, actions);
        state.host.social.group_detail = Some(gd);
        return;
    }
    if let Some(detail) = state.host.social.user_detail.take() {
        render_user_detail_view(ui, state, &detail, accent, actions);
        state.host.social.user_detail = Some(detail);
        return;
    }

    ui.col(|ui| {
        // Header + category filter pills
        ui.row(|ui| {
            icons::icon(ui, icons::MAIL, 17.0).fg(accent);
            ui.txt(&crate::i18n::tf(
                "friends.messages_title",
                &[("count", &state.host.notifications.len().to_string())],
            ))
                .sz(crate::theme::fs(15.0))
                .bold()
                .fg(TEXT_PRIMARY)
                .grow(1.0);

            for (key, ic, lbl_key) in MESSAGE_CATEGORIES {
                let lbl = crate::i18n::t(lbl_key);
                let active = state.main_menu.messages_filter == key;
                if ui
                    .tap_btn_with(&format!("mm_msg_f_{key}"), |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, ic, 13.0)
                                .fg(if active { accent } else { TEXT_DIM });
                            ui.txt(lbl.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .center()
                        .gap(5.0);
                    })
                    .min_h(tap_h())
                    .px(11.0)
                    .bg(if active {
                        crate::theme::tint_bg(accent, 50)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    state.main_menu.messages_filter = String::from(key);
                }
            }
        })
        .align_center()
        .px(12.0)
        .py(8.0)
        .gap(7.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.0, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        // Messages list
        let mut reset_messages_filter = false;
        ui.col(|ui| {
            let mf = state.main_menu.messages_filter.as_str();
            let filtered: Vec<_> = state
                .host
                .notifications
                .iter()
                .filter(|n| mf == "all" || n.category.eq_ignore_ascii_case(mf))
                .cloned()
                .collect();

            if filtered.is_empty() {
                let filtered_view = mf != "all";
                let title = crate::i18n::t(if filtered_view {
                    "friends.messages_none_category"
                } else {
                    "social.no_messages"
                });
                let sub = crate::i18n::t(if filtered_view {
                    "friends.messages_none_category_sub"
                } else {
                    "friends.messages_none_sub"
                });
                let show_all = crate::i18n::t("friends.show_all_messages");
                if empty_state(
                    ui,
                    icons::MAIL,
                    title.as_ref(),
                    sub.as_ref(),
                    if filtered_view {
                        Some(("mm_msg_empty_all", show_all.as_ref()))
                    } else {
                        None
                    },
                    accent,
                    actions,
                ) {
                    reset_messages_filter = true;
                }
            } else {
                ui.scroll("mm_msg_scroll", |ui| {
                    for notif in &filtered {
                        ui.row(|ui| {
                            ui.col(|ui| {
                                ui.row(|ui| {
                                    ui.txt(&notif.title)
                                        .sz(crate::theme::fs(12.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY);
                                    if !notif.category.is_empty() {
                                        let cat_lbl = MESSAGE_CATEGORIES
                                            .iter()
                                            .find(|(k, _, _)| k.eq_ignore_ascii_case(&notif.category))
                                            .map(|(_, _, l)| crate::i18n::t(l).into_owned())
                                            .unwrap_or_else(|| notif.category.clone());
                                        ui.txt(&cat_lbl)
                                            .sz(crate::theme::fs(11.0))
                                            .fg(accent)
                                            .bg(crate::theme::tint_bg(accent, 28))
                                            .px(6.0)
                                            .py(1.5)
                                            .bevel_rounded(4.0, 1.3);
                                    }
                                })
                                .align_center()
                                .gap(7.0);

                                if !notif.body.is_empty() {
                                    ui.txt(&notif.body).sz(crate::theme::fs(11.5)).fg(TEXT_MUTED).wrap();
                                }
                            })
                            .gap(3.0)
                            .grow(1.0);

                            ui.row(|ui| {
                                for btn in &notif.buttons {
                                    if ui
                                        .tap_btn_with(&format!("mm_msg_b_{}", btn.id), |ui| {
                                            ui.txt(&btn.text)
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(TEXT_PRIMARY);
                                        })
                                        .min_h(tap_h())
                                        .px(12.0)
                                        .bg(if btn.is_accept {
                                            crate::theme::tint_bg(EMERALD, 52)
                                        } else if btn.is_decline {
                                            crate::theme::tint_bg(RED, 52)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(5.5, 1.3)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        actions.push(UiAction::NotificationButtonClick {
                                            button_id: btn.id.clone(),
                                        });
                                    }
                                }

                                let dismiss = ui
                                    .tap_btn_with(&format!("mm_msg_x_{}", notif.id), |ui| {
                                        ui.col(|ui| {
                                            icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                        })
                                        .center()
                                        .grow(1.0);
                                    })
                                    .min_w(tap_h())
                                    .min_h(tap_h())
                                    .bg(Color::TRANSPARENT)
                                    .hover_bg(crate::theme::tint_bg(RED, 60))
                                    .bevel_rounded(5.0, 1.3);
                                if dismiss.hovered() {
                                    state.main_menu.hovered_tooltip =
                                        crate::i18n::t("friends.dismiss").into_owned();
                                }
                                if dismiss.clicked() {
                                    push_click(actions);
                                    actions.push(UiAction::NotificationDismiss {
                                        message_id: notif.id.clone(),
                                    });
                                }
                            })
                            .align_center()
                            .gap(6.0);
                        })
                        .align_center()
                        .p(11.0)
                        .gap(10.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.0, 1.3);
                    }
                })
                .grow(1.0)
                .gap(7.0);
            }
        })
        .grow(1.0)
        .p(10.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();
        if reset_messages_filter {
            state.main_menu.messages_filter = String::from("all");
        }
    })
    .grow(1.0)
    .gap(9.0);
}
