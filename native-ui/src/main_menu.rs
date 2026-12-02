use lumenic::{App, Color, ImageFit, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, MainNavEntry, UiAction};
use crate::theme::{
    push_click, resolve_player_accent, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg,
    EMERALD, RED, SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, TILE_DISABLED_BG, tile_idle_bg,
    tile_idle_hover,
};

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
                icons::icon(ui, icon_path, 20.0).fg(icon_col);
                ui.txt(label)
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .align(TextAlign::Center)
                    .fg(title_col)
                    .wrap()
                    .w_frac(1.0);
            })
            .center()
            .gap(4.0)
            .grow(1.0);
        })
        .grow(1.0)
        .h_frac(1.0)
        .min_h(crate::theme::text_box(64.0))
        .p(6.0)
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
    accent: Color,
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
        .bd(1.2, tint_alpha(accent, 195))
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
                // =============================================================
                // 1. MAIN CONTENT AREA (HOME DASHBOARD OR PAGE PLACEHOLDER)
                // =============================================================
                let active_tab = state.main_menu.active_tab.clone();
                let active_mm_ext_page = state.extensions.mm_active_page.take();
                if let Some(ref ext_page) = active_mm_ext_page {
                    crate::ext_view::render_ext_page(ui, state, "main", ext_page, accent, actions);
                } else {
                match active_tab.as_str() {
                    "home" => {
                        crate::ext_view::render_slot_only(ui, state, "main", "mm.home.banner", accent, actions);
                        render_home_dashboard(ui, state, accent, actions);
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
                    "currentInstance" => {
                        if state.host.content.instance_detail.is_some() {
                            crate::content_browser::render_content_browser(
                                ui, state, "worlds", accent, actions,
                            );
                        } else {
                            actions.push(UiAction::ContentLoadInstanceDetail {
                                instance_id: String::from("__current__"),
                            });
                            crate::content_browser::render_content_browser(
                                ui, state, "worlds", accent, actions,
                            );
                        }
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
                        render_home_dashboard(ui, state, accent, actions);
                    }
                }
                }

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
                                    .bd(1.0, if is_active { tint_alpha(accent, 195) } else { border_subtle() })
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

                // =============================================================
                // 2. PETITE BOTTOM NAVIGATION DOCK
                // =============================================================
                render_bottom_dock(ui, state, accent, actions);
            })
            .w_frac(1.0)
            .h_frac(1.0)
            .p(14.0)
            .gap(10.0);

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

fn render_home_dashboard(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.row(|ui| {
        // =====================================================================
        // LEFT COLUMN: PROFILE + COMPACT GAME/INSTANCE INFO + SIDE LEAFLET
        // =====================================================================
        ui.col(|ui| {
            // --- 1. PROFILE HERO CARD ---
            ui.col(|ui| {
                // Clickable top identity banner -> opens local user's native Profile Overview
                if ui
                    .btn_with("mm_btn_local_profile_hero", |ui| {
                        ui.row(|ui| {
                            let pfp_key = if state.host.local_pfp_key.is_empty() {
                                "local_pfp"
                            } else {
                                &state.host.local_pfp_key
                            };
                            if let Some(tex) = state.main_textures.get(pfp_key) {
                                ui.img(tex)
                                    .w(56.0)
                                    .h(56.0)
                                    .fit(ImageFit::Cover)
                                    .hexagon_pointy()
                                    .r(3.5)
                                    .bd(2.0, accent);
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
                                        .sz(crate::theme::fs(20.0))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(accent);
                                })
                                .center()
                                .w(56.0)
                                .h(56.0)
                                .bg(tint_alpha(accent, 36))
                                .bd(2.0, accent)
                                .hexagon_pointy()
                                .r(3.5);
                            }

                            ui.col(|ui| {
                                ui.row(|ui| {
                                    let user = if state.host.username.is_empty() {
                                        "Player"
                                    } else {
                                        &state.host.username
                                    };
                                    ui.txt(user)
                                        .sz(crate::theme::fs(15.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis()
                                        .grow(1.0);

                                    if crate::theme::is_special_rank(&state.host.user_rank) {
                                        ui.row(|ui| {
                                            ui.txt(&state.host.user_rank)
                                                .sz(crate::theme::fs(9.5))
                                                .semibold()
                                                .fg(TEXT_PRIMARY);
                                        })
                                        .px(6.5)
                                        .py(1.5)
                                        .bg(tint_alpha(accent, 42))
                                        .bd(1.0, tint_alpha(accent, 145))
                                        .bevel_rounded(4.5, 1.2);
                                    }
                                })
                                .align_center()
                                .gap(6.0);

                                // Featured Badge row with badge thumbnail or star icon
                                ui.row(|ui| {
                                    if !state.host.featured_badge_image_key.is_empty() {
                                        if let Some(btex) = state
                                            .main_textures
                                            .get(&state.host.featured_badge_image_key)
                                        {
                                            ui.img(btex)
                                                .w(14.0)
                                                .h(14.0)
                                                .fit(ImageFit::Contain)
                                                .r(2.5);
                                        } else {
                                            icons::icon(ui, icons::STAR, 12.0).fg(accent);
                                        }
                                    } else {
                                        icons::icon(ui, icons::STAR, 12.0).fg(accent);
                                    }
                                    let badge_line = if state.host.featured_badge.is_empty() {
                                        "No Featured Badge"
                                    } else {
                                        &state.host.featured_badge
                                    };
                                    ui.txt(badge_line)
                                        .sz(crate::theme::fs(10.5))
                                        .semibold()
                                        .fg(TEXT_MUTED)
                                        .ellipsis()
                                        .grow(1.0);
                                })
                                .align_center()
                                .gap(5.0);

                                // Featured Group row with group thumbnail or players icon
                                ui.row(|ui| {
                                    if !state.host.featured_group_image_key.is_empty() {
                                        if let Some(gtex) = state
                                            .main_textures
                                            .get(&state.host.featured_group_image_key)
                                        {
                                            ui.img(gtex)
                                                .w(14.0)
                                                .h(14.0)
                                                .fit(ImageFit::Cover)
                                                .r(2.5);
                                        } else {
                                            icons::icon(ui, icons::PLAYERS, 12.0).fg(TEXT_DIM);
                                        }
                                    } else {
                                        icons::icon(ui, icons::PLAYERS, 12.0).fg(TEXT_DIM);
                                    }
                                    let grp_line = if state.host.featured_group.is_empty() {
                                        "No Featured Group"
                                    } else {
                                        &state.host.featured_group
                                    };
                                    ui.txt(grp_line)
                                        .sz(crate::theme::fs(10.0))
                                        .fg(TEXT_DIM)
                                        .ellipsis()
                                        .grow(1.0);
                                })
                                .align_center()
                                .gap(5.0);
                            })
                            .gap(3.0)
                            .grow(1.0);
                        })
                        .align_center()
                        .gap(10.0)
                        .grow(1.0);
                    })
                    .p(6.0)
                    .bg(card_inner_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(7.5, 1.5)
                    .clicked()
                {
                    push_click(actions);
                    if !state.host.user_id.is_empty() {
                        push_nav_history(state);
                        state.main_menu.user_detail_tab = 0;
                        state.main_menu.active_tab = String::from("friends");
                        close_all_detail_overlays(actions);
                        actions.push(UiAction::SocialLoadUserDetail {
                            user_id: state.host.user_id.clone(),
                        });
                    }
                }

                // Native Profile / Badges / Groups quick-nav pills
                ui.row(|ui| {
                    for (tab_idx, btn_id, lbl_key) in [
                        (0usize, "mm_btn_my_profile", "mm.profile"),
                        (1usize, "mm_btn_badges", "common.badges"),
                        (2usize, "mm_btn_groups", "dock.groups"),
                    ] {
                        let lbl = crate::i18n::t(lbl_key);
                        if ui
                            .btn_with(btn_id, |ui| {
                                ui.txt(lbl.as_ref())
                                    .sz(crate::theme::fs(10.5).min(13.5))
                                    .semibold()
                                    .align(TextAlign::Center)
                                    .fg(TEXT_PRIMARY)
                                    .ellipsis()
                                    .grow(1.0);
                            })
                            .grow(1.0)
                            .px(4.0)
                            .py(5.5)
                            .bg(tile_idle_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            if !state.host.user_id.is_empty() {
                                push_nav_history(state);
                                state.main_menu.user_detail_tab = tab_idx;
                                state.main_menu.active_tab = String::from("friends");
                                close_all_detail_overlays(actions);
                                actions.push(UiAction::SocialLoadUserDetail {
                                    user_id: state.host.user_id.clone(),
                                });
                            }
                        }
                    }
                })
                .gap(5.0);
            })
            .p(9.0)
            .gap(7.0)
            .bg(card_bg())
            .bd(1.0, tint_alpha(accent, 105))
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);

            // --- 2. REDESIGNED GAME INFO / INSTANCE INFO TELEMETRY CARD ---
            ui.col(|ui| {
                // Segmented header pill bar + Expand Details button
                ui.row(|ui| {
                    for (idx, ic, lbl_key) in [
                        (0usize, icons::SLIDERS, "mm.game_info"),
                        (1usize, icons::INSTANCE, "mm.instance"),
                    ] {
                        let lbl = crate::i18n::t(lbl_key);
                        let active = state.main_menu.info_tab == idx;
                        let id = format!("mm_info_tab_{idx}");
                        if ui
                            .btn_with(&id, |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, ic, 11.5)
                                        .fg(if active { accent } else { TEXT_DIM });
                                    ui.txt(lbl.as_ref())
                                        .sz(crate::theme::fs(10.5).min(13.5))
                                        .semibold()
                                        .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                        .ellipsis();
                                })
                                .center()
                                .gap(3.0)
                                .grow(1.0);
                            })
                            .grow(1.0)
                            .px(4.0)
                            .py(4.5)
                            .bg(if active {
                                tint_alpha(accent, 45)
                            } else {
                                card_inner_bg()
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(
                                1.0,
                                if active {
                                    tint_alpha(accent, 185)
                                } else {
                                    border_subtle()
                                },
                            )
                            .bevel_rounded(5.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.info_tab = idx;
                        }
                    }

                    if ui
                        .btn_with("mm_btn_expand_info_icon", |ui| {
                            icons::icon(ui, icons::INFO, 13.0).fg(TEXT_MUTED);
                        })
                        .px(7.0)
                        .py(4.5)
                        .bg(card_inner_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        state.main_menu.info_modal_open = true;
                    }
                })
                .align_center()
                .gap(5.0);

                if state.main_menu.info_tab == 0 {
                    // 2x2 Live Telemetry Grid
                    let fps_val = state.host.fps.max(0);
                    let fps_col = if fps_val >= 60 {
                        EMERALD
                    } else if fps_val >= 36 {
                        AMBER
                    } else {
                        RED
                    };
                    let g_ping = state.host.game_ping.max(0);
                    let v_ping = state.host.voice_ping.max(0);
                    let mode_txt = if state.host.is_vr { "VR Mode" } else { "Desktop" };

                    ui.row(|ui| {
                        // Tile 1: Frame Rate
                        ui.col(|ui| {
                            let lbl = crate::i18n::t("mm.frame_rate");
                            ui.txt(lbl.as_ref()).sz(crate::theme::fs(8.5)).bold().fg(TEXT_DIM);
                            ui.txt(&format!("{fps_val} FPS"))
                                .sz(crate::theme::fs(12.5))
                                .bold()
                                .fg(fps_col);
                        })
                        .grow(1.0)
                        .px(8.0)
                        .py(5.0)
                        .gap(1.5)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.2);

                        // Tile 2: Game Ping
                        ui.col(|ui| {
                            let lbl = crate::i18n::t("mm.game_ping");
                            ui.txt(lbl.as_ref()).sz(crate::theme::fs(8.5)).bold().fg(TEXT_DIM);
                            ui.txt(&format!("{g_ping} ms"))
                                .sz(crate::theme::fs(12.5))
                                .bold()
                                .fg(TEXT_PRIMARY);
                        })
                        .grow(1.0)
                        .px(8.0)
                        .py(5.0)
                        .gap(1.5)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.2);
                    })
                    .gap(5.0);

                    ui.row(|ui| {
                        // Tile 3: Voice Ping
                        ui.col(|ui| {
                            let lbl = crate::i18n::t("mm.voice_ping");
                            ui.txt(lbl.as_ref()).sz(crate::theme::fs(8.5)).bold().fg(TEXT_DIM);
                            ui.txt(&format!("{v_ping} ms"))
                                .sz(crate::theme::fs(12.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        })
                        .grow(1.0)
                        .px(8.0)
                        .py(5.0)
                        .gap(1.5)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.2);

                        // Tile 4: Rig / Build
                        ui.col(|ui| {
                            let lbl = crate::i18n::t("mm.rig_build");
                            ui.txt(lbl.as_ref()).sz(crate::theme::fs(8.5)).bold().fg(TEXT_DIM);
                            ui.txt(mode_txt)
                                .sz(crate::theme::fs(11.5))
                                .semibold()
                                .fg(accent)
                                .ellipsis();
                        })
                        .grow(1.0)
                        .px(8.0)
                        .py(5.0)
                        .gap(1.5)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.2);
                    })
                    .gap(5.0);
                } else {
                    // Instance Info compact card + Roster shortcut
                    let world = if state.host.world_name.is_empty() {
                        "Local World"
                    } else {
                        &state.host.world_name
                    };
                    let inst = if state.host.instance_name.is_empty() {
                        "Offline / Local Instance"
                    } else {
                        &state.host.instance_name
                    };
                    let priv_txt = if state.host.instance_privacy.is_empty() {
                        "Local"
                    } else {
                        &state.host.instance_privacy
                    };
                    let pl_cnt = state.host.instance_players.max(1);

                    if ui
                        .btn_with("mm_btn_inst_card_open", |ui| {
                            ui.col(|ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icons::WORLD, 13.5).fg(accent);
                                    ui.txt(world)
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis()
                                        .grow(1.0);
                                    ui.txt(&format!("{pl_cnt} ppl"))
                                        .sz(crate::theme::fs(10.0))
                                        .bold()
                                        .fg(EMERALD)
                                        .bg(tint_alpha(EMERALD, 30))
                                        .px(5.5)
                                        .py(1.5)
                                        .bevel_rounded(4.0, 1.2);
                                })
                                .align_center()
                                .gap(5.0);

                                ui.row(|ui| {
                                    ui.txt(inst)
                                        .sz(crate::theme::fs(10.0))
                                        .fg(TEXT_MUTED)
                                        .ellipsis()
                                        .grow(1.0);
                                    ui.txt(priv_txt)
                                        .sz(crate::theme::fs(9.5))
                                        .fg(accent)
                                        .bg(tint_alpha(accent, 26))
                                        .px(5.0)
                                        .py(1.0)
                                        .bevel_rounded(3.5, 1.1);
                                })
                                .align_center()
                                .gap(5.0);
                            })
                            .gap(4.0)
                            .grow(1.0);
                        })
                        .p(7.5)
                        .bg(card_inner_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        push_nav_history(state);
                        state.main_menu.active_tab = String::from("worlds");
                        close_all_detail_overlays(actions);
                        actions.push(UiAction::ContentLoadInstanceDetail {
                            instance_id: String::from("__current__"),
                        });
                    }
                }
            })
            .p(9.0)
            .gap(5.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);

            // --- 3. TABBED SIDE LEAFLET: ONLINE FRIENDS | ACTIVE WORLDS ---
            ui.col(|ui| {
                ui.row(|ui| {
                    let f_cnt = state.host.online_friends.len().to_string();
                    let w_cnt = state.host.active_worlds.len().to_string();
                    let f_lbl = crate::i18n::tf("mm.friends_count", &[("count", &f_cnt)]);
                    let w_lbl = crate::i18n::tf("mm.worlds_count", &[("count", &w_cnt)]);
                    for (idx, lbl) in [(0usize, f_lbl), (1usize, w_lbl)] {
                        let active = state.main_menu.leaflet_tab == idx;
                        let id = format!("mm_leaflet_tab_{idx}");
                        if ui
                            .btn_with(&id, |ui| {
                                ui.txt(&lbl)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .align(TextAlign::Center)
                                    .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                    .grow(1.0);
                            })
                            .grow(1.0)
                            .py(5.0)
                            .bg(if active {
                                tint_alpha(accent, 45)
                            } else {
                                Color::TRANSPARENT
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(
                                1.0,
                                if active {
                                    tint_alpha(accent, 185)
                                } else {
                                    border_subtle()
                                },
                            )
                            .bevel_rounded(5.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.leaflet_tab = idx;
                        }
                    }
                })
                .gap(5.0);

                ui.scroll("mm_leaflet_scroll", |ui| {
                    if state.main_menu.leaflet_tab == 0 {
                        if state.host.online_friends.is_empty() {
                            ui.col(|ui| {
                                icons::icon(ui, icons::PLAYERS, 22.0)
                                    .fg(Color::rgba(148, 163, 184, 70));
                                ui.txt("No friends online")
                                    .sz(crate::theme::fs(11.5))
                                    .semibold()
                                    .fg(TEXT_MUTED);
                            })
                            .center()
                            .py(28.0)
                            .gap(5.0);
                        } else {
                            let mut open_friend_id: Option<String> = None;
                            for fr in &state.host.online_friends {
                                let btn_id = format!("mm_fr_{}", fr.id);
                                if ui
                                    .btn_with(&btn_id, |ui| {
                                        ui.row(|ui| {
                                            ui.txt("")
                                                .w(7.0)
                                                .h(7.0)
                                                .bg(EMERALD)
                                                .circle();
                                            ui.col(|ui| {
                                                ui.txt(&fr.name)
                                                    .sz(crate::theme::fs(11.5))
                                                    .semibold()
                                                    .fg(TEXT_PRIMARY)
                                                    .ellipsis();
                                                let loc = if fr.world_name.is_empty() {
                                                    if fr.status.is_empty() {
                                                        "Online"
                                                    } else {
                                                        &fr.status
                                                    }
                                                } else {
                                                    &fr.world_name
                                                };
                                                ui.txt(loc).sz(crate::theme::fs(10.0)).fg(TEXT_MUTED).ellipsis();
                                            })
                                            .gap(1.0)
                                            .grow(1.0);
                                        })
                                        .align_center()
                                        .gap(7.0)
                                        .grow(1.0);
                                    })
                                    .px(8.0)
                                    .py(6.0)
                                    .bg(card_inner_bg())
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, border_subtle())
                                    .bevel_rounded(6.0, 1.3)
                                    .clicked()
                                {
                                    open_friend_id = Some(fr.id.clone());
                                }
                            }
                            if let Some(uid) = open_friend_id {
                                push_click(actions);
                                push_nav_history(state);
                                state.main_menu.user_detail_tab = 0;
                                state.main_menu.active_tab = String::from("friends");
                                close_all_detail_overlays(actions);
                                actions.push(UiAction::SocialLoadUserDetail { user_id: uid });
                            }
                        }
                    } else if state.host.active_worlds.is_empty() {
                        ui.col(|ui| {
                            icons::icon(ui, icons::WORLD, 22.0)
                                .fg(Color::rgba(148, 163, 184, 70));
                            ui.txt("No active worlds loaded")
                                .sz(crate::theme::fs(11.5))
                                .semibold()
                                .fg(TEXT_MUTED);
                        })
                        .center()
                        .py(28.0)
                        .gap(5.0);
                    } else {
                        let mut open_world_id: Option<String> = None;
                        for w in &state.host.active_worlds {
                            let btn_id = format!("mm_aw_{}", w.id);
                            if ui
                                .btn_with(&btn_id, |ui| {
                                    ui.row(|ui| {
                                        ui.col(|ui| {
                                            ui.txt(&w.name)
                                                .sz(crate::theme::fs(11.5))
                                                .semibold()
                                                .fg(TEXT_PRIMARY)
                                                .ellipsis();
                                            let reg = if w.region.is_empty() {
                                                "Active Instance"
                                            } else {
                                                &w.region
                                            };
                                            ui.txt(reg).sz(crate::theme::fs(10.0)).fg(TEXT_MUTED).ellipsis();
                                        })
                                        .gap(1.0)
                                        .grow(1.0);

                                        let cnt = format!("{}", w.player_count.max(0));
                                        ui.txt(&cnt)
                                            .sz(crate::theme::fs(10.5))
                                            .bold()
                                            .fg(accent)
                                            .bg(tint_alpha(accent, 30))
                                            .px(6.0)
                                            .py(2.0)
                                            .bevel_rounded(4.0, 1.3);
                                    })
                                    .align_center()
                                    .gap(6.0)
                                    .grow(1.0);
                                })
                                .px(8.0)
                                .py(6.0)
                                .bg(card_inner_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.0, 1.3)
                                .clicked()
                            {
                                open_world_id = Some(w.id.clone());
                            }
                        }
                        if let Some(wid) = open_world_id {
                            push_click(actions);
                            push_nav_history(state);
                            state.main_menu.active_tab = String::from("worlds");
                            close_all_detail_overlays(actions);
                            actions.push(UiAction::ContentLoadDetail {
                                kind: String::from("world"),
                                id: wid,
                            });
                        }
                    }
                })
                .grow(1.0)
                .gap(5.0)
                .no_scrollbar();
            })
            .grow(1.0)
            .p(9.0)
            .gap(7.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .w(crate::theme::text_box(268.0).min(308.0))
        .h_frac(1.0)
        .gap(9.0);

        // =====================================================================
        // CENTER COLUMN: GLOBAL SEARCH BAR + ACTIVITY FEED + QUICK ACTION STRIP
        // =====================================================================
        ui.col(|ui| {
            // --- GLOBAL SEARCH BAR (WIDE & CLEAR AT TOP OF CENTER COLUMN) ---
            let search_bar_rect = ui.row(|ui| {
                icons::icon(ui, icons::SEARCH, 16.0).fg(accent);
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
                    .px(12.0)
                    .py(6.0)
                    .bg(tint_alpha(accent, 48))
                    .hover_bg(tint_alpha(accent, 82))
                    .bd(1.0, tint_alpha(accent, 165))
                    .bevel_rounded(6.0, 1.3)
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
            .px(10.0)
            .py(7.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.0, 2.0)
            .shadow(14.0, SHADOW_CARD)
            .prev_rect();
            if let Some(r) = search_bar_rect {
                state.main_menu.spotlight_rects.insert("mm_search_bar", r);
            }

            // --- ACTIVITY FEED CARD ---
            ui.col(|ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::BELL, 14.0).fg(accent);
                    let af_lbl = crate::i18n::t("mm.activity_feed");
                    ui.txt(af_lbl.as_ref())
                        .sz(crate::theme::fs(12.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                })
                .align_center()
                .gap(6.0);

                if state.host.activity_feed.is_empty() && state.host.notifications.is_empty() {
                    ui.col(|ui| {
                        icons::icon(ui, icons::BELL, 28.0)
                            .fg(Color::rgba(148, 163, 184, 65));
                        let no_act = crate::i18n::t("mm.no_recent_activity");
                        ui.txt(no_act.as_ref())
                            .sz(crate::theme::fs(12.5))
                            .semibold()
                            .fg(TEXT_MUTED);
                        let hint = crate::i18n::t("mm.activity_feed_hint");
                        ui.txt(hint.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_DIM);
                    })
                    .center()
                    .grow(1.0)
                    .gap(5.0);
                } else {
                    ui.scroll("mm_activity_scroll", |ui| {
                        for notif in &state.host.notifications {
                            ui.row(|ui| {
                                ui.col(|ui| {
                                    ui.txt(&notif.title)
                                        .sz(crate::theme::fs(12.0))
                                        .semibold()
                                        .fg(TEXT_PRIMARY);
                                    if !notif.body.is_empty() {
                                        ui.txt(&notif.body).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED).wrap();
                                    }
                                })
                                .gap(2.0)
                                .grow(1.0);

                                if !notif.buttons.is_empty() {
                                    ui.row(|ui| {
                                        for btn in &notif.buttons {
                                            let btn_id = format!("mm_nbtn_{}", btn.id);
                                            if ui
                                                .btn_with(&btn_id, |ui| {
                                                    ui.txt(&btn.text)
                                                        .sz(crate::theme::fs(10.5))
                                                        .semibold()
                                                        .fg(TEXT_PRIMARY);
                                                })
                                                .px(9.0)
                                                .py(5.0)
                                                .bg(if btn.is_accept {
                                                    tint_alpha(EMERALD, 55)
                                                } else if btn.is_decline {
                                                    tint_alpha(RED, 55)
                                                } else {
                                                    tile_idle_bg()
                                                })
                                                .hover_bg(tint_alpha(accent, 80))
                                                .bd(1.0, border_subtle())
                                                .bevel_rounded(5.0, 1.3)
                                                .clicked()
                                            {
                                                push_click(actions);
                                                actions.push(UiAction::NotificationButtonClick {
                                                    button_id: btn.id.clone(),
                                                });
                                            }
                                        }
                                    })
                                    .align_center()
                                    .gap(5.0);
                                }
                            })
                            .align_center()
                            .p(9.0)
                            .gap(8.0)
                            .bg(card_inner_bg())
                            .bd(1.0, tint_alpha(accent, 80))
                            .bevel_rounded(7.0, 1.3);
                        }

                        for item in &state.host.activity_feed {
                            ui.row(|ui| {
                                ui.col(|ui| {
                                    ui.txt(&item.title).sz(crate::theme::fs(12.0)).semibold().fg(TEXT_PRIMARY);
                                    if !item.detail.is_empty() {
                                        ui.txt(&item.detail).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED).wrap();
                                    }
                                })
                                .gap(2.0)
                                .grow(1.0);

                                if !item.time_text.is_empty() {
                                    ui.txt(&item.time_text).sz(crate::theme::fs(10.0)).fg(TEXT_DIM);
                                }
                            })
                            .align_center()
                            .p(9.0)
                            .gap(8.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(7.0, 1.3);
                        }
                    })
                    .grow(1.0)
                    .gap(6.0)
                    .no_scrollbar();
                }
            })
            .grow(1.0)
            .p(11.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);

            // --- QUICK ACTION BAR BELOW ACTIVITY FEED (WITH SPLIT PROP BUTTON) ---
            ui.row(|ui| {
                // 1. Current Instance (click: open detail, hold: reload instance)
                let inst_charging = state.main_gestures.is_charging("mm_act_instance");
                let inst_resp = ui
                    .btn_with("mm_act_instance", |ui| {
                        ui.col(|ui| {
                            icons::icon(ui, icons::COMPASS, 20.0)
                                .fg(if inst_charging { AMBER } else { accent });
                            let ci_lbl = if inst_charging {
                                crate::i18n::t("mm.reloading_instance")
                            } else {
                                crate::i18n::t("mm.current_instance")
                            };
                            ui.txt(ci_lbl.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(TEXT_PRIMARY);
                        })
                        .center()
                        .gap(5.0)
                        .grow(1.0);
                    })
                    .grow(1.0)
                    .h_frac(1.0)
                    .p(7.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(8.0, 1.3);
                let inst_hovered = inst_resp.hovered();
                let inst_clicked = inst_resp.clicked();
                let inst_double_clicked = inst_resp.double_clicked();
                let inst_rect = inst_resp.prev_rect();
                if inst_hovered {
                    state.main_menu.hovered_tooltip =
                        crate::i18n::t("mm.current_instance_tip").into_owned();
                }
                let inst_g = crate::widgets::eval_button_gestures(
                    &mut state.main_gestures,
                    "mm_act_instance",
                    true,
                    inst_hovered,
                    inst_clicked,
                    inst_double_clicked,
                    false,
                    Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                );
                if inst_g.hold_progress > 0.0 {
                    crate::widgets::render_long_press_fill(
                        ui,
                        inst_rect,
                        inst_g.hold_progress,
                        AMBER,
                    );
                }
                if inst_g.long_pressed {
                    push_click(actions);
                    actions.push(UiAction::ContentJoinInstance {
                        instance_id: String::from("__current__"),
                    });
                } else if inst_g.clicked {
                    push_click(actions);
                    push_nav_history(state);
                    state.main_menu.active_tab = String::from("worlds");
                    close_all_detail_overlays(actions);
                    actions.push(UiAction::ContentLoadInstanceDetail {
                        instance_id: String::from("__current__"),
                    });
                }

                // 2. Split Clear Button: Top = Remove All Avatars | Bottom = Remove All Props (hold to trigger)
                ui.col(|ui| {
                    for (btn_id, icon, idle_lbl, hold_lbl, icon_col, hover_col, bd_col, tip, action) in [
                        (
                            "mm_act_rm_avatars",
                            icons::AVATAR,
                            "Remove All Avatars",
                            "Holding: Clear Avatars...",
                            Color::rgb(203, 213, 225),
                            tint_alpha(AMBER, 50),
                            border_subtle(),
                            "Hold to clear all network player avatars",
                            UiAction::RemoveAllAvatars,
                        ),
                        (
                            "mm_act_rm_all_props",
                            icons::TRASH,
                            "Remove All Props",
                            "Holding: Clear Props...",
                            RED,
                            tint_alpha(RED, 55),
                            tint_alpha(RED, 95),
                            "Hold to remove all props in the world",
                            UiAction::RemoveAllProps,
                        ),
                    ] {
                        let charging = state.main_gestures.is_charging(btn_id);
                        let done_lbl = state.main_gestures.feedback_label(btn_id);
                        let resp = ui
                            .btn_with(btn_id, |ui| {
                                ui.row(|ui| {
                                    icons::icon(
                                        ui,
                                        if done_lbl.is_some() { icons::CHECK } else { icon },
                                        14.0,
                                    )
                                    .fg(if done_lbl.is_some() {
                                        EMERALD
                                    } else if charging {
                                        RED
                                    } else {
                                        icon_col
                                    });
                                    ui.txt(if let Some(done) = done_lbl {
                                        done
                                    } else if charging {
                                        hold_lbl
                                    } else {
                                        idle_lbl
                                    })
                                    .sz(crate::theme::fs(10.5).min(13.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY)
                                    .ellipsis();
                                })
                                .center()
                                .gap(5.0)
                                .grow(1.0);
                            })
                            .grow(1.0)
                            .w_frac(1.0)
                            .px(6.0)
                            .py(4.0)
                            .bg(if done_lbl.is_some() {
                                tint_alpha(EMERALD, 42)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(hover_col)
                            .bd(
                                1.0,
                                if done_lbl.is_some() {
                                    tint_alpha(EMERALD, 180)
                                } else {
                                    bd_col
                                },
                            )
                            .bevel_rounded(6.0, 1.3);

                        let hovered = resp.hovered();
                        let clicked = resp.clicked();
                        let double_clicked = resp.double_clicked();
                        let prev_rect = resp.prev_rect();
                        if hovered {
                            state.main_menu.hovered_tooltip = String::from(tip);
                        }
                        let g = crate::widgets::eval_button_gestures(
                            &mut state.main_gestures,
                            btn_id,
                            true,
                            hovered,
                            clicked,
                            double_clicked,
                            false,
                            Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                        );
                        if g.hold_progress > 0.0 {
                            crate::widgets::render_long_press_fill(ui, prev_rect, g.hold_progress, RED);
                        }
                        if g.long_pressed {
                            push_click(actions);
                            state.main_gestures.set_feedback(btn_id, "Cleared!", 1.5);
                            actions.push(action);
                        }
                    }
                })
                .grow(1.15)
                .h_frac(1.0)
                .gap(5.0);

                // 3. Split Prop Button: Top = Delete My Props | Bottom = Delete Mode
                ui.col(|ui| {
                    if ui
                        .btn_with("mm_act_rm_my_props", |ui| {
                            ui.row(|ui| {
                                icons::icon(ui, icons::CUBE, 14.0).fg(accent);
                                let dmp_lbl = crate::i18n::t("mm.delete_my_props");
                                ui.txt(dmp_lbl.as_ref())
                                    .sz(crate::theme::fs(10.5).min(13.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY)
                                    .ellipsis();
                            })
                            .center()
                            .gap(5.0)
                            .grow(1.0);
                        })
                        .grow(1.0)
                        .w_frac(1.0)
                        .px(6.0)
                        .py(4.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::RemoveMyProps);
                    }

                    let del_active = state.host.prop_delete_mode;
                    let del_col = if del_active { RED } else { AMBER };
                    if ui
                        .btn_with("mm_act_prop_del_mode", |ui| {
                            ui.row(|ui| {
                                icons::icon(ui, icons::TRASH, 14.0).fg(del_col);
                                let dm_lbl = if del_active {
                                    crate::i18n::t("mm.exit_delete_mode")
                                } else {
                                    crate::i18n::t("mm.prop_delete_mode")
                                };
                                ui.txt(dm_lbl.as_ref())
                                .sz(crate::theme::fs(10.5).min(13.0))
                                .semibold()
                                .fg(TEXT_PRIMARY)
                                .ellipsis();
                            })
                            .center()
                            .gap(5.0)
                            .grow(1.0);
                        })
                        .grow(1.0)
                        .w_frac(1.0)
                        .px(6.0)
                        .py(4.0)
                        .bg(if del_active {
                            tint_alpha(RED, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(tint_alpha(del_col, if del_active { 78 } else { 55 }))
                        .bd(
                            if del_active { 1.5 } else { 1.0 },
                            tint_alpha(del_col, if del_active { 205 } else { 90 }),
                        )
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::TogglePropDeleteMode);
                    }
                })
                .grow(1.15)
                .h_frac(1.0)
                .gap(5.0);

                // 4. Recalibrate
                if ui
                    .btn_with("mm_act_recalibrate", |ui| {
                        ui.col(|ui| {
                            icons::icon(ui, icons::FBT, 20.0).fg(Color::rgb(203, 213, 225));
                            let rec_lbl = crate::i18n::t("mm.recalibrate");
                            ui.txt(rec_lbl.as_ref())
                                .sz(crate::theme::fs(11.0).min(14.0))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(TEXT_PRIMARY)
                                .ellipsis();
                        })
                        .center()
                        .gap(5.0)
                        .grow(1.0);
                    })
                    .grow(1.0)
                    .h_frac(1.0)
                    .p(7.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(8.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::RecalibrateAvatar);
                }
            })
            .h(crate::theme::text_box(78.0).min(94.0))
            .p(8.0)
            .gap(7.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .grow(1.0)
        .h_frac(1.0)
        .gap(9.0);

        // =====================================================================
        // RIGHT COLUMN: SLIM MEDIA CONTROL CARD (TOP) + QUICK TOOLS CARD (BOTTOM)
        // =====================================================================
        ui.col(|ui| {
            // --- TOP RIGHT: SLIM MEDIA CONTROLS BOX ---
            ui.row(|ui| {
                icons::icon(ui, icons::VOLUME, 14.0).fg(accent);
                let med_lbl = crate::i18n::t("mm.media");
                ui.txt(med_lbl.as_ref())
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .grow(1.0);

                for (id, icon, act) in [
                    ("mm_med_prev", icons::PREV, UiAction::MediaPrev),
                    ("mm_med_play", icons::PLAY_PAUSE, UiAction::MediaPlayPause),
                    ("mm_med_next", icons::NEXT, UiAction::MediaNext),
                ] {
                    if ui
                        .btn_with(id, |ui| {
                            icons::icon(ui, icon, 15.0).fg(TEXT_PRIMARY);
                        })
                        .px(11.0)
                        .py(6.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(act);
                    }
                }
            })
            .align_center()
            .px(10.0)
            .py(7.0)
            .gap(6.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.0, 2.0)
            .shadow(14.0, SHADOW_CARD);

            // --- BOTTOM RIGHT: 3-COLUMN UTILITY TILE GRID (section: mm.home.quick_tools) ---
            let qt_patch = state
                .extensions
                .sections
                .get("mm.home.quick_tools")
                .cloned();
            if let Some(ref p) = qt_patch {
                if !p.before.is_empty() {
                    crate::ext_view::render_ext_slots(ui, state, "main", &p.before, accent, actions);
                }
            }
            let qt_hidden = qt_patch
                .as_ref()
                .and_then(|p| p.style.as_ref())
                .is_some_and(|s| s.hidden);
            if !qt_hidden {
                let qt_style = qt_patch.as_ref().and_then(|p| p.style.as_ref());
                crate::theme::with_style_override(qt_style, || {
                    if let Some(ref repl) = qt_patch.as_ref().and_then(|p| p.replace.as_ref()) {
                        crate::ext_view::render_ext_slots(
                            ui,
                            state,
                            "main",
                            std::slice::from_ref(*repl),
                            accent,
                            actions,
                        );
                    } else {
                        ui.col(|ui| {
                const MM_DEFAULT_TOOLS: [&str; 12] = [
                    "vr", "seated", "flight", "respawn", "camera", "advav", "chat", "cursor",
                    "mirror", "home", "fbt", "mods",
                ];
                let mut tool_order = crate::state::resolve_tile_order(
                    &state.host.mm_quick_tools_order,
                    &MM_DEFAULT_TOOLS,
                );
                let reorder_mode = state.main_menu.mm_tools_reorder_mode;

                ui.row(|ui| {
                    icons::icon(ui, icons::BOLT, 14.0).fg(accent);
                    let qt_lbl = crate::i18n::t("mm.quick_tools");
                    ui.txt(qt_lbl.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);

                    if reorder_mode {
                        if ui
                            .btn_with("mm_tools_reset_order", |ui| {
                                let rst = crate::i18n::t("common.reset");
                                ui.txt(rst.as_ref()).sz(crate::theme::fs(9.5)).semibold().fg(TEXT_MUTED);
                            })
                            .px(7.0)
                            .py(3.0)
                            .bg(tile_idle_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(4.5, 1.0)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.mm_tools_reorder_selected = None;
                            state.host.mm_quick_tools_order.clear();
                            actions.push(UiAction::SetTileOrder {
                                target: String::from("mm_quick_tools"),
                                order: Vec::new(),
                            });
                        }
                    }

                    let reorder_resp = ui
                        .btn_with("mm_tools_reorder_toggle", |ui| {
                            let r_lbl = if reorder_mode {
                                crate::i18n::t("common.done")
                            } else {
                                crate::i18n::t("common.reorder")
                            };
                            ui.txt(r_lbl.as_ref())
                                .sz(crate::theme::fs(9.5))
                                .semibold()
                                .fg(if reorder_mode { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .px(8.0)
                        .py(3.0)
                        .bg(if reorder_mode {
                            tint_alpha(accent, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(
                            1.0,
                            if reorder_mode {
                                tint_alpha(accent, 195)
                            } else {
                                border_subtle()
                            },
                        )
                        .bevel_rounded(4.5, 1.0);
                    if let Some(r) = reorder_resp.prev_rect() {
                        state.main_menu.spotlight_rects.insert("mm_tools_reorder", r);
                    }
                    if reorder_resp.clicked() {
                        push_click(actions);
                        state.main_menu.mm_tools_reorder_mode = !reorder_mode;
                        state.main_menu.mm_tools_reorder_selected = None;
                    }
                })
                .align_center()
                .gap(6.0);

                if let Some(ref p) = qt_patch {
                    if !p.inside_start.is_empty() {
                        crate::ext_view::render_ext_slots(
                            ui,
                            state,
                            "main",
                            &p.inside_start,
                            accent,
                            actions,
                        );
                    }
                }

                let mut swapped_pair: Option<(usize, usize)> = None;
                for row_idx in 0..4 {
                    ui.row(|ui| {
                        for col_idx in 0..3 {
                            let slot_idx = row_idx * 3 + col_idx;
                            let tool_key = tool_order[slot_idx].as_str();
                            let is_selected = reorder_mode
                                && state.main_menu.mm_tools_reorder_selected == Some(slot_idx);

                            let (btn_id, icon, label_key, active, enabled, tile_accent) = match tool_key
                            {
                                "vr" => (
                                    "mm_util_vr",
                                    icons::VR_HEADSET,
                                    if state.host.is_vr {
                                        "mm.tool.desktop"
                                    } else {
                                        "mm.tool.switch_vr"
                                    },
                                    state.host.is_vr,
                                    true,
                                    accent,
                                ),
                                "seated" => (
                                    "mm_util_seated",
                                    icons::SEATED,
                                    "mm.tool.seated",
                                    state.host.is_seated,
                                    true,
                                    accent,
                                ),
                                "flight" => (
                                    "mm_util_flight",
                                    icons::FLIGHT,
                                    "mm.tool.flight",
                                    state.host.is_flying,
                                    state.host.flight_allowed,
                                    accent,
                                ),
                                "respawn" => (
                                    "mm_util_respawn",
                                    icons::RESPAWN,
                                    "mm.tool.respawn",
                                    false,
                                    true,
                                    accent,
                                ),
                                "camera" => (
                                    "mm_util_cam",
                                    icons::CAMERA,
                                    if state.host.camera_open {
                                        "mm.tool.cam_on"
                                    } else {
                                        "mm.tool.camera"
                                    },
                                    state.host.camera_open,
                                    true,
                                    accent,
                                ),
                                "advav" => (
                                    "mm_util_advav",
                                    icons::AVATAR,
                                    "mm.tool.avatar_settings",
                                    false,
                                    true,
                                    accent,
                                ),
                                "chat" => (
                                    "mm_util_chat",
                                    icons::CHAT,
                                    "mm.tool.text_chat",
                                    false,
                                    true,
                                    accent,
                                ),
                                "cursor" => (
                                    "mm_util_cursor",
                                    icons::CURSOR,
                                    "mm.tool.cursorlock",
                                    false,
                                    true,
                                    accent,
                                ),
                                "mirror" => (
                                    "mm_util_mirror",
                                    icons::MIRROR,
                                    "mm.tool.mirror",
                                    state.host.mirror_open,
                                    true,
                                    accent,
                                ),
                                "home" => {
                                    let holding = !reorder_mode
                                        && state.main_gestures.is_charging("mm_util_home");
                                    (
                                        "mm_util_home",
                                        icons::HOME,
                                        if holding {
                                            "mm.tool.going_home"
                                        } else {
                                            "mm.tool.go_home"
                                        },
                                        holding,
                                        true,
                                        if holding { AMBER } else { accent },
                                    )
                                }
                                "fbt" => (
                                    "mm_util_fbt",
                                    icons::FBT,
                                    "mm.tool.full_body",
                                    state.host.fbt_enabled && state.host.fbt_available,
                                    state.host.fbt_available,
                                    accent,
                                ),
                                _ => (
                                    "mm_util_mods",
                                    icons::PUZZLE,
                                    "mm.tool.mods",
                                    state.main_menu.active_tab == "modSettings",
                                    state.host.uix_available,
                                    accent,
                                ),
                            };
                            let label_cow = crate::i18n::t(label_key);
                            let label = label_cow.as_ref();

                            let eff_active = if reorder_mode { is_selected } else { active };
                            let eff_enabled = if reorder_mode { true } else { enabled };
                            let eff_accent = if is_selected { AMBER } else { tile_accent };
                            let hold_secs = if !reorder_mode && tool_key == "home" {
                                Some(crate::widgets::DEFAULT_LONG_PRESS_SECS)
                            } else {
                                None
                            };

                            let (tile_clicked, tile_held) = util_tile(
                                ui,
                                &mut state.main_gestures,
                                btn_id,
                                icon,
                                label,
                                eff_active,
                                eff_enabled,
                                eff_accent,
                                hold_secs,
                                AMBER,
                            );
                            if tile_held && tool_key == "home" && !reorder_mode {
                                push_click(actions);
                                actions.push(UiAction::GoHome);
                            } else if tile_clicked {
                                push_click(actions);
                                if reorder_mode {
                                    if let Some(prev) = state.main_menu.mm_tools_reorder_selected {
                                        if prev == slot_idx {
                                            state.main_menu.mm_tools_reorder_selected = None;
                                        } else {
                                            swapped_pair = Some((prev, slot_idx));
                                            state.main_menu.mm_tools_reorder_selected = None;
                                        }
                                    } else {
                                        state.main_menu.mm_tools_reorder_selected = Some(slot_idx);
                                    }
                                } else {
                                    match tool_key {
                                        "vr" => actions.push(UiAction::SwitchVrMode),
                                        "seated" => {
                                            actions.push(UiAction::ToggleSeatedOrRecalibrate)
                                        }
                                        "flight" => actions.push(UiAction::ToggleFlight),
                                        "respawn" => actions.push(UiAction::Respawn),
                                        "camera" => actions.push(UiAction::ToggleCamera),
                                        "advav" => {
                                            push_nav_history(state);
                                            state.main_menu.active_tab =
                                                String::from("avatarSettings");
                                            close_all_detail_overlays(actions);
                                        }
                                        "chat" => actions.push(UiAction::OpenTextChat),
                                        "cursor" => actions.push(UiAction::ToggleCursorLock),
                                        "mirror" => actions.push(UiAction::ToggleMirror {
                                            surface: String::from("main"),
                                        }),
                                        "home" => {}
                                        "fbt" => actions.push(UiAction::ToggleFullBody),
                                        _ => {
                                            push_nav_history(state);
                                            state.main_menu.active_tab =
                                                String::from("modSettings");
                                            close_all_detail_overlays(actions);
                                            actions.push(UiAction::RefreshUixSettings);
                                        }
                                    }
                                }
                            }
                        }
                    })
                    .grow(1.0)
                    .gap(7.0);
                }

                if let Some((a, b)) = swapped_pair {
                    tool_order.swap(a, b);
                    state.host.mm_quick_tools_order = tool_order.clone();
                    actions.push(UiAction::SetTileOrder {
                        target: String::from("mm_quick_tools"),
                        order: tool_order,
                    });
                }

                if let Some(ref p) = qt_patch {
                    if !p.inside_end.is_empty() {
                        crate::ext_view::render_ext_slots(
                            ui,
                            state,
                            "main",
                            &p.inside_end,
                            accent,
                            actions,
                        );
                    }
                }
            })
            .grow(1.0)
            .p(10.0)
            .gap(7.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
                    }
                });
            }
            if let Some(ref p) = qt_patch {
                if !p.after.is_empty() {
                    crate::ext_view::render_ext_slots(ui, state, "main", &p.after, accent, actions);
                }
            }
        })
        .w(306.0)
        .h_frac(1.0)
        .gap(9.0);
    })
    .w_frac(1.0)
    .grow(1.0)
    .gap(10.0);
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
            tint_alpha(accent, 58),
            tint_alpha(accent, 85),
            tint_alpha(accent, 210),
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
            ui.col(|ui| {
                icons::icon(ui, icon, 16.0).fg(icon_col);
                ui.txt(label)
                    .sz(crate::theme::fs(10.0))
                    .semibold()
                    .align(TextAlign::Center)
                    .fg(fg);
            })
            .center()
            .grow(1.0)
            .gap(2.5);
        })
        .grow(1.0)
        .min_w(0.0)
        .h(crate::theme::text_box(46.0))
        .px(3.0)
        .py(4.0)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if active { 1.5 } else { 1.0 }, bd)
        .bevel_rounded(6.5, 1.3);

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
            tint_alpha(accent, 58),
            tint_alpha(accent, 85),
            tint_alpha(accent, 210),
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
        ui.col(|ui| {
            icons::icon(ui, icon, 16.0).fg(icon_col);
            ui.txt(label)
                .sz(crate::theme::fs(10.0))
                .semibold()
                .align(TextAlign::Center)
                .fg(fg);
        })
        .center()
        .grow(1.0)
        .gap(2.5);
    })
    .grow(1.0)
    .min_w(0.0)
    .h(crate::theme::text_box(46.0))
    .px(3.0)
    .py(4.0)
    .bg(bg)
    .hover_bg(hover_bg)
    .bd(if active { 1.5 } else { 1.0 }, bd)
    .bevel_rounded(6.5, 1.3)
    .clicked()
}

fn render_bottom_dock(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let dock_rect = ui.row(|ui| {
        // Left 5 navigation items (symmetric 5 | Clock | 5 dock)
        ui.row(|ui| {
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
        })
        .grow(5.0)
        .gap(6.0);

        // Center Large Clock + Date Display (dead center between 5 left & 5 right buttons)
        ui.col(|ui| {
            let clock = if state.host.clock_text.is_empty() {
                "--:--"
            } else {
                &state.host.clock_text
            };
            ui.txt(clock)
                .sz(crate::theme::fs(19.5))
                .bold()
                .align(TextAlign::Center)
                .fg(TEXT_PRIMARY);

            if !state.host.date_text.is_empty() {
                ui.txt(&state.host.date_text)
                    .sz(crate::theme::fs(10.0))
                    .align(TextAlign::Center)
                    .fg(TEXT_MUTED);
            }
        })
        .center()
        .w(crate::theme::text_box(136.0))
        .h(crate::theme::text_box(46.0))
        .px(6.0)
        .gap(1.0);

        // Right 5 controls: Mute | Messages | Discover | Settings | Exit
        ui.row(|ui| {
            let (mic_icon, mic_lbl_key, mic_col) = if state.host.is_muted {
                (icons::MIC_OFF, "dock.unmute", RED)
            } else {
                (icons::MIC, "dock.mute", EMERALD)
            };
            let mic_lbl = crate::i18n::t(mic_lbl_key);
            if dock_nav_btn(ui, "mm_dock_mute", mic_icon, mic_lbl.as_ref(), true, mic_col) {
                state.main_menu.quit_confirm = false;
                actions.push(UiAction::ToggleMute);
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
                if dock_nav_btn(
                    ui,
                    &btn_id,
                    icon,
                    &dyn_lbl,
                    is_active || (tab_id == "messages" && unread_msgs > 0),
                    col,
                ) {
                    push_click(actions);
                    nav_reset_to_tab(state, tab_id, actions);
                }
            }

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
        .grow(5.0)
        .gap(6.0);
    })
    .w_frac(1.0)
    .align_center()
    .px(9.0)
    .py(6.0)
    .gap(8.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.0, 2.0)
    .shadow(14.0, SHADOW_CARD)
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
                            ui.txt("Game & Instance Details")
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

                        modal_info_row(ui, "FPS", &fps_v, fps_col);
                        modal_info_row(ui, "Game Ping", &ping_v, TEXT_PRIMARY);
                        modal_info_row(ui, "Voice Ping", &vc_v, TEXT_PRIMARY);
                        modal_info_row(
                            ui,
                            "Platform / Mode",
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
                            "Instance",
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
                            .bd(1.0, tint_alpha(accent, 180))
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
                    .bd(1.5, accent)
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
