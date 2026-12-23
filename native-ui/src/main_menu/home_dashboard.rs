use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, ImageFit, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, UiAction};
use crate::theme::{
    push_click, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg, EMERALD, RED,
    SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TILE_DISABLED_BG, tile_idle_bg,
    tile_idle_hover,
};

fn leaflet_header(
    ui: &mut UiContext,
    icon: &str,
    title: &str,
    detail: Option<&str>,
    accent: Color,
) {
    ui.row(|ui| {
        icons::icon(ui, icon, 13.0).fg(accent);
        ui.txt(title)
            .sz(crate::theme::fs(11.0))
            .bold()
            .fg(TEXT_PRIMARY)
            .ellipsis()
            .grow(1.0);
        if let Some(detail) = detail {
            ui.txt(detail)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(TEXT_MUTED);
        }
    })
    .align_center()
    .gap(6.0);
}

fn leaflet_header_with(
    ui: &mut UiContext,
    icon: &str,
    title: &str,
    accent: Color,
    trailing: impl FnOnce(&mut UiContext),
) {
    ui.row(|ui| {
        icons::icon(ui, icon, 13.0).fg(accent);
        ui.txt(title)
            .sz(crate::theme::fs(11.0))
            .bold()
            .fg(TEXT_PRIMARY)
            .ellipsis()
            .grow(1.0);
        trailing(ui);
    })
    .w_frac(1.0)
    .align_center()
    .gap(6.0);
}

fn header_icon_button(
    ui: &mut UiContext,
    state: &mut AppState,
    id: &str,
    icon: &str,
    tip: &str,
    active: bool,
    accent: Color,
    spotlight: Option<&'static str>,
) -> bool {
    let btn = ui
        .tap_btn_with(id, |ui| {
            icons::icon(ui, icon, 16.0).fg(if active { accent } else { TEXT_MUTED });
        })
        .min_w(crate::theme::hit())
        .min_h(crate::theme::hit())
        .center()
        .bg(if active {
            crate::theme::tint_bg(accent, 50)
        } else {
            tile_idle_bg()
        })
        .hover_bg(tile_idle_hover())
        .bd(1.0, if active { tint_alpha(accent, 195) } else { border_subtle() })
        .bevel_rounded(4.5, 1.0);
    if let (Some(key), Some(r)) = (spotlight, btn.prev_rect()) {
        state.main_menu.spotlight_rects.insert(key, r);
    }
    if btn.hovered() {
        state.main_menu.hovered_tooltip = tip.to_owned();
    }
    btn.clicked()
}

/// One segment: icon, label, optional count pill and whether that pill is highlighted.
type Segment<'a> = (&'a str, &'a str, Option<usize>, bool);

/// Segmented card header. `grow` fills a row's main axis, otherwise the bar spans the column width.
/// `with_icons` is ignored at the largest text size. Returns the segment tapped this frame.
fn segment_bar(
    ui: &mut UiContext,
    id: &str,
    segments: &[Segment<'_>],
    active: usize,
    accent: Color,
    grow: bool,
    with_icons: bool,
) -> Option<usize> {
    let mut picked = None;
    let show_icons = with_icons && crate::theme::font_scale() <= 1.6;
    let bar = ui.row(|ui| {
        for (i, &(icon, label, count, hot)) in segments.iter().enumerate() {
            let on = i == active;
            let col = if on { TEXT_PRIMARY } else { TEXT_MUTED };
            if ui
                .tap_btn_with(&format!("{id}_{i}"), |ui| {
                    ui.col(|ui| {
                        ui.row(|ui| {
                            if show_icons {
                                icons::icon(ui, icon, 14.0).fg(if on { accent } else { TEXT_MUTED });
                            }
                            ui.txt(label)
                                .sz(crate::theme::fs(11.0))
                                .bold()
                                .fg(col)
                                .ellipsis()
                                .grow(1.0)
                                .min_w(0.0);
                            if let Some(n) = count {
                                ui.txt(&n.to_string())
                                    .sz(crate::theme::fs(11.0))
                                    .bold()
                                    .fg(TEXT_PRIMARY)
                                    .px(6.0)
                                    .bg(if hot {
                                        crate::theme::tint_bg(accent, 110)
                                    } else {
                                        tile_idle_bg()
                                    })
                                    .bd(1.0, if hot { tint_alpha(accent, 200) } else { border_subtle() })
                                    .bevel_rounded(4.0, 1.0);
                            }
                        })
                        .w_frac(1.0)
                        .align_center()
                        .gap(6.0);
                    })
                    .center()
                    .grow(1.0)
                    .min_w(0.0);
                })
                .grow(1.0)
                .min_w(0.0)
                .min_h(crate::theme::hit())
                .px(8.0)
                .bg(if on {
                    crate::theme::tint_bg(accent, 48)
                } else {
                    Color::TRANSPARENT
                })
                .hover_bg(if on {
                    crate::theme::tint_bg(accent, 64)
                } else {
                    tile_idle_hover()
                })
                .bd(1.0, if on { tint_alpha(accent, 180) } else { Color::TRANSPARENT })
                .bevel_rounded(5.5, 1.2)
                .clicked()
                && !on
            {
                picked = Some(i);
            }
        }
    });
    let bar = bar
        .gap(3.0)
        .p(3.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(7.0, 1.3);
    if grow {
        let _ = bar.grow(1.0);
    } else {
        let _ = bar.w_frac(1.0);
    }
    picked
}

/// Height of one Home list row: two text lines plus padding, never below the VR hit floor.
fn list_row_h() -> f32 {
    (crate::theme::fs(11.0) * 2.75 + 6.0).max(crate::theme::hit())
}

const LIST_GAP: f32 = 4.0;

const RED_SOFT: Color = Color::rgb(252, 165, 165);

#[allow(clippy::too_many_arguments)]
fn action_button(
    ui: &mut UiContext,
    state: &mut AppState,
    id: &str,
    icon: &str,
    label: &str,
    enabled: bool,
    active: bool,
    color: Color,
    danger: bool,
    hold_secs: Option<f32>,
    hint: Option<&str>,
) -> crate::widgets::ButtonGestureResult {
    let feedback = state.main_gestures.feedback_label(id).map(str::to_owned);
    let (bg, hover, border, icon_col) = if !enabled {
        (
            TILE_DISABLED_BG,
            TILE_DISABLED_BG,
            border_subtle(),
            TEXT_DIM,
        )
    } else if active {
        (
            crate::theme::tint_bg(color, 48),
            crate::theme::tint_bg(color, 72),
            tint_alpha(color, 180),
            color,
        )
    } else if danger {
        (
            crate::theme::tint_bg(RED, 22),
            crate::theme::tint_bg(RED, 48),
            tint_alpha(RED, 105),
            RED,
        )
    } else {
        (
            tile_idle_bg(),
            tile_idle_hover(),
            border_subtle(),
            Color::rgb(203, 213, 225),
        )
    };

    let title = feedback.as_deref().unwrap_or(label);
    let title_col = if enabled { TEXT_PRIMARY } else { TEXT_DIM };
    let hint_col = if danger && enabled { RED_SOFT } else { TEXT_MUTED };
    let hint = hint.filter(|_| feedback.is_none());
    let content = |ui: &mut UiContext| {
        icons::icon(ui, icon, 15.0).fg(icon_col);
        ui.col(|ui| {
            ui.txt(title)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(title_col)
                .wrap()
                .w_frac(1.0);
            if let Some(hint) = hint {
                ui.txt(hint)
                    .sz(crate::theme::fs(11.0))
                    .fg(hint_col)
                    .wrap()
                    .w_frac(1.0);
            }
        })
        .gap(1.0)
        .grow(1.0);
    };
    let btn = ui
        .tap_btn_with(id, |ui| {
            ui.col(|ui| {
                ui.row(content).w_frac(1.0).align_center().gap(6.0);
            })
            .center()
            .grow(1.0);
        })
        .grow(1.0)
        .min_h(crate::theme::text_box(40.0))
        .px(7.0)
        .py(5.0)
        .bg(bg)
        .hover_bg(hover)
        .bd(1.0, border)
        .bevel_rounded(6.0, 1.2)
        .opacity(if enabled { 1.0 } else { 0.52 });
    let rect = btn.prev_rect();
    let g = crate::widgets::eval_button_gestures(
        &mut state.main_gestures,
        id,
        enabled,
        btn.hovered(),
        btn.clicked(),
        btn.double_clicked(),
        false,
        hold_secs,
    );
    crate::widgets::render_long_press_fill(ui, rect, g.hold_progress, color);
    g
}

fn open_local_profile(
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    tab: usize,
) {
    if state.host.user_id.is_empty() {
        return;
    }
    super::push_nav_history(state);
    state.main_menu.user_detail_tab = tab;
    state.main_menu.active_tab = String::from("friends");
    super::close_all_detail_overlays(actions);
    actions.push(UiAction::SocialLoadUserDetail {
        user_id: state.host.user_id.clone(),
    });
}

fn profile_leaflet(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let pfp = crate::theme::text_box(40.0).clamp(48.0, 60.0);
    ui.col(|ui| {
        if ui
            .tap_btn_with("mm_btn_local_profile_hero", |ui| {
                ui.row(|ui| {
                    if let Some(tex) = state.main_textures.get(
                        if state.host.local_pfp_key.is_empty() {
                            "local_pfp"
                        } else {
                            &state.host.local_pfp_key
                        },
                    ) {
                        ui.img(tex)
                            .w(pfp)
                            .h(pfp)
                            .fit(ImageFit::Cover)
                            .hexagon_pointy()
                            .r(3.5)
                            .bd(2.0, border_subtle());
                    } else {
                        let initial = state
                            .host
                            .username
                            .chars()
                            .next()
                            .unwrap_or('P')
                            .to_ascii_uppercase()
                            .to_string();
                        ui.col(|ui| {
                            ui.txt(&initial)
                                .sz(crate::theme::fs(18.0))
                                .bold()
                                .align(TextAlign::Center)
                                .fg(accent);
                        })
                        .center()
                        .w(pfp)
                        .h(pfp)
                        .bg(crate::theme::tint_bg(accent, 34))
                        .bd(2.0, border_subtle())
                        .hexagon_pointy()
                        .r(3.5);
                    }
                    ui.col(|ui| {
                        let player = crate::i18n::t("mm.player_fallback");
                        let user = if state.host.username.is_empty() {
                            player.as_ref()
                        } else {
                            &state.host.username
                        };
                        ui.txt(user)
                            .sz(crate::theme::fs(14.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis()
                            .w_frac(1.0);
                        let no_badge = crate::i18n::t("mm.no_featured_badge");
                        let no_group = crate::i18n::t("mm.no_featured_group");
                        if crate::theme::is_special_rank(&state.host.user_rank) {
                            ui.row(|ui| {
                                ui.txt(&state.host.user_rank)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY)
                                    .ellipsis()
                                    .min_w(0.0)
                                    .px(5.0)
                                    .bg(crate::theme::tint_bg(accent, 40))
                                    .bd(1.0, tint_alpha(accent, 120))
                                    .bevel_rounded(4.0, 1.0);
                            })
                            .w_frac(1.0);
                        }
                        ui.row(|ui| {
                            if !state.host.featured_badge_image_key.is_empty() {
                                if let Some(btex) =
                                    state.main_textures.get(&state.host.featured_badge_image_key)
                                {
                                    ui.img(btex)
                                        .w(14.0)
                                        .h(14.0)
                                        .fit(ImageFit::Contain)
                                        .r(2.0);
                                } else {
                                    icons::icon(ui, icons::STAR, 11.0).fg(accent);
                                }
                            } else {
                                icons::icon(ui, icons::STAR, 11.0).fg(if state.host.featured_badge.is_empty() {
                                    TEXT_DIM
                                } else {
                                    accent
                                });
                            }
                            ui.txt(if state.host.featured_badge.is_empty() {
                                no_badge.as_ref()
                            } else {
                                &state.host.featured_badge
                            })
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_MUTED)
                            .ellipsis()
                            .grow(1.0)
                            .min_w(0.0);
                        })
                        .align_center()
                        .gap(5.0);
                        ui.txt(if state.host.featured_group.is_empty() {
                            no_group.as_ref()
                        } else {
                            &state.host.featured_group
                        })
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_DIM)
                        .ellipsis();
                    })
                    .gap(2.0)
                    .grow(1.0);
                    icons::icon(ui, icons::CHEVRON_RIGHT, 16.0).fg(TEXT_MUTED);
                })
                .align_center()
                .gap(9.0)
                .grow(1.0);
            })
            .p(6.0)
            .bg(card_inner_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_rounded(7.0, 1.3)
            .clicked()
        {
            push_click(actions);
            open_local_profile(state, actions, 0);
        }

        ui.row(|ui| {
            for (tab, id, icon, key) in [
                (1usize, "mm_btn_badges", icons::BADGE, "common.badges"),
                (2usize, "mm_btn_groups", icons::GROUPS, "dock.groups"),
            ] {
                let label = crate::i18n::t(key);
                if ui
                    .tap_btn_with(id, |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icon, 14.0).fg(accent);
                            ui.txt(label.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY)
                                .ellipsis();
                        })
                        .align_center()
                        .gap(6.0);
                    })
                    .grow(1.0)
                    .min_w(0.0)
                    .min_h(crate::theme::hit())
                    .px(8.0)
                    .center()
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.5, 1.2)
                    .clicked()
                {
                    push_click(actions);
                    open_local_profile(state, actions, tab);
                }
            }
        })
        .gap(5.0);
    })
    .p(9.0)
    .gap(7.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
}

fn hold_danger_button(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    id: &str,
    icon: &str,
    label_key: &str,
    action: UiAction,
) {
    let label = crate::i18n::t(label_key);
    let hint = crate::i18n::t("mm.hold_confirm");
    let g = action_button(
        ui,
        state,
        id,
        icon,
        label.as_ref(),
        true,
        false,
        RED,
        true,
        Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
        Some(hint.as_ref()),
    );
    if g.long_pressed {
        push_click(actions);
        let cleared = crate::i18n::t("mm.cleared");
        state.main_gestures.set_feedback(id, cleared.as_ref(), 1.5);
        actions.push(action);
    }
}

fn session_leaflet(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.col(|ui| {
        let session = crate::i18n::t("mm.session_actions");
        leaflet_header(ui, icons::INSTANCE, session.as_ref(), None, accent);
        session_body(ui, state, accent, actions);
    })
    .p(9.0)
    .gap(6.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
}

fn session_body(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    {
        ui.row(|ui| {
            let in_instance = !state.host.instance_name.is_empty();
            let label = if state.main_gestures.is_charging("mm_leaf_instance") {
                crate::i18n::t("mm.reloading_instance")
            } else {
                crate::i18n::t("mm.current_instance")
            };
            let hint = crate::i18n::t(if in_instance {
                "mm.hold_reload"
            } else {
                "mm.no_instance"
            });
            let g = action_button(
                ui,
                state,
                "mm_leaf_instance",
                icons::INSTANCE,
                label.as_ref(),
                in_instance,
                false,
                AMBER,
                false,
                Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                Some(hint.as_ref()),
            );
            if g.long_pressed {
                push_click(actions);
                actions.push(UiAction::ContentJoinInstance {
                    instance_id: String::from("__current__"),
                });
            } else if g.clicked {
                push_click(actions);
                super::push_nav_history(state);
                state.main_menu.active_tab = String::from("worlds");
                super::close_all_detail_overlays(actions);
                actions.push(UiAction::ContentLoadInstanceDetail {
                    instance_id: String::from("__current__"),
                });
            }
        })
        .w_frac(1.0);

        let open = state.main_menu.danger_menu_open;
        let zone = crate::i18n::t("mmhome.danger_zone");
        let mode_hint = state
            .host
            .prop_delete_mode
            .then(|| crate::i18n::t("mm.exit_delete_mode"));
        let mut toggled = false;
        let mut anchor = None;
        let bottom = ui.grid(2, |ui| {
            let recal = crate::i18n::t("mm.recalibrate");
            let g = action_button(
                ui,
                state,
                "mm_leaf_recalibrate",
                icons::FBT,
                recal.as_ref(),
                true,
                false,
                accent,
                false,
                None,
                None,
            );
            if g.clicked {
                push_click(actions);
                actions.push(UiAction::RecalibrateAvatar);
            }
            anchor = ui
                .row(|ui| {
                    toggled = action_button(
                        ui,
                        state,
                        "mm_leaf_danger",
                        icons::TRASH,
                        zone.as_ref(),
                        true,
                        open || state.host.prop_delete_mode,
                        RED,
                        true,
                        None,
                        mode_hint.as_deref(),
                    )
                    .clicked;
                })
                .w_frac(1.0)
                .prev_rect();
        });
        let _ = bottom.w_frac(1.0).gap(6.0);
        if let Some(r) = anchor {
            state.main_menu.spotlight_rects.insert("mm_leaf_danger", r);
        }
        if toggled {
            push_click(actions);
            state.main_menu.danger_menu_open = !open;
        }
    }
}

/// Popover with the destructive session actions, anchored to the Danger Zone button (above it when
/// there is no room below).
pub(super) fn render_danger_menu(ui: &mut UiContext, state: &mut AppState, actions: &mut Vec<UiAction>) {
    let Some(btn) = state.main_menu.spotlight_rects.get("mm_leaf_danger").copied() else {
        return;
    };
    let [vw, vh] = ui.viewport_size();
    let menu_w = crate::theme::text_box(340.0).min(vw - 16.0);
    let est_h = crate::theme::hit() * 2.0 + crate::theme::text_box(48.0) * 2.0 + 40.0;
    let mx = btn.x.min(vw - menu_w - 8.0).max(8.0);
    let my = if btn.y + btn.h + 4.0 + est_h <= vh {
        btn.y + btn.h + 4.0
    } else {
        (btn.y - est_h - 4.0).max(8.0)
    };
    let mut open = true;
    // The transparent full-viewport catcher also covers the trigger, so clicking it again closes the menu.
    ui.overlay(|ui| {
        ui.zstack(|ui| {
            if ui
                .btn_with("mm_danger_menu_dismiss", |_| {})
                .w_frac(1.0)
                .h_frac(1.0)
                .bg(Color::TRANSPARENT)
                .hover_bg(Color::TRANSPARENT)
                .borderless()
                .r(0.0)
                .clicked()
            {
                push_click(actions);
                open = false;
            }
            ui.col(|ui| {
                ui.row(|ui| {
                    hold_danger_button(ui, state, actions, "mm_leaf_rm_avatars", icons::AVATAR, "mm.remove_all_avatars", UiAction::RemoveAllAvatars);
                    hold_danger_button(ui, state, actions, "mm_leaf_rm_props", icons::TRASH, "mm.remove_all_props", UiAction::RemoveAllProps);
                })
                .w_frac(1.0)
                .gap(6.0);
                ui.row(|ui| {
                    hold_danger_button(ui, state, actions, "mm_leaf_delete_my_props", icons::CUBE, "mm.delete_my_props", UiAction::RemoveMyProps);
                    let mode = crate::i18n::t(if state.host.prop_delete_mode {
                        "mm.exit_delete_mode"
                    } else {
                        "mm.prop_delete_mode"
                    });
                    let mode_hint = crate::i18n::t(if state.host.prop_delete_mode {
                        "common.on"
                    } else {
                        "common.off"
                    });
                    let g = action_button(
                        ui,
                        state,
                        "mm_leaf_prop_mode",
                        icons::TRASH,
                        mode.as_ref(),
                        true,
                        state.host.prop_delete_mode,
                        RED,
                        true,
                        None,
                        Some(mode_hint.as_ref()),
                    );
                    if g.clicked {
                        push_click(actions);
                        actions.push(UiAction::TogglePropDeleteMode);
                    }
                })
                .w_frac(1.0)
                .gap(6.0);
            })
            .pos(mx, my)
            .w(menu_w)
            .p(8.0)
            .gap(6.0)
            .bg(card_bg())
            .bd(1.0, tint_alpha(RED, 110))
            .bevel_rounded(9.0, 1.6)
            .shadow(18.0, SHADOW_CARD);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .grow(1.0);
    if !open {
        state.main_menu.danger_menu_open = false;
    }
}

fn media_is_live(state: &AppState) -> bool {
    state.host.enable_media_metadata && state.host.media.supported && state.host.media.has_session
}

fn media_texts(state: &AppState) -> (std::borrow::Cow<'_, str>, Option<std::borrow::Cow<'_, str>>) {
    let media = &state.host.media;
    if !state.host.enable_media_metadata {
        (crate::i18n::t("mm.media_controls_only"), None)
    } else if !media.supported {
        (
            crate::i18n::t("mm.media_controls_only"),
            Some(crate::i18n::t("mm.media_unavailable")),
        )
    } else if !media.has_session {
        (
            crate::i18n::t("mm.nothing_playing"),
            Some(crate::i18n::t("mm.nothing_playing_hint")),
        )
    } else {
        let head = if !media.title.is_empty() {
            std::borrow::Cow::Borrowed(media.title.as_str())
        } else if !media.source.is_empty() {
            std::borrow::Cow::Borrowed(media.source.as_str())
        } else {
            crate::i18n::t("mm.media_playing")
        };
        let sub = if !media.artist.is_empty() {
            std::borrow::Cow::Borrowed(media.artist.as_str())
        } else if !media.album.is_empty() {
            std::borrow::Cow::Borrowed(media.album.as_str())
        } else {
            crate::i18n::t("mm.unknown_artist")
        };
        (head, Some(sub))
    }
}

fn fmt_clock(secs: u32) -> String {
    let (h, m, s) = (secs / 3600, (secs / 60) % 60, secs % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn media_transport_row(
    ui: &mut UiContext,
    media: &crate::state::MediaSnapshot,
    live: bool,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let playing = media.playback_state == "Playing";
    ui.row(|ui| {
        for (id, icon, action, primary) in [
            ("mm_leaf_media_prev", icons::PREV, UiAction::MediaPrev, false),
            (
                "mm_leaf_media_play",
                if !live {
                    icons::PLAY_PAUSE
                } else if playing {
                    icons::PAUSE
                } else {
                    icons::PLAY
                },
                UiAction::MediaPlayPause,
                live,
            ),
            ("mm_leaf_media_next", icons::NEXT, UiAction::MediaNext, false),
        ] {
            if ui
                .tap_btn_with(id, |ui| {
                    icons::icon(ui, icon, if live { 18.0 } else { 14.0 })
                        .fg(if primary { accent } else { TEXT_PRIMARY });
                })
                .grow(if primary { 1.6 } else { 1.0 })
                .min_h(crate::theme::hit())
                .center()
                .bg(if primary { crate::theme::tint_bg(accent, 48) } else { tile_idle_bg() })
                .hover_bg(if primary { crate::theme::tint_bg(accent, 72) } else { tile_idle_hover() })
                .bd(1.0, if primary { tint_alpha(accent, 180) } else { border_subtle() })
                .bevel_rounded(5.5, 1.2)
                .clicked()
            {
                push_click(actions);
                actions.push(action);
            }
        }
    })
    .gap(6.0);
}

fn media_progress(ui: &mut UiContext, media: &crate::state::MediaSnapshot, accent: Color) {
    if media.duration_secs == 0 {
        return;
    }
    let pos = media.position_secs.min(media.duration_secs);
    let frac = pos as f32 / media.duration_secs as f32;
    ui.col(|ui| {
        ui.row(|ui| {
            ui.col(|_| {}).grow(frac).h_frac(1.0).bg(accent);
            ui.col(|_| {}).grow((1.0 - frac).max(0.0001)).h_frac(1.0);
        })
        .w_frac(1.0)
        .h(6.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .r(3.0)
        .clip();
        ui.row(|ui| {
            ui.txt(&fmt_clock(pos)).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED).grow(1.0);
            ui.txt(&fmt_clock(media.duration_secs))
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED);
        })
        .w_frac(1.0);
    })
    .w_frac(1.0)
    .gap(3.0);
}

fn media_leaflet(
    ui: &mut UiContext,
    state: &AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
    fill: bool,
) {
    let media = &state.host.media;
    let live = media_is_live(state);
    let (headline, detail) = media_texts(state);

    let card = ui.col(|ui| {
        let title = crate::i18n::t("mm.media");
        leaflet_header(ui, icons::VOLUME, title.as_ref(), None, accent);
        if fill {
            ui.col(|_| {}).grow(1.0);
        }

        if live {
            let art = crate::theme::text_box(56.0).min(76.0);
            ui.row(|ui| {
                match state
                    .main_textures
                    .get(&media.art_key)
                    .filter(|_| !media.art_key.is_empty())
                {
                    Some(tex) => {
                        ui.img(tex)
                            .w(art)
                            .h(art)
                            .fit(ImageFit::Cover)
                            .bevel_rounded(7.0, 1.4)
                            .bd(1.0, border_subtle());
                    }
                    None => {
                        ui.col(|ui| {
                            icons::icon(ui, icons::MUSIC_NOTE, 26.0).fg(accent);
                        })
                        .center()
                        .w(art)
                        .h(art)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(7.0, 1.4);
                    }
                }
                ui.col(|ui| {
                    ui.txt(headline.as_ref())
                        .sz(crate::theme::fs(13.0))
                        .bold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis()
                        .w_frac(1.0);
                    if let Some(detail) = &detail {
                        ui.txt(detail.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_MUTED)
                            .ellipsis()
                            .w_frac(1.0);
                    }
                    ui.row(|ui| {
                        if !media.source.is_empty() {
                            ui.txt(&media.source)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(accent)
                                .ellipsis();
                        }
                        if !media.playback_state.is_empty() {
                            ui.txt(playback_state_label(&media.playback_state).as_ref())
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_DIM);
                        }
                    })
                    .align_center()
                    .gap(6.0);
                })
                .grow(1.0)
                .gap(2.0);
            })
            .w_frac(1.0)
            .align_center()
            .gap(9.0);

            media_progress(ui, media, accent);
        } else {
            ui.row(|ui| {
                ui.col(|ui| {
                    icons::icon(ui, icons::VOLUME, 18.0).fg(TEXT_DIM);
                })
                .center()
                .w(40.0)
                .h(40.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(7.0, 1.4);
                ui.col(|ui| {
                    ui.txt(headline.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis()
                        .w_frac(1.0);
                    if let Some(detail) = &detail {
                        ui.txt(detail.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_MUTED)
                            .wrap()
                            .w_frac(1.0);
                    }
                })
                .grow(1.0)
                .gap(2.0);
            })
            .align_center()
            .gap(8.0);
        }

        if fill {
            ui.col(|_| {}).grow(1.0);
        }
        media_transport_row(ui, media, live, accent, actions);
    });
    let card = if fill { card.grow(1.0) } else { card };
    card.p(9.0)
    .gap(7.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
}

fn playback_state_label(state: &str) -> std::borrow::Cow<'_, str> {
    match state {
        "Playing" => crate::i18n::t("mm.media_playing"),
        "Paused" => crate::i18n::t("mm.media_paused"),
        "Stopped" => crate::i18n::t("mm.media_stopped"),
        "Changing" => crate::i18n::t("mm.media_changing"),
        _ => std::borrow::Cow::Borrowed(state),
    }
}

/// Square avatar / thumbnail height inside a list row.
fn row_media_h() -> f32 {
    (list_row_h() - 12.0).max(28.0)
}

fn friend_avatar(
    ui: &mut UiContext,
    state: &AppState,
    friend: &crate::state::OnlineFriendItem,
    accent: Color,
) {
    let size = row_media_h();
    let ring = tint_alpha(EMERALD, 200);
    match state
        .main_textures
        .get(&friend.image_key)
        .filter(|_| !friend.image_key.is_empty())
    {
        Some(tex) => {
            ui.img(tex)
                .w(size)
                .h(size)
                .fit(ImageFit::Cover)
                .hexagon_pointy()
                .r(3.0)
                .bd(2.0, ring);
        }
        None => {
            let initial = friend
                .name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string();
            ui.col(|ui| {
                ui.txt(&initial)
                    .sz(crate::theme::fs(13.0))
                    .bold()
                    .align(TextAlign::Center)
                    .fg(accent);
            })
            .center()
            .w(size)
            .h(size)
            .bg(crate::theme::tint_bg(accent, 34))
            .bd(2.0, ring)
            .hexagon_pointy()
            .r(3.0);
        }
    }
}

fn world_thumb(
    ui: &mut UiContext,
    state: &AppState,
    world: &crate::state::ActiveWorldItem,
    accent: Color,
) {
    let h = row_media_h();
    let w = h * 1.5;
    match state
        .main_textures
        .get(&world.image_key)
        .filter(|_| !world.image_key.is_empty())
    {
        Some(tex) => {
            ui.img(tex)
                .w(w)
                .h(h)
                .fit(ImageFit::Cover)
                .bevel_rounded(5.0, 1.2)
                .bd(1.0, border_subtle());
        }
        None => {
            ui.col(|ui| {
                icons::icon(ui, icons::WORLD, 15.0).fg(accent);
            })
            .center()
            .w(w)
            .h(h)
            .bg(crate::theme::tint_bg(accent, 24))
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2);
        }
    }
}

fn row_action_button(ui: &mut UiContext, id: &str, label: &str, color: Color, h: f32) -> bool {
    ui.tap_btn_with(id, |ui| {
        ui.txt(label)
            .sz(crate::theme::fs(11.0))
            .bold()
            .align(TextAlign::Center)
            .fg(TEXT_PRIMARY)
            .ellipsis();
    })
    .min_w(crate::theme::text_box(52.0).max(crate::theme::hit()))
    .h(h)
    .center()
    .px(8.0)
    .bg(crate::theme::tint_bg(color, 45))
    .hover_bg(crate::theme::tint_bg(color, 78))
    .bd(1.0, tint_alpha(color, 180))
    .bevel_rounded(5.5, 1.2)
    .clicked()
}

/// Tappable list row body (thumbnail + two text lines) sharing the row height with its action button.
fn list_row_body(
    ui: &mut UiContext,
    id: &str,
    h: f32,
    content: impl FnOnce(&mut UiContext),
) -> bool {
    ui.tap_btn_with(id, |ui| {
        ui.col(|ui| {
            ui.row(content).w_frac(1.0).align_center().gap(8.0);
        })
        .center()
        .grow(1.0);
    })
    .grow(1.0)
    .min_w(0.0)
    .h(h)
    .px(6.0)
    .py(2.0)
    .bg(card_inner_bg())
    .hover_bg(tile_idle_hover())
    .bd(1.0, border_subtle())
    .bevel_rounded(5.5, 1.2)
    .clicked()
}

fn open_friend_profile(state: &mut AppState, actions: &mut Vec<UiAction>, user_id: &str) {
    push_click(actions);
    super::push_nav_history(state);
    state.main_menu.user_detail_tab = 0;
    state.main_menu.active_tab = String::from("friends");
    super::close_all_detail_overlays(actions);
    actions.push(UiAction::SocialLoadUserDetail {
        user_id: user_id.to_owned(),
    });
}

fn open_world_detail(state: &mut AppState, actions: &mut Vec<UiAction>, world_id: &str) {
    push_click(actions);
    super::push_nav_history(state);
    state.main_menu.active_tab = String::from("worlds");
    super::close_all_detail_overlays(actions);
    actions.push(UiAction::ContentLoadDetail {
        kind: String::from("world"),
        id: world_id.to_owned(),
    });
}

fn friend_rows(
    ui: &mut UiContext,
    state: &mut AppState,
    friends: &[crate::state::OnlineFriendItem],
    accent: Color,
    row_h: f32,
    actions: &mut Vec<UiAction>,
) {
    let online = crate::i18n::t("common.online");
    let join_label = crate::i18n::t("common.join");
    for friend in friends {
        let join_idx = state
            .host
            .social
            .friends
            .iter()
            .position(|f| f.id == friend.id && f.is_online && !f.instance_id.is_empty());
        let mut open = false;
        let mut join = false;
        ui.row(|ui| {
            open = list_row_body(ui, &format!("mm_leaf_friend_{}", friend.id), row_h, |ui| {
                friend_avatar(ui, state, friend, accent);
                ui.col(|ui| {
                    ui.txt(&friend.name)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis();
                    let (location, location_col) = if friend.world_name.is_empty() {
                        (
                            if friend.status.is_empty() {
                                online.as_ref()
                            } else {
                                friend.status.as_str()
                            },
                            EMERALD,
                        )
                    } else {
                        (friend.world_name.as_str(), TEXT_MUTED)
                    };
                    ui.txt(location)
                        .sz(crate::theme::fs(11.0))
                        .fg(location_col)
                        .ellipsis();
                })
                .gap(1.0)
                .grow(1.0)
                .min_w(0.0);
            });
            if join_idx.is_some() {
                join = row_action_button(
                    ui,
                    &format!("mm_leaf_friend_join_{}", friend.id),
                    join_label.as_ref(),
                    EMERALD,
                    row_h,
                );
            }
        })
        .w_frac(1.0)
        .align_center()
        .gap(LIST_GAP);
        if join {
            if let Some(idx) = join_idx {
                push_click(actions);
                actions.push(UiAction::ContentJoinInstance {
                    instance_id: state.host.social.friends[idx].instance_id.clone(),
                });
            }
        } else if open {
            open_friend_profile(state, actions, &friend.id);
        }
    }
}

fn world_rows(
    ui: &mut UiContext,
    state: &mut AppState,
    worlds: &[crate::state::ActiveWorldItem],
    accent: Color,
    row_h: f32,
    actions: &mut Vec<UiAction>,
) {
    let active_instance = crate::i18n::t("mm.active_instance");
    let open_label = crate::i18n::t("mmhome.open");
    for world in worlds {
        let players = crate::i18n::tf(
            "mm.ppl",
            &[("count", &world.player_count.max(0).to_string())],
        );
        let mut open = false;
        let mut go = false;
        ui.row(|ui| {
            open = list_row_body(ui, &format!("mm_leaf_world_{}", world.id), row_h, |ui| {
                world_thumb(ui, state, world, accent);
                ui.col(|ui| {
                    ui.txt(&world.name)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis();
                    ui.row(|ui| {
                        ui.txt(&players)
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .fg(accent);
                        ui.txt(if world.region.is_empty() {
                            active_instance.as_ref()
                        } else {
                            &world.region
                        })
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .ellipsis();
                    })
                    .gap(6.0);
                })
                .gap(1.0)
                .grow(1.0)
                .min_w(0.0);
            });
            go = row_action_button(
                ui,
                &format!("mm_leaf_world_open_{}", world.id),
                open_label.as_ref(),
                accent,
                row_h,
            );
        })
        .w_frac(1.0)
        .align_center()
        .gap(LIST_GAP);
        if open || go {
            open_world_detail(state, actions, &world.id);
        }
    }
}

/// Friends / Worlds card. Rows fill the measured list height; the overflow becomes a floating
/// "+N more" pill that opens the full page.
fn social_card(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let tab = state.main_menu.leaflet_tab.min(1);
    let friends = std::mem::take(&mut state.host.online_friends);
    let worlds = std::mem::take(&mut state.host.active_worlds);
    let page = if tab == 0 { "friends" } else { "worlds" };
    ui.col(|ui| {
        let f_lbl = crate::i18n::t("dock.friends");
        let w_lbl = crate::i18n::t("dock.worlds");
        let all = crate::i18n::t("common.all");
        let mut picked = None;
        let mut open_all = false;
        ui.row(|ui| {
            picked = segment_bar(
                ui,
                "mm_home_social_seg",
                &[
                    (icons::PLAYERS, f_lbl.as_ref(), Some(friends.len()), false),
                    (icons::WORLD, w_lbl.as_ref(), Some(worlds.len()), false),
                ],
                tab,
                accent,
                true,
                true,
            );
            open_all = header_icon_button(
                ui,
                state,
                if tab == 0 { "mm_leaf_friends_all" } else { "mm_leaf_worlds_all" },
                icons::CHEVRON_RIGHT,
                all.as_ref(),
                false,
                accent,
                None,
            );
        })
        .w_frac(1.0)
        .align_center()
        .gap(6.0);
        if let Some(i) = picked {
            push_click(actions);
            state.main_menu.leaflet_tab = i;
        }

        let base_h = list_row_h();
        let len = if tab == 0 { friends.len() } else { worlds.len() };
        let list_h = ui.prev_rect_by_label("mm_home_social_list").map(|r| r.h);
        let fit = list_h
            .map(|h| ((h + LIST_GAP) / (base_h + LIST_GAP)).floor() as usize)
            .unwrap_or(3)
            .max(1);
        let shown = len.min(fit);
        // Stretch the shown rows over the leftover height (capped) so the list ends flush.
        let row_h = match list_h {
            Some(h) if shown == fit => ((h - LIST_GAP * (fit - 1) as f32) / fit as f32)
                .clamp(base_h, base_h * 1.6),
            _ => base_h,
        };
        let mut more = false;
        ui.zstack(|ui| {
            ui.scroll("mm_home_social_list", |ui| {
                if len == 0 {
                    let empty = crate::i18n::t(if tab == 0 {
                        "mm.no_friends_online"
                    } else {
                        "mm.no_active_worlds"
                    });
                    ui.txt(empty.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_DIM)
                        .wrap();
                } else if tab == 0 {
                    friend_rows(ui, state, &friends[..shown], accent, row_h, actions);
                } else {
                    world_rows(ui, state, &worlds[..shown], accent, row_h, actions);
                }
            })
            .w_frac(1.0)
            .h_frac(1.0)
            .min_h(crate::theme::hit())
            .gap(LIST_GAP);
            if len > shown {
                let label = crate::i18n::tf("mmhome.more", &[("count", &(len - shown).to_string())]);
                ui.col(|ui| {
                    ui.col(|_| {}).grow(1.0);
                    ui.row(|ui| {
                        ui.col(|_| {}).grow(1.0);
                        more = ui
                            .tap_btn_with("mm_home_social_more", |ui| {
                                ui.row(|ui| {
                                    ui.txt(&label)
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(accent);
                                    icons::icon(ui, icons::CHEVRON_RIGHT, 14.0).fg(accent);
                                })
                                .align_center()
                                .gap(4.0);
                            })
                            .h(crate::theme::hit())
                            .px(14.0)
                            .center()
                            .bg(crate::theme::tint_bg(accent, 48))
                            .hover_bg(crate::theme::tint_bg(accent, 72))
                            .bd(1.0, tint_alpha(accent, 180))
                            .shadow(10.0, SHADOW_CARD)
                            .bevel_rounded(5.5, 1.2)
                            .clicked();
                        ui.col(|_| {}).grow(1.0);
                    })
                    .w_frac(1.0);
                })
                .w_frac(1.0)
                .h_frac(1.0)
                .pb(((row_h - crate::theme::hit()) * 0.5).max(0.0));
            }
        })
        .grow(1.0)
        .w_frac(1.0)
        .min_h(crate::theme::hit());
        if open_all || more {
            push_click(actions);
            super::nav_reset_to_tab(state, page, actions);
        }
    })
    .grow(1.0)
    .p(9.0)
    .gap(7.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
    state.host.online_friends = friends;
    state.host.active_worlds = worlds;
}

/// From 120% text the tiles switch to icon-beside-text in 3 columns so 4 rows stay short.
fn tool_tiles_wide() -> bool {
    crate::theme::font_scale() > 1.4
}

#[allow(clippy::too_many_arguments)]
fn tool_tile(
    ui: &mut UiContext,
    gestures: &mut crate::state::ButtonGestureState,
    id: &str,
    icon: &str,
    label: &str,
    status: Option<&str>,
    active: bool,
    enabled: bool,
    color: Color,
    hold_secs: Option<f32>,
) -> (bool, bool) {
    let c = crate::widgets::resolve_tile_colors(active, enabled, color);
    let wide = tool_tiles_wide();
    let text = |ui: &mut UiContext, align: TextAlign| {
        let title_txt = ui
            .txt(label)
            .sz(crate::theme::fs(11.0))
            .semibold()
            .align(align)
            .fg(c.title)
            .w_frac(1.0);
        if status.is_some() {
            let _ = title_txt.ellipsis();
        } else {
            let _ = title_txt.wrap();
        }
        if let Some(status) = status {
            ui.txt(status)
                .sz(crate::theme::fs(11.0))
                .medium()
                .align(align)
                .fg(c.status)
                .ellipsis()
                .w_frac(1.0);
        }
    };
    let resp = ui
        .tap_btn_with(id, |ui| {
            if wide {
                ui.row(|ui| {
                    icons::icon(ui, icon, 18.0).fg(c.icon);
                    ui.col(|ui| text(ui, TextAlign::Left))
                        .justify_center()
                        .gap(1.0)
                        .grow(1.0)
                        .min_w(0.0);
                })
                .align_center()
                .gap(6.0)
                .grow(1.0);
            } else {
                ui.col(|ui| {
                    icons::icon(ui, icon, 18.0).fg(c.icon);
                    text(ui, TextAlign::Center);
                })
                .center()
                .gap(2.0)
                .grow(1.0);
            }
        })
        .grow(1.0)
        .min_w(0.0)
        .min_h(if wide {
            crate::theme::hit()
        } else {
            crate::theme::text_box(44.0).max(crate::theme::hit())
        })
        .px(if wide { 6.0 } else { 4.0 })
        .py(4.0)
        .bg(c.bg)
        .hover_bg(c.hover_bg)
        .bd(if active { 1.5 } else { 1.0 }, c.border)
        .bevel_rounded(7.5, 1.3)
        .opacity(if enabled { 1.0 } else { 0.5 });

    if !enabled {
        return (false, false);
    }
    if let Some(secs) = hold_secs {
        let rect = resp.prev_rect();
        let g = crate::widgets::eval_button_gestures(
            gestures,
            id,
            true,
            resp.hovered(),
            resp.clicked(),
            false,
            false,
            Some(secs),
        );
        crate::widgets::render_long_press_fill(ui, rect, g.hold_progress, AMBER);
        (g.clicked, g.long_pressed)
    } else {
        (resp.clicked(), false)
    }
}

fn quick_tools_leaflet(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    const DEFAULT_TOOLS: [&str; 12] = [
        "vr", "seated", "flight", "respawn", "camera", "advav", "chat", "cursor", "mirror",
        "home", "fbt", "mods",
    ];
    let mut order = crate::state::resolve_tile_order(
        &state.host.mm_quick_tools_order,
        &DEFAULT_TOOLS,
    );
    let reorder = state.main_menu.mm_tools_reorder_mode;

    ui.col(|ui| {
        let title = crate::i18n::t("mm.quick_tools");
        let mut toggle_reorder = false;
        let mut reset_order = false;
        leaflet_header_with(ui, icons::BOLT, title.as_ref(), accent, |ui| {
            if reorder {
                let hint = if state.main_menu.mm_tools_reorder_selected.is_some() {
                    crate::i18n::t("common.tap_target")
                } else {
                    crate::i18n::t("common.tap_to_swap")
                };
                ui.txt(hint.as_ref()).sz(crate::theme::fs(11.0)).fg(accent);
                let rst = crate::i18n::t("common.reset");
                reset_order = header_icon_button(
                    ui,
                    state,
                    "mm_tools_reset_order",
                    icons::RESET,
                    rst.as_ref(),
                    false,
                    accent,
                    None,
                );
            }
            let action = crate::i18n::t(if reorder {
                "common.done"
            } else {
                "common.reorder"
            });
            toggle_reorder = header_icon_button(
                ui,
                state,
                "mm_tools_reorder_toggle",
                if reorder { icons::CHECK } else { icons::SWAP_VERT },
                action.as_ref(),
                reorder,
                accent,
                Some("mm_tools_reorder"),
            );
        });
        if reset_order {
            push_click(actions);
            state.main_menu.mm_tools_reorder_selected = None;
            state.host.mm_quick_tools_order.clear();
            actions.push(UiAction::SetTileOrder {
                target: String::from("mm_quick_tools"),
                order: Vec::new(),
            });
        }
        if toggle_reorder {
            push_click(actions);
            state.main_menu.mm_tools_reorder_mode = !reorder;
            state.main_menu.mm_tools_reorder_selected = None;
        }

        let mut swap: Option<(usize, usize)> = None;
        let visible_indices: Vec<usize> = (0..order.len())
            .filter(|&i| {
                reorder
                    || !state
                        .extensions
                        .hidden_tiles
                        .iter()
                        .any(|h| h == &order[i])
            })
            .collect();
        let cols = if tool_tiles_wide() { 3 } else { 4 };
        ui.grid(cols, |ui| {
            for &idx in &visible_indices {
                let key = order[idx].as_str();
                let (icon, key_label, status_key, active, enabled, color) = match key {
                    "vr" => (
                        icons::VR_HEADSET,
                        if state.host.is_vr {
                            "mm.tool.desktop"
                        } else {
                            "mm.tool.switch_vr"
                        },
                        None,
                        state.host.is_vr,
                        true,
                        accent,
                    ),
                    "seated" => {
                        let use_recal = state.host.fbt_enabled && state.host.fbt_available;
                        let (lbl, st, act) = if use_recal {
                            ("qm.tile.calibrate", "qm.tile.fbt", false)
                        } else if state.host.is_seated {
                            ("mm.tool.seated", "qm.tile.active", true)
                        } else {
                            ("mm.tool.seated", "qm.tile.standing", false)
                        };
                        (icons::SEATED, lbl, Some(st), act, true, accent)
                    }
                    "flight" => (
                        icons::FLIGHT,
                        "mm.tool.flight",
                        Some(if !state.host.flight_allowed {
                            "qm.tile.flight_locked"
                        } else if state.host.is_flying {
                            "qm.tile.active"
                        } else {
                            "qm.tile.off"
                        }),
                        state.host.is_flying,
                        state.host.flight_allowed,
                        accent,
                    ),
                    "respawn" => (
                        icons::RESPAWN,
                        "mm.tool.respawn",
                        None,
                        false,
                        true,
                        accent,
                    ),
                    "camera" => (
                        icons::CAMERA,
                        "mm.tool.camera",
                        Some(if state.host.camera_open {
                            "qm.tile.open"
                        } else {
                            "qm.tile.off"
                        }),
                        state.host.camera_open,
                        true,
                        accent,
                    ),
                    "advav" => (
                        icons::AVATAR,
                        "mm.tool.avatar_settings",
                        None,
                        false,
                        true,
                        accent,
                    ),
                    "chat" => (icons::CHAT, "mm.tool.text_chat", None, false, true, accent),
                    "cursor" => (
                        icons::CURSOR,
                        "mm.tool.cursorlock",
                        None,
                        false,
                        true,
                        accent,
                    ),
                    "mirror" => (
                        icons::MIRROR,
                        "mm.tool.mirror",
                        Some(if state.host.mirror_open {
                            "qm.tile.active"
                        } else {
                            "qm.tile.off"
                        }),
                        state.host.mirror_open,
                        true,
                        accent,
                    ),
                    "home" => {
                        let holding =
                            !reorder && state.main_gestures.is_charging("mm_leaf_tool_home");
                        (
                            icons::HOME,
                            if holding {
                                "mm.tool.going_home"
                            } else {
                                "mm.tool.go_home"
                            },
                            Some(if holding {
                                "qm.tile.keep_holding"
                            } else {
                                "qm.tile.hold_to_leave"
                            }),
                            holding,
                            true,
                            if holding { AMBER } else { accent },
                        )
                    }
                    "fbt" => (
                        icons::FBT,
                        "mm.tool.full_body",
                        Some(if !state.host.fbt_available {
                            "qm.tile.no_trackers"
                        } else if state.host.fbt_enabled {
                            "qm.tile.enabled"
                        } else {
                            "qm.tile.disabled"
                        }),
                        state.host.fbt_enabled && state.host.fbt_available,
                        state.host.fbt_available,
                        accent,
                    ),
                    _ => (
                        icons::PUZZLE,
                        "mm.tool.mods",
                        None,
                        state.main_menu.active_tab == "modSettings",
                        state.host.uix_available,
                        accent,
                    ),
                };
                let label = crate::i18n::t(key_label);
                let is_selected = reorder && state.main_menu.mm_tools_reorder_selected == Some(idx);
                let status = if is_selected {
                    Some(crate::i18n::t("common.selected"))
                } else if reorder {
                    Some(crate::i18n::t("common.swap"))
                } else {
                    status_key.map(crate::i18n::t)
                };
                let (clicked, held) = tool_tile(
                    ui,
                    &mut state.main_gestures,
                    &format!("mm_leaf_tool_{key}"),
                    icon,
                    label.as_ref(),
                    status.as_deref(),
                    if reorder { is_selected } else { active },
                    if reorder { true } else { enabled },
                    if is_selected { AMBER } else { color },
                    (!reorder && key == "home")
                        .then_some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                );
                if held && !reorder && key == "home" {
                    push_click(actions);
                    actions.push(UiAction::GoHome);
                } else if clicked {
                    if reorder {
                        push_click(actions);
                        match state.main_menu.mm_tools_reorder_selected {
                            Some(prev) if prev == idx => {
                                state.main_menu.mm_tools_reorder_selected = None;
                            }
                            Some(prev) => {
                                swap = Some((prev, idx));
                                state.main_menu.mm_tools_reorder_selected = None;
                            }
                            None => {
                                state.main_menu.mm_tools_reorder_selected = Some(idx);
                            }
                        }
                    } else {
                        match key {
                            "vr" => {
                                push_click(actions);
                                actions.push(UiAction::SwitchVrMode);
                            }
                            "seated" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleSeatedOrRecalibrate);
                            }
                            "flight" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleFlight);
                            }
                            "respawn" => {
                                push_click(actions);
                                actions.push(UiAction::Respawn);
                            }
                            "camera" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleCamera);
                            }
                            "advav" => {
                                push_click(actions);
                                super::push_nav_history(state);
                                state.main_menu.active_tab = String::from("avatarSettings");
                                super::close_all_detail_overlays(actions);
                            }
                            "chat" => {
                                push_click(actions);
                                actions.push(UiAction::OpenTextChat);
                            }
                            "cursor" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleCursorLock);
                            }
                            "mirror" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleMirror {
                                    surface: String::from("main"),
                                });
                            }
                            "fbt" => {
                                push_click(actions);
                                actions.push(UiAction::ToggleFullBody);
                            }
                            "mods" => {
                                push_click(actions);
                                super::push_nav_history(state);
                                state.main_menu.active_tab = String::from("modSettings");
                                super::close_all_detail_overlays(actions);
                                actions.push(UiAction::RefreshUixSettings);
                            }
                            _ => {}
                        }
                    }
                }
            }
        })
        .w_frac(1.0)
        .gap(6.0);
        if let Some((a, b)) = swap {
            order.swap(a, b);
            state.host.mm_quick_tools_order = order.clone();
            actions.push(UiAction::SetTileOrder {
                target: String::from("mm_quick_tools"),
                order,
            });
        }
    })
    .p(9.0)
    .gap(6.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
}

fn notification_list(ui: &mut UiContext, state: &mut AppState, actions: &mut Vec<UiAction>) {
    ui.scroll("mm_leaf_notifications", |ui| {
        if state.host.notifications.is_empty() {
            let empty = crate::i18n::t("qm.no_notifications");
            ui.txt(empty.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_DIM)
                .wrap();
            return;
        }
        for notif in &state.host.notifications {
            let (kind_icon, tone, kind_key) = crate::widgets::notif_kind(&notif.category);
            let dismiss = |ui: &mut UiContext, actions: &mut Vec<UiAction>| {
                if ui
                    .tap_btn_with(&format!("mm_leaf_notif_x_{}", notif.id), |ui| {
                        icons::icon(ui, icons::CLOSE, 12.0).fg(TEXT_MUTED);
                    })
                    .min_w(crate::theme::hit())
                    .min_h(crate::theme::hit())
                    .center()
                    .bg(tile_idle_bg())
                    .hover_bg(crate::theme::tint_bg(RED, 60))
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.5, 1.2)
                    .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::NotificationDismiss {
                        message_id: notif.id.clone(),
                    });
                }
            };
            ui.col(|ui| {
                ui.row(|ui| {
                    ui.col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, kind_icon, 13.0).fg(tone);
                            let kind = crate::i18n::t(kind_key);
                            ui.txt(kind.as_ref())
                                .sz(crate::theme::fs(10.5))
                                .semibold()
                                .fg(tone)
                                .ellipsis()
                                .grow(1.0);
                        })
                        .align_center()
                        .gap(4.0);
                        ui.txt(&notif.title)
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .wrap();
                        if !notif.body.is_empty() {
                            ui.txt(&notif.body)
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_MUTED)
                                .wrap();
                        }
                    })
                    .gap(1.5)
                    .grow(1.0)
                    .min_w(0.0);
                    if notif.buttons.is_empty() {
                        dismiss(ui, actions);
                    }
                })
                .align_start()
                .gap(5.0);
                if !notif.buttons.is_empty() {
                    ui.row(|ui| {
                        for button in &notif.buttons {
                            let tone = if button.is_accept {
                                Some(EMERALD)
                            } else if button.is_decline {
                                Some(RED)
                            } else {
                                None
                            };
                            if ui
                                .tap_btn_with(&format!("mm_leaf_notif_b_{}", button.id), |ui| {
                                    ui.txt(&button.text)
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                })
                                .grow(1.0)
                                .min_w(0.0)
                                .min_h(crate::theme::hit())
                                .center()
                                .bg(tone.map_or_else(tile_idle_bg, |c| crate::theme::tint_bg(c, 48)))
                                .hover_bg(tone.map_or_else(tile_idle_hover, |c| crate::theme::tint_bg(c, 72)))
                                .bd(1.0, tone.map_or_else(border_subtle, |c| tint_alpha(c, 150)))
                                .bevel_rounded(5.5, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::NotificationButtonClick {
                                    button_id: button.id.clone(),
                                });
                            }
                        }
                        dismiss(ui, actions);
                    })
                    .gap(5.0);
                }
            })
            .p(7.0)
            .gap(6.0)
            .bg(card_inner_bg())
            .bd(1.0, tint_alpha(tone, 70))
            .bevel_rounded(6.0, 1.2);
        }
    })
    .grow(1.0)
    .min_h(crate::theme::hit())
    .gap(5.0);
}

fn activity_list(ui: &mut UiContext, state: &AppState) {
    ui.scroll("mm_leaf_activity", |ui| {
        if state.host.activity_feed.is_empty() {
            let empty = crate::i18n::t("mm.no_recent_activity");
            ui.txt(empty.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_DIM)
                .wrap();
            let hint = crate::i18n::t("mm.activity_feed_hint");
            ui.txt(hint.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_DIM)
                .wrap();
            return;
        }
        for item in &state.host.activity_feed {
            ui.col(|ui| {
                ui.row(|ui| {
                    ui.txt(&item.title)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis()
                        .grow(1.0)
                        .min_w(0.0);
                    if !item.time_text.is_empty() {
                        ui.txt(&item.time_text)
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_DIM);
                    }
                })
                .align_center()
                .gap(5.0);
                if !item.detail.is_empty() {
                    ui.txt(&item.detail)
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .wrap();
                }
            })
            .p(7.0)
            .gap(2.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.0, 1.2);
        }
    })
    .grow(1.0)
    .min_h(crate::theme::hit())
    .gap(5.0);
}

/// Notifications and Activity in one card. Without an explicit pick it opens on Notifications
/// whenever any are pending.
fn inbox_card(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let count = state.host.notifications.len();
    let tab = state
        .main_menu
        .home_inbox_tab
        .unwrap_or(if count > 0 { 0 } else { 1 })
        .min(1);
    ui.col(|ui| {
        let n_lbl = crate::i18n::t("qm.notifications");
        let a_lbl = crate::i18n::t("mmhome.activity");
        if let Some(i) = segment_bar(
            ui,
            "mm_home_inbox_seg",
            &[
                (icons::BELL, n_lbl.as_ref(), Some(count), count > 0),
                (icons::HISTORY, a_lbl.as_ref(), None, false),
            ],
            tab,
            accent,
            false,
            false,
        ) {
            push_click(actions);
            state.main_menu.home_inbox_tab = Some(i);
        }
        if tab == 0 {
            notification_list(ui, state, actions);
        } else {
            activity_list(ui, state);
        }
    })
    .grow(1.0)
    .p(9.0)
    .gap(7.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 1.8)
    .shadow(12.0, SHADOW_CARD).card_glow();
}

pub(super) fn render_home_dashboard(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let left_w = crate::theme::text_box(226.0).clamp(260.0, 330.0);
    let right_w = crate::theme::text_box(244.0).clamp(290.0, 340.0);
    // At the largest text size the left stack is taller than the canvas, so it scrolls as a whole.
    let left_scrolls = crate::theme::font_scale() > 1.6;
    ui.row(|ui| {
        if left_scrolls {
            ui.scroll("mm_home_left", |ui| {
                profile_leaflet(ui, state, accent, actions);
                session_leaflet(ui, state, accent, actions);
                media_leaflet(ui, state, accent, actions, false);
            })
            .w(left_w)
            .h_frac(1.0)
            .min_h(crate::theme::hit())
            .gap(8.0);
        } else {
            ui.col(|ui| {
                profile_leaflet(ui, state, accent, actions);
                session_leaflet(ui, state, accent, actions);
                media_leaflet(ui, state, accent, actions, true);
            })
            .w(left_w)
            .h_frac(1.0)
            .gap(8.0);
        }

        ui.col(|ui| {
            social_card(ui, state, accent, actions);
            crate::ext_view::render_section(
                ui,
                state,
                "main",
                "mm.home.quick_tools",
                accent,
                actions,
                |ui, state, actions| quick_tools_leaflet(ui, state, accent, actions),
            );
        })
        .grow(1.0)
        .min_w(0.0)
        .h_frac(1.0)
        .gap(8.0);

        ui.col(|ui| {
            inbox_card(ui, state, accent, actions);
        })
        .w(right_w)
        .h_frac(1.0);
    })
    .grow(1.0)
    .gap(8.0);
}
