use lumenic::{App, Color, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, MainNavEntry, UiAction};
use crate::theme::{
    push_click, resolve_player_accent, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg,
    EMERALD, RED, SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TILE_DISABLED_BG, tile_idle_bg,
    tile_idle_hover,
};

mod home_dashboard;

const MAX_NAV_HISTORY: usize = 24;

pub fn current_nav_entry(state: &AppState) -> MainNavEntry {
    let tab = state.main_menu.active_tab.clone();
    match tab.as_str() {
        "friends" | "currentInstance" | "messages" => {
            if let Some(inst) = &state.host.content.instance_detail {
                if !inst.id.is_empty() {
                    return MainNavEntry::InstanceDetail {
                        tab,
                        instance_id: inst.id.clone(),
                    };
                }
            }
            if let Some(gd) = &state.host.social.group_detail {
                if !gd.id.is_empty() {
                    return MainNavEntry::GroupDetail {
                        tab,
                        group_id: gd.id.clone(),
                    };
                }
            }
            if let Some(ud) = &state.host.social.user_detail {
                if !ud.id.is_empty() {
                    return MainNavEntry::UserDetail {
                        tab,
                        user_id: ud.id.clone(),
                        detail_tab: state.main_menu.user_detail_tab,
                    };
                }
            }
            MainNavEntry::Tab(tab)
        }
        "worlds" | "avatars" | "props" | "discover" | "search" => {
            if let Some(inst) = &state.host.content.instance_detail {
                if !inst.id.is_empty() {
                    return MainNavEntry::InstanceDetail {
                        tab,
                        instance_id: inst.id.clone(),
                    };
                }
            }
            if let Some(det) = &state.host.content.detail {
                if !det.id.is_empty() {
                    return MainNavEntry::ContentDetail {
                        tab,
                        kind: det.kind.clone(),
                        id: det.id.clone(),
                    };
                }
            }
            if let Some(gd) = &state.host.social.group_detail {
                if !gd.id.is_empty() {
                    return MainNavEntry::GroupDetail {
                        tab,
                        group_id: gd.id.clone(),
                    };
                }
            }
            if let Some(ud) = &state.host.social.user_detail {
                if !ud.id.is_empty() {
                    return MainNavEntry::UserDetail {
                        tab,
                        user_id: ud.id.clone(),
                        detail_tab: state.main_menu.user_detail_tab,
                    };
                }
            }
            MainNavEntry::Tab(tab)
        }
        _ => MainNavEntry::Tab(tab),
    }
}

pub fn push_nav_entry(state: &mut AppState, entry: MainNavEntry) {
    if state.main_menu.nav_history.last() != Some(&entry) {
        state.main_menu.nav_history.push(entry);
        if state.main_menu.nav_history.len() > MAX_NAV_HISTORY {
            state.main_menu.nav_history.remove(0);
        }
    }
}

pub fn push_nav_history(state: &mut AppState) {
    let entry = current_nav_entry(state);
    push_nav_entry(state, entry);
}

pub fn close_all_detail_overlays(actions: &mut Vec<UiAction>) {
    actions.push(UiAction::ContentCloseDetail);
    actions.push(UiAction::ContentCloseInstanceDetail);
    actions.push(UiAction::SocialCloseUserDetail);
    actions.push(UiAction::SocialCloseGroupDetail);
}

pub fn nav_reset_to_tab(state: &mut AppState, tab: &str, actions: &mut Vec<UiAction>) {
    state.main_menu.nav_history.clear();
    state.main_menu.quit_confirm = false;
    state.main_menu.go_home_confirm = false;
    state.main_menu.aas_profile_edit_mode = false;
    state.main_menu.aas_profile_editor_target.clear();
    state.main_menu.profile_editing = false;
    state.main_menu.safety_confirm_action.clear();
    state.main_menu.group_edit_id.clear();
    state.main_menu.active_tab = String::from(tab);
    close_all_detail_overlays(actions);
    actions.push(UiAction::ExtSelectTab {
        surface: String::from("main"),
        tab_id: String::new(),
    });

    if tab == "worlds" || tab == "avatars" || tab == "props" {
        state.main_menu.browser_local_filter.set_text("");
        let list = match tab {
            "worlds" => &state.host.content.worlds,
            "avatars" => &state.host.content.avatars,
            _ => &state.host.content.props,
        };
        if !list.loaded_once && !list.loading {
            state.main_menu.cb_auto_loaded.insert(String::from(tab));
            actions.push(UiAction::ContentLoadList {
                kind: String::from(tab),
                category_key: list.category_key.clone(),
                is_system: list.is_system,
                page: 0,
                sort_order: list.sort_order,
                ascending: list.ascending,
            });
        } else if list.loaded_once && !list.loading && list.page == 0 {
            actions.push(UiAction::ContentRefreshIfStale {
                kind: String::from(tab),
            });
        }
    } else if tab == "discover" && !state.host.content.discover_loading {
        actions.push(UiAction::ContentLoadDiscover);
    } else if tab == "home" {
        actions.push(UiAction::SocialEnsureHomeFeeds);
    }
}

pub fn nav_go_back(state: &mut AppState, fallback_tab: &str, actions: &mut Vec<UiAction>) {
    state.main_menu.aas_profile_edit_mode = false;
    state.main_menu.aas_profile_editor_target.clear();
    state.main_menu.profile_editing = false;
    state.main_menu.safety_confirm_action.clear();
    state.main_menu.group_edit_id.clear();

    match state.main_menu.nav_history.pop() {
        Some(MainNavEntry::Tab(tab)) => {
            state.main_menu.active_tab = tab;
            close_all_detail_overlays(actions);
        }
        Some(MainNavEntry::ContentDetail { tab, kind, id }) => {
            state.main_menu.active_tab = tab;
            actions.push(UiAction::ContentCloseInstanceDetail);
            actions.push(UiAction::SocialCloseUserDetail);
            actions.push(UiAction::SocialCloseGroupDetail);
            let already_loaded = state
                .host
                .content
                .detail
                .as_ref()
                .is_some_and(|d| d.kind == kind && d.id == id);
            if !already_loaded {
                actions.push(UiAction::ContentLoadDetail { kind, id });
            }
        }
        Some(MainNavEntry::InstanceDetail { tab, instance_id }) => {
            state.main_menu.active_tab = tab;
            actions.push(UiAction::ContentCloseDetail);
            actions.push(UiAction::SocialCloseUserDetail);
            actions.push(UiAction::SocialCloseGroupDetail);
            let already_loaded = state
                .host
                .content
                .instance_detail
                .as_ref()
                .is_some_and(|i| i.id == instance_id);
            if !already_loaded {
                actions.push(UiAction::ContentLoadInstanceDetail { instance_id });
            }
        }
        Some(MainNavEntry::UserDetail {
            tab,
            user_id,
            detail_tab,
        }) => {
            state.main_menu.active_tab = tab;
            state.main_menu.user_detail_tab = detail_tab;
            actions.push(UiAction::ContentCloseDetail);
            actions.push(UiAction::ContentCloseInstanceDetail);
            actions.push(UiAction::SocialCloseGroupDetail);
            let already_loaded = state
                .host
                .social
                .user_detail
                .as_ref()
                .is_some_and(|u| u.id == user_id);
            if !already_loaded {
                actions.push(UiAction::SocialLoadUserDetail {
                    user_id: user_id.clone(),
                });
            }
            if detail_tab == 3 {
                let kind = match state.main_menu.user_content_tab.min(2) {
                    0 => "avatars",
                    1 => "worlds",
                    _ => "props",
                };
                actions.push(UiAction::SocialLoadUserContent {
                    user_id,
                    kind: String::from(kind),
                });
            }
        }
        Some(MainNavEntry::GroupDetail { tab, group_id }) => {
            state.main_menu.active_tab = tab;
            actions.push(UiAction::ContentCloseDetail);
            actions.push(UiAction::ContentCloseInstanceDetail);
            actions.push(UiAction::SocialCloseUserDetail);
            let already_loaded = state
                .host
                .social
                .group_detail
                .as_ref()
                .is_some_and(|g| g.id == group_id);
            if !already_loaded {
                actions.push(UiAction::SocialLoadGroupDetail { group_id });
            }
        }
        None => {
            state.main_menu.active_tab = String::from(fallback_tab);
            close_all_detail_overlays(actions);
        }
    }
}

pub(crate) fn has_active_modal(state: &AppState) -> bool {
    state.host.content.group_mod_prompt.is_some()
        || crate::onboarding::is_active(state)
        || !state.host.disclaimer_accepted
        || state.host.show_whats_new
        || state.host.update_status.show_modal
        || state.host.system_alert.is_some()
        || state.extensions.mm_modal.is_some()
        || state.main_menu.active_dropdown.is_some()
        || state.main_menu.info_modal_open
        || state.main_menu.share_modal_open
        || state.main_menu.cb_create_cat_kind.is_some()
        || state.main_menu.cb_delete_cat_confirm.is_some()
        || state.main_menu.cb_cat_picker_open
}

pub fn back_button_label(state: &AppState, fallback: &'static str) -> std::borrow::Cow<'static, str> {
    if state.main_menu.nav_history.is_empty() {
        crate::i18n::t(fallback)
    } else {
        crate::i18n::t("common.back")
    }
}

#[allow(clippy::too_many_arguments)]
fn util_tile(
    ui: &mut UiContext,
    gestures: &mut crate::state::ButtonGestureState,
    id: &str,
    icon_path: &str,
    label: &str,
    active: bool,
    enabled: bool,
    active_color: Color,
    hold_secs: Option<f32>,
    hold_color: Color,
) -> (bool, bool) {
    let (bg, hover_bg, border, icon_col, title_col) = if !enabled {
        (
            TILE_DISABLED_BG,
            TILE_DISABLED_BG,
            Color::rgba(100, 116, 139, 32),
            TEXT_DIM,
            TEXT_DIM,
        )
    } else if active {
        (
            tint_alpha(active_color, 54),
            tint_alpha(active_color, 78),
            tint_alpha(active_color, 195),
            active_color,
            TEXT_PRIMARY,
        )
    } else {
        (
            tile_idle_bg(),
            tile_idle_hover(),
            border_subtle(),
            Color::rgb(203, 213, 225),
            TEXT_PRIMARY,
        )
    };

    let resp = ui
        .btn_with(id, |ui| {
            ui.col(|ui| {
                icons::icon(ui, icon_path, 17.0).fg(icon_col);
                ui.txt(label)
                    .sz(crate::theme::fs(10.0))
                    .semibold()
                    .align(TextAlign::Center)
                    .fg(title_col)
                    .wrap()
                    .w_frac(1.0);
            })
            .center()
            .gap(3.0)
            .grow(1.0);
        })
        .grow(1.0)
        .h_frac(1.0)
        .min_h(crate::theme::tile_min_h())
        .p(4.5)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if active { 1.5 } else { 1.0 }, border)
        .bevel_rounded(7.5, 1.3)
        .opacity(if enabled { 1.0 } else { 0.5 });

    if !enabled {
        return (false, false);
    }
    if let Some(secs) = hold_secs {
        let hovered = resp.hovered();
        let clicked = resp.clicked();
        let rect = resp.prev_rect();
        let g = crate::widgets::eval_button_gestures(
            gestures,
            id,
            true,
            hovered,
            clicked,
            false,
            false,
            Some(secs),
        );
        crate::widgets::render_long_press_fill(ui, rect, g.hold_progress, hold_color);
        (g.clicked, g.long_pressed)
    } else {
        (resp.clicked(), false)
    }
}

/// Shared sleek Obsidian Slate floating tooltip overlay positioned near the cursor.
pub fn render_floating_tooltip(
    ui: &mut UiContext,
    text: &str,
    _accent: Color,
    layout: &mut crate::state::FloatingTooltipState,
) {
    if text.trim().is_empty() {
        return;
    }
    let Some([px, py]) = ui.pointer_pos() else {
        return;
    };
    let [vw, vh] = ui.viewport_size();
    let preferred_x = px + 16.0;
    let right_space = (vw - preferred_x - 10.0).max(60.0);
    let left_space = (px - 24.0).max(60.0);
    let same_tooltip = layout.text == text;
    let measured_w =
        (same_tooltip && layout.width > 0.0).then(|| layout.width.clamp(60.0, 300.0));
    let place_left = measured_w.is_some_and(|width| width + 16.0 > right_space)
        && left_space > right_space;
    let max_w = if place_left {
        left_space.min(300.0)
    } else {
        right_space.min(300.0)
    };
    let tx = if place_left {
        let actual_w = measured_w.unwrap_or(max_w).min(max_w);
        (px - actual_w - 14.0).max(10.0)
    } else {
        preferred_x
    };
    let ty = if py + 84.0 > vh - 10.0 {
        (py - 64.0).max(10.0)
    } else {
        py + 18.0
    };

    let mut rendered_w = None;
    ui.overlay(|ui| {
        let card = ui.col(|ui| {
            ui.txt(text).sz(crate::theme::fs(11.0)).fg(TEXT_PRIMARY).wrap();
        })
        .pos(tx, ty)
        .max_w(max_w)
        .px(10.0)
        .py(7.0)
        .bg(Color::rgba(11, 15, 24, 246))
        .bd(1.2, border_subtle())
        .bevel_rounded(7.0, 1.5)
        .shadow(14.0, Color::rgba(0, 0, 0, 190))
        .passthrough();
        rendered_w = card.prev_rect().map(|rect| rect.w);
    });
    if same_tooltip {
        if let Some(width) = rendered_w {
            layout.width = width;
        }
    } else {
        layout.text.clear();
        layout.text.push_str(text);
        layout.width = 0.0;
    }
}

/// Renders the Phase 3A Main Menu Shell & Home Dashboard (1280x720 logical 16:9).
pub fn render_main_menu(
    ui: &mut UiContext,
    _app: &mut App,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
) {
    state.main_menu.hovered_tooltip.clear();
    state.main_menu.aas_preview_rendered = false;
    if state.host.nav_seq != state.main_menu.last_nav_seq {
        state.main_menu.last_nav_seq = state.host.nav_seq;
        if !state.host.nav_tab.is_empty() {
            state.main_menu.nav_history.clear();
            state.main_menu.active_tab = state.host.nav_tab.clone();
            actions.push(UiAction::ExtSelectTab {
                surface: String::from("main"),
                tab_id: String::new(),
            });
        }
    }
    if state.host.mm_open_seq != state.main_menu.last_open_seq {
        state.main_menu.last_open_seq = state.host.mm_open_seq;
        match state.main_menu.active_tab.as_str() {
            "worlds" | "avatars" | "props" => {
                actions.push(UiAction::ContentRefreshIfStale {
                    kind: state.main_menu.active_tab.clone(),
                });
            }
            "discover" if !state.host.content.discover_loading => {
                actions.push(UiAction::ContentLoadDiscover);
            }
            "home" => {
                actions.push(UiAction::SocialEnsureHomeFeeds);
            }
            _ => {}
        }
    }
    crate::theme::begin_frame(state);
    crate::i18n::set_active_locale(&state.host.ui_language);
    crate::onboarding::maybe_auto_start(state);
    crate::onboarding::prepare_frame(state, actions);
    let accent = resolve_player_accent(state);

    // Menu-wide hex cursor-follow glow shader behind all floating cards
    let shader_uniforms = crate::widgets::compute_bg_glow_uniforms(
        ui,
        state.main_menu.mm_root_rect,
        accent,
    );

    let outer_resp = ui
        .zstack(|ui| {
            crate::widgets::render_bg_glow(ui, "mm_bg_glow", 0x4C55_4D10, shader_uniforms);

            ui.col(|ui| {
                render_main_header(ui, state, accent, actions);
                ui.col(|ui| {
                render_main_top_navigation(ui, state, accent, actions);

                // =============================================================
                // 1. MAIN CONTENT AREA (HOME DASHBOARD OR PAGE PLACEHOLDER)
                // =============================================================
                let active_tab = state.main_menu.active_tab.clone();
                let active_mm_ext_page = state.extensions.mm_active_page.take();
                ui.col(|ui| {
                if let Some(ref ext_page) = active_mm_ext_page {
                    crate::ext_view::render_ext_page(ui, state, "main", ext_page, accent, actions);
                } else {
                match active_tab.as_str() {
                    "home" => {
                        crate::ext_view::render_slot_only(ui, state, "main", "mm.home.banner", accent, actions);
                        home_dashboard::render_home_dashboard(ui, state, accent, actions);
                    }
                    "modSettings" => crate::uix_view::render_uix_mod_settings(ui, state, accent, actions),
                    "worlds" | "avatars" | "props" => {
                        crate::content_browser::render_content_browser(ui, state, &active_tab, accent, actions);
                    }
                    "search" => {
                        crate::content_browser::render_global_search_view(ui, state, accent, actions);
                    }
                    "friends" => {
                        crate::social_view::render_friends_page(ui, state, accent, actions);
                    }
                    "messages" => {
                        crate::social_view::render_messages_page(ui, state, accent, actions);
                    }
                    "discover" => {
                        crate::content_browser::render_discover_page(ui, state, accent, actions);
                    }
                    "settings" => {
                        crate::settings_view::render_settings_page(ui, state, accent, actions);
                    }
                    "avatarSettings" => {
                        crate::avatar_settings_view::render_avatar_settings_page(
                            ui, state, accent, actions,
                        );
                    }
                    _ => {
                        crate::ext_view::render_slot_only(ui, state, "main", "mm.home.banner", accent, actions);
                        home_dashboard::render_home_dashboard(ui, state, accent, actions);
                    }
                }
                }
                })
                .grow(1.0)
                .w_frac(1.0)
                .p(5.0)
                .gap(8.0)
                .bg(card_bg())
                .bd(1.5, border_subtle())
                .bevel_rounded(10.0, 2.0)
                .shadow(12.0, SHADOW_CARD);

                // Optional Main Menu extension tab strip (shown only when mods register MM tabs)
                if !state.extensions.mm_tabs.is_empty() {
                    ui.row(|ui| {
                        icons::icon(ui, icons::PUZZLE, 13.0).fg(accent);
                        ui.hscroll("mm_ext_tabs_hscroll", |ui| {
                            for etab in &state.extensions.mm_tabs {
                                let is_active = active_mm_ext_page
                                    .as_ref()
                                    .is_some_and(|p| p.ext_id == etab.ext_id && p.tab_id == etab.id);
                                if ui
                                    .btn_with(&format!("mm_ext_tab_{}_{}", etab.ext_id, etab.id), |ui| {
                                        ui.row(|ui| {
                                            let ic = if etab.icon.is_empty() { icons::PUZZLE } else { &etab.icon };
                                            icons::icon(ui, ic, 14.0)
                                                .fg(if is_active { accent } else { TEXT_MUTED });
                                            ui.txt(&etab.label)
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(if is_active { TEXT_PRIMARY } else { TEXT_MUTED });
                                            if !etab.badge.is_empty() {
                                                ui.txt(&etab.badge)
                                                    .sz(crate::theme::fs(9.5))
                                                    .bold()
                                                    .fg(Color::rgb(12, 18, 28))
                                                    .bg(accent)
                                                    .px(4.5)
                                                    .py(1.0)
                                                    .bevel_rounded(3.5, 1.0);
                                            }
                                        })
                                        .align_center()
                                        .gap(5.0);
                                    })
                                    .px(10.0)
                                    .py(4.5)
                                    .bg(if is_active { tint_alpha(accent, 52) } else { tile_idle_bg() })
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, if is_active { tint_alpha(accent, 175) } else { border_subtle() })
                                    .bevel_rounded(6.0, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    actions.push(UiAction::ExtSelectTab {
                                        surface: String::from("main"),
                                        tab_id: format!("{}:{}", etab.ext_id, etab.id),
                                    });
                                }
                            }
                        })
                        .grow(1.0)
                        .gap(6.0)
                        .no_scrollbar();
                    })
                    .align_center()
                    .w_frac(1.0)
                    .px(10.0)
                    .py(5.0)
                    .gap(8.0)
                    .bg(card_bg())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(8.0, 1.5);
                }
                state.extensions.mm_active_page = active_mm_ext_page;
                })
                .grow(1.0)
                .w_frac(1.0)
                .gap(-2.0);
            })
            .w_frac(1.0)
            .h_frac(1.0)
            .p(14.0)
            .gap(6.0);

            if let Some(prompt) = state.host.content.group_mod_prompt.take() {
                crate::quick_menu::render_group_mod_prompt_modal(ui, &prompt, accent, actions, "mm");
                state.host.content.group_mod_prompt = Some(prompt);
            }
            if let Some(alert) = state.host.system_alert.take() {
                if crate::settings_view::render_system_alert_modal(
                    ui, &alert, accent, actions, "mm",
                ) {
                    state.host.system_alert = Some(alert);
                }
            } else if crate::onboarding::is_active(state) {
                crate::onboarding::render_onboarding_overlay(ui, state, accent, actions);
            } else if !state.host.disclaimer_accepted {
                crate::settings_view::render_first_use_disclaimer_modal(
                    ui, state, accent, actions, "mm",
                );
            } else if state.host.show_whats_new {
                crate::settings_view::render_whats_new_modal(
                    ui, state, accent, actions, "mm",
                );
            } else if state.host.update_status.show_modal {
                crate::settings_view::render_mod_update_modal(
                    ui, state, accent, actions, "mm",
                );
            } else if let Some(ext_modal) = state.extensions.mm_modal.take() {
                crate::ext_view::render_ext_modal(ui, state, "main", &ext_modal, accent, actions);
                state.extensions.mm_modal = Some(ext_modal);
            } else if let Some(dd) = state.main_menu.active_dropdown.take() {
                if crate::settings_view::render_dropdown_modal(ui, &dd, accent, actions, "mm") {
                    state.main_menu.active_dropdown = Some(dd);
                }
            } else if state.main_menu.cb_delete_cat_confirm.is_some()
                || state.main_menu.cb_create_cat_kind.is_some()
            {
                crate::content_browser::render_category_manage_modal(ui, state, accent, actions);
            } else if state.main_menu.cb_cat_picker_open {
                let pick_detail = state.host.content.detail.clone();
                if let Some(detail) = pick_detail {
                    if state.main_menu.cb_cat_picker_content_id == detail.id {
                        crate::content_browser::render_content_category_picker_modal(
                            ui, state, &detail, accent, actions,
                        );
                    } else {
                        state.main_menu.cb_cat_picker_open = false;
                    }
                } else {
                    state.main_menu.cb_cat_picker_open = false;
                }
            } else if state.main_menu.share_modal_open {
                let share_detail = state.host.content.detail.clone();
                if let Some(detail) = share_detail {
                    if state.main_menu.share_modal_content_id == detail.id
                        && detail.is_mine
                        && (detail.kind == "avatar" || detail.kind == "prop")
                    {
                        crate::content_browser::render_content_share_modal(
                            ui, state, &detail, accent, actions,
                        );
                    } else {
                        state.main_menu.share_modal_open = false;
                    }
                } else {
                    state.main_menu.share_modal_open = false;
                }
            }
        })
        .w_frac(1.0)
        .h_frac(1.0);

    if let Some(r) = outer_resp.prev_rect() {
        state.main_menu.mm_root_rect = Some([r.x, r.y, r.w, r.h]);
    }

    if state.main_menu.info_modal_open {
        render_game_instance_info_modal(ui, state, accent, actions);
    }

    if has_active_modal(state) {
        state.main_menu.aas_preview_rendered = false;
    }

    if !state.main_menu.aas_preview_rendered {
        state.main_menu.aas_preview_rect = None;
        if state.main_menu.aas_preview_dragging {
            state.main_menu.aas_preview_dragging = false;
            if state.main_menu.aas_preview_target.starts_with("worldpano:") {
                actions.push(UiAction::WorldPanoLook {
                    delta_x: 0.0,
                    delta_y: 0.0,
                    is_dragging: false,
                });
            } else {
                actions.push(UiAction::AvatarPreviewRotate {
                    delta: 0.0,
                    is_dragging: false,
                });
            }
        }
        if state.main_menu.aas_last_preview_sync.take().is_some() {
            state.main_menu.aas_preview_target.clear();
            actions.push(UiAction::SyncAvatarPreview {
                surface_id: 0,
                active: false,
                target: String::new(),
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            });
        }
    }

    if !state.main_menu.hovered_tooltip.is_empty() {
        let tip = state.main_menu.hovered_tooltip.clone();
        render_floating_tooltip(ui, &tip, accent, &mut state.main_menu.tooltip_layout);
    }
}

fn render_main_header(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.row(|ui| {
        let search_bar_rect = ui
            .row(|ui| {
                icons::icon(ui, icons::SEARCH, 15.0).fg(accent);
                let search_ph = crate::i18n::t("mm.search_placeholder");
                let mut inp = ui
                    .input("mm_search_input", &mut state.main_menu.search_input)
                    .placeholder(search_ph.as_ref())
                    .bg(card_inner_bg())
                    .fg(TEXT_PRIMARY)
                    .grow(1.0);
                let submitted = inp.submitted();
                if state.host.is_vr && inp.clicked() {
                    actions.push(UiAction::OpenVirtualKeyboard {
                        surface_id: 0,
                        field_id: String::from("mm_search_input"),
                        initial_text: state.main_menu.search_input.text(),
                        title: crate::i18n::t("common.search").into_owned(),
                        placeholder: search_ph.into_owned(),
                        max_len: 128,
                        hidden: false,
                    });
                }
                crate::widgets::search_clear_btn(
                    ui,
                    "mm_search_input_clear",
                    &mut state.main_menu.search_input,
                    actions,
                );

                let go_clicked = ui
                    .btn_with("mm_btn_global_search", |ui| {
                        let s_lbl = crate::i18n::t("common.search");
                        ui.txt(s_lbl.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .px(11.0)
                    .h(crate::theme::text_box(30.0))
                    .py(0.0)
                    .bg(tint_alpha(accent, 48))
                    .hover_bg(tint_alpha(accent, 82))
                    .bd(1.0, border_subtle())
                    .bevel_corners_rounded(5.0, 5.0, 5.0, 5.0, 1.2)
                    .clicked();

                if submitted || go_clicked {
                    let q = state.main_menu.search_input.text();
                    if !q.trim().is_empty() {
                        push_nav_history(state);
                        state.main_menu.active_tab = String::from("search");
                        state.main_menu.search_filter_kind = String::from("all");
                        push_click(actions);
                        close_all_detail_overlays(actions);
                        actions.push(UiAction::ContentGlobalSearch { query: q });
                    }
                }
            })
            .align_center()
            .grow(1.0)
            .h(crate::theme::text_box(32.0))
            .px(10.0)
            .py(0.0)
            .gap(8.0)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_corners_rounded(6.0, 6.0, 6.0, 6.0, 1.3)
            .prev_rect();
        if let Some(r) = search_bar_rect {
            state.main_menu.spotlight_rects.insert("mm_search_bar", r);
        }

        let (mic_icon, mic_key, mic_color) = if state.host.is_muted {
            (icons::MIC_OFF, "dock.unmute", RED)
        } else {
            (icons::MIC, "dock.mute", EMERALD)
        };
        let mic_lbl = crate::i18n::t(mic_key);
        if ui
            .btn_with("mm_header_mute", |ui| {
                ui.row(|ui| {
                    icons::icon(ui, mic_icon, 14.0).fg(mic_color);
                    ui.txt(mic_lbl.as_ref())
                        .sz(crate::theme::fs(10.5))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                })
                .align_center()
                .gap(5.0);
            })
            .w(crate::theme::text_box(92.0))
            .px(10.0)
            .h(crate::theme::text_box(32.0))
            .py(0.0)
            .bg(tint_alpha(mic_color, 28))
            .hover_bg(tint_alpha(mic_color, 54))
            .bd(1.0, tint_alpha(mic_color, 120))
            .bevel_corners_rounded(5.0, 5.0, 5.0, 5.0, 1.2)
            .clicked()
        {
            push_click(actions);
            actions.push(UiAction::ToggleMute);
        }

        let fps_color = if state.host.fps >= 60 {
            EMERALD
        } else if state.host.fps >= 36 {
            AMBER
        } else {
            RED
        };
        if ui
            .btn_with("mm_header_telemetry", |ui| {
                ui.row(|ui| {
                    ui.col(|_| {})
                        .w(5.0)
                        .h(5.0)
                        .r(2.5)
                        .bg(fps_color);
                    ui.txt(&format!("{} FPS", state.host.fps.max(0)))
                        .sz(crate::theme::fs(9.5))
                        .bold()
                        .fg(fps_color);
                    ui.col(|_| {})
                        .w(1.0)
                        .h(10.0)
                        .bg(Color::rgba(148, 163, 184, 65));
                    ui.txt(&format!("{} ms", state.host.game_ping.max(0)))
                        .sz(crate::theme::fs(9.5))
                        .fg(TEXT_MUTED);
                })
                .align_center()
                .gap(4.0);
            })
            .w(crate::theme::text_box(104.0))
            .h(crate::theme::text_box(32.0))
            .px(6.0)
            .py(0.0)
            .bg(card_inner_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_corners_rounded(5.0, 5.0, 5.0, 5.0, 1.2)
            .clicked()
        {
            push_click(actions);
            state.main_menu.info_modal_open = true;
        }

        ui.col(|ui| {
            let clock = if state.host.clock_text.is_empty() {
                "--:--"
            } else {
                &state.host.clock_text
            };
            ui.txt(clock)
                .sz(crate::theme::fs(14.0))
                .bold()
                .align(TextAlign::Right)
                .fg(TEXT_PRIMARY)
                .w_frac(1.0);
            if !state.host.date_text.is_empty() {
                ui.txt(&state.host.date_text)
                    .sz(crate::theme::fs(9.5))
                    .align(TextAlign::Right)
                    .fg(TEXT_MUTED)
                    .w_frac(1.0);
            }
        })
        .w(crate::theme::text_box(90.0))
        .gap(1.0);
    })
    .align_center()
    .px(12.0)
    .py(4.0)
    .gap(10.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 2.0)
    .shadow(14.0, SHADOW_CARD);
}

fn dock_nav_btn_gestures(
    ui: &mut UiContext,
    state: &mut AppState,
    id: &str,
    icon: &str,
    label: &str,
    active: bool,
    accent: Color,
    long_press_secs: Option<f32>,
    long_press_color: Color,
    tooltip: Option<&str>,
) -> crate::widgets::ButtonGestureResult {
    let (bg, hover_bg, bd, fg, icon_col) = if active {
        (
            card_bg(),
            tint_alpha(accent, 52),
            tint_alpha(accent, 175),
            TEXT_PRIMARY,
            accent,
        )
    } else {
        (
            tile_idle_bg(),
            tile_idle_hover(),
            border_subtle(),
            TEXT_MUTED,
            Color::rgb(203, 213, 225),
        )
    };

    let resp = ui
        .btn_with(id, |ui| {
            ui.row(|ui| {
                icons::icon(ui, icon, 15.0).fg(icon_col);
                ui.txt(label)
                    .sz(crate::theme::fs(12.0))
                    .semibold()
                    .fg(fg);
            })
            .center()
            .grow(1.0)
            .gap(6.0);
        })
        .min_w(crate::theme::text_box(72.0))
        .h(crate::theme::text_box(32.0))
        .px(9.0)
        .py(5.0)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if active { 1.5 } else { 1.0 }, bd)
        .bevel_corners_rounded(7.0, 7.0, 3.0, 3.0, 1.8);

    let hovered = resp.hovered();
    let clicked = resp.clicked();
    let double_clicked = resp.double_clicked();
    let prev_rect = resp.prev_rect();
    if id == "mm_dock_exit" {
        if let Some(r) = prev_rect {
            state.main_menu.spotlight_rects.insert("mm_dock_exit", r);
        }
    } else if id == "mm_dock_props" {
        if let Some(r) = prev_rect {
            state.main_menu.spotlight_rects.insert("mm_dock_props", r);
        }
    }
    if hovered {
        if let Some(tip) = tooltip {
            state.main_menu.hovered_tooltip = String::from(tip);
        }
    }
    let gesture = crate::widgets::eval_button_gestures(
        &mut state.main_gestures,
        id,
        true,
        hovered,
        clicked,
        double_clicked,
        false,
        long_press_secs,
    );
    if gesture.hold_progress > 0.0 {
        crate::widgets::render_long_press_fill(
            ui,
            prev_rect,
            gesture.hold_progress,
            long_press_color,
        );
    }
    gesture
}

fn dock_nav_btn(
    ui: &mut UiContext,
    id: &str,
    icon: &str,
    label: &str,
    active: bool,
    accent: Color,
) -> bool {
    let (bg, hover_bg, bd, fg, icon_col) = if active {
        (
            card_bg(),
            tint_alpha(accent, 52),
            tint_alpha(accent, 175),
            TEXT_PRIMARY,
            accent,
        )
    } else {
        (
            tile_idle_bg(),
            tile_idle_hover(),
            border_subtle(),
            TEXT_MUTED,
            Color::rgb(203, 213, 225),
        )
    };

    ui.btn_with(id, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icon, 15.0).fg(icon_col);
            ui.txt(label)
                .sz(crate::theme::fs(12.0))
                .semibold()
                .fg(fg);
        })
        .center()
        .grow(1.0)
        .gap(6.0);
    })
    .min_w(crate::theme::text_box(72.0))
    .h(crate::theme::text_box(32.0))
    .px(9.0)
    .py(5.0)
    .bg(bg)
    .hover_bg(hover_bg)
    .bd(if active { 1.5 } else { 1.0 }, bd)
    .bevel_corners_rounded(7.0, 7.0, 3.0, 3.0, 1.8)
    .clicked()
}

fn render_main_top_navigation(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let dock_rect = ui.row(|ui| {
        for (tab_id, icon, label_key) in [
            ("home", icons::HOME, "dock.home"),
            ("friends", icons::PLAYERS, "dock.friends"),
            ("avatars", icons::AVATAR, "dock.avatars"),
            ("worlds", icons::WORLD, "dock.worlds"),
            ("props", icons::CUBE, "dock.props"),
        ] {
            let label = crate::i18n::t(label_key);
            let btn_id = format!("mm_dock_{tab_id}");
            if tab_id == "props" {
                let del_active = state.host.prop_delete_mode;
                let charging = state.main_gestures.is_charging(&btn_id);
                let props_lbl = if charging {
                    if del_active {
                        crate::i18n::t("dock.exit_del_progress")
                    } else {
                        crate::i18n::t("dock.delete_progress")
                    }
                } else if del_active {
                    crate::i18n::t("dock.del_mode")
                } else {
                    label
                };
                let props_tip = if del_active {
                    crate::i18n::t("dock.props_del_tip")
                } else {
                    crate::i18n::t("dock.props_tip")
                };
                let g = dock_nav_btn_gestures(
                    ui,
                    state,
                    &btn_id,
                    if del_active { icons::TRASH } else { icon },
                    props_lbl.as_ref(),
                    del_active || state.main_menu.active_tab == tab_id,
                    if del_active { RED } else { accent },
                    Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                    RED,
                    Some(props_tip.as_ref()),
                );
                if g.long_pressed {
                    push_click(actions);
                    actions.push(UiAction::TogglePropDeleteMode);
                } else if g.clicked {
                    push_click(actions);
                    nav_reset_to_tab(state, tab_id, actions);
                }
            } else if dock_nav_btn(
                ui,
                &btn_id,
                icon,
                label.as_ref(),
                state.main_menu.active_tab == tab_id,
                accent,
            ) {
                push_click(actions);
                nav_reset_to_tab(state, tab_id, actions);
            }
        }

        let unread_msgs = state.host.notifications.len();
        for (tab_id, icon, label_key) in [
            ("messages", icons::MAIL, "dock.messages"),
            ("discover", icons::COMPASS, "dock.discover"),
            ("settings", icons::SETTINGS, "dock.settings"),
        ] {
            let label = crate::i18n::t(label_key);
            let btn_id = format!("mm_dock_{tab_id}");
            let dyn_lbl = if tab_id == "messages" && unread_msgs > 0 {
                if unread_msgs > 99 {
                    format!("{} (99+)", label.as_ref())
                } else {
                    format!("{} ({unread_msgs})", label.as_ref())
                }
            } else {
                label.into_owned()
            };
            let is_active = state.main_menu.active_tab == tab_id;
            let col = if tab_id == "messages" && unread_msgs > 0 && !is_active {
                AMBER
            } else {
                accent
            };
            if dock_nav_btn(ui, &btn_id, icon, &dyn_lbl, is_active, col) {
                push_click(actions);
                nav_reset_to_tab(state, tab_id, actions);
            }
        }

        ui.col(|_| {}).grow(1.0);

        // Exit (2-step tap: quit game | hold: disconnect from instance)
        let exit_charging = state.main_gestures.is_charging("mm_dock_exit");
        let exit_lbl = if exit_charging {
            crate::i18n::t("dock.disconnecting")
        } else if state.main_menu.quit_confirm {
            crate::i18n::t("dock.confirm_q")
        } else {
            crate::i18n::t("dock.exit")
        };
        let exit_tip = crate::i18n::t("dock.exit_tip");
        let exit_g = dock_nav_btn_gestures(
            ui,
            state,
            "mm_dock_exit",
            icons::LOGOUT,
            exit_lbl.as_ref(),
            state.main_menu.quit_confirm || exit_charging,
            if exit_charging || state.main_menu.quit_confirm { AMBER } else { RED },
            Some(0.95),
            AMBER,
            Some(exit_tip.as_ref()),
        );
        if exit_g.long_pressed {
            state.main_menu.quit_confirm = false;
            push_click(actions);
            actions.push(UiAction::DisconnectInstance);
        } else if exit_g.clicked {
            if state.main_menu.quit_confirm {
                state.main_menu.quit_confirm = false;
                push_click(actions);
                actions.push(UiAction::QuitApplication);
            } else {
                state.main_menu.quit_confirm = true;
                actions.push(UiAction::PlayUiSound {
                    sound: String::from("Select"),
                });
            }
        }
    })
    .w_frac(1.0)
    .align_center()
    .px(12.0)
    .pb(0.0)
    .gap(4.0)
    .prev_rect();
    if let Some(r) = dock_rect {
        state.main_menu.spotlight_rects.insert("mm_dock", r);
    }
}

fn modal_info_row(ui: &mut UiContext, label: &str, value: &str, value_col: Color) {
    crate::widgets::info_stat_row(ui, label, value, value_col, 10.0);
}

fn render_game_instance_info_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.overlay(|ui| {
        ui.zstack(|ui| {
            if crate::theme::modal_scrim(ui, "mm_info_modal_scrim_fx", "mm_info_modal_scrim") {
                push_click(actions);
                state.main_menu.info_modal_open = false;
            }

            ui.col(|ui| {
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            ui.txt(crate::i18n::t("mm.game_info").as_ref())
                                .sz(crate::theme::fs(15.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            if ui
                                .btn_with("mm_info_modal_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .p(5.0)
                                .bg(Color::TRANSPARENT)
                                .hover_bg(Color::rgba(239, 68, 68, 80))
                                .bevel_rounded(4.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                state.main_menu.info_modal_open = false;
                            }
                        })
                        .align_center()
                        .gap(8.0);

                        let fps_col = if state.host.fps >= 60 {
                            EMERALD
                        } else if state.host.fps >= 36 {
                            AMBER
                        } else {
                            RED
                        };
                        let fps_v = format!("{} FPS", state.host.fps.max(0));
                        let ping_v = format!("{} ms", state.host.game_ping.max(0));
                        let vc_v = format!("{} ms", state.host.voice_ping.max(0));
                        let ppl_v = format!("{}", state.host.instance_players.max(1));

                        modal_info_row(ui, crate::i18n::t("mm.frame_rate").as_ref(), &fps_v, fps_col);
                        modal_info_row(ui, crate::i18n::t("mm.game_ping").as_ref(), &ping_v, TEXT_PRIMARY);
                        modal_info_row(ui, crate::i18n::t("mm.voice_ping").as_ref(), &vc_v, TEXT_PRIMARY);
                        modal_info_row(
                            ui,
                            crate::i18n::t("mm.rig_build").as_ref(),
                            if state.host.is_vr { "PC VR" } else { "PC Desktop" },
                            accent,
                        );
                        if !state.host.cvr_version.is_empty() {
                            let ver = if state.host.cvr_branch.is_empty() {
                                state.host.cvr_version.clone()
                            } else {
                                format!("{} ({})", state.host.cvr_version, state.host.cvr_branch)
                            };
                            modal_info_row(ui, "Version", &ver, TEXT_MUTED);
                        }
                        if !state.host.gs_version.is_empty() {
                            modal_info_row(ui, "Game Server (GS2)", &state.host.gs_version, TEXT_MUTED);
                        }
                        modal_info_row(
                            ui,
                            "World",
                            if state.host.world_name.is_empty() {
                                "Local World"
                            } else {
                                &state.host.world_name
                            },
                            TEXT_PRIMARY,
                        );
                        modal_info_row(
                            ui,
                            crate::i18n::t("mm.instance").as_ref(),
                            if state.host.instance_name.is_empty() {
                                "Local Instance"
                            } else {
                                &state.host.instance_name
                            },
                            TEXT_PRIMARY,
                        );
                        if !state.host.instance_owner.is_empty() {
                            modal_info_row(ui, "Instance Owner", &state.host.instance_owner, TEXT_PRIMARY);
                        }
                        modal_info_row(
                            ui,
                            "Privacy",
                            if state.host.instance_privacy.is_empty() {
                                "Unknown"
                            } else if state.host.instance_locked {
                                "Locked"
                            } else {
                                &state.host.instance_privacy
                            },
                            if state.host.instance_locked { AMBER } else { accent },
                        );
                        modal_info_row(ui, "Players in Instance", &ppl_v, EMERALD);
                        if state.host.instance_max_props > 0 {
                            let props_v = format!("{} / user", state.host.instance_max_props);
                            modal_info_row(ui, "Prop Limit", &props_v, TEXT_MUTED);
                        }
                        if state.host.instance_uptime_mins >= 0 {
                            let hrs = state.host.instance_uptime_mins / 60;
                            let mins = state.host.instance_uptime_mins % 60;
                            let up_v = if hrs > 0 {
                                format!("{hrs}h {mins}m")
                            } else {
                                format!("{mins}m")
                            };
                            modal_info_row(ui, "Instance Uptime", &up_v, TEXT_MUTED);
                        }

                        if ui
                            .btn_with("mm_modal_open_inst", |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icons::INSTANCE, 14.0).fg(accent);
                                    ui.txt("Open Instance Roster")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY);
                                })
                                .center()
                                .grow(1.0)
                                .gap(6.0);
                            })
                            .mt(6.0)
                            .py(7.0)
                            .bg(tint_alpha(accent, 45))
                            .hover_bg(tint_alpha(accent, 78))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.info_modal_open = false;
                            push_nav_history(state);
                            state.main_menu.active_tab = String::from("worlds");
                            close_all_detail_overlays(actions);
                            actions.push(UiAction::ContentLoadInstanceDetail {
                                instance_id: String::from("__current__"),
                            });
                        }
                    })
                    .w(420.0)
                    .p(16.0)
                    .gap(6.5)
                    .bg(Color::rgba(15, 19, 28, 248))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 190));
                let _ = card.hovered();
            })
            .center()
            .w_frac(1.0)
            .h_frac(1.0);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .grow(1.0);
}
