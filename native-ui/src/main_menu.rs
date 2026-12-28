use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{App, Color, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, MainNavEntry, UiAction};
use crate::theme::{
    push_click, resolve_player_accent, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg,
    EMERALD, RED, SHADOW_CARD, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg,
    tile_idle_hover,
};

mod home_dashboard;

const MAX_NAV_HISTORY: usize = 24;
const POWER: &str = "power_settings_new";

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
    state.main_menu.leave_confirm = false;
    state.main_menu.exit_menu_open = false;
    state.main_menu.go_home_confirm = false;
    state.main_menu.aas_profile_edit_mode = false;
    state.main_menu.aas_profile_editor_target.clear();
    state.main_menu.profile_editing = false;
    state.main_menu.safety_confirm_action.clear();
    state.main_menu.group_edit_id.clear();
    state.main_menu.group_invite_modal_open = false;
    state.main_menu.active_tab = String::from(tab);
    close_all_detail_overlays(actions);
    actions.push(UiAction::ExtSelectTab {
        surface: String::from("main"),
        tab_id: String::new(),
    });

    if tab == "worlds" || tab == "avatars" || tab == "props" {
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
    state.main_menu.group_invite_modal_open = false;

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
        || state.main_menu.group_invite_modal_open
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

    let outer_resp = ui
        .zstack(|ui| {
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
                .p(9.0)
                .gap(9.0)
                .bg(card_bg())
                .bd(1.5, border_subtle())
                .bevel_rounded(10.0, 2.0)
                .shadow(12.0, SHADOW_CARD).card_glow();

                // Extension folder tabs hang below the content panel (mirror of the top nav)
                if !state.extensions.mm_tabs.is_empty() {
                    if active_mm_ext_page.is_some() {
                        dismiss_ext_tabs_hint(state, actions);
                    }
                    let show_hint = state.host.onboarding_completed
                        && !state.host.ext_tabs_hint_seen
                        && !state.main_menu.ext_tabs_hint_dismissed
                        && !has_active_modal(state);
                    ui.row(|ui| {
                        ui.hscroll("mm_ext_tabs_hscroll", |ui| {
                            for etab in &state.extensions.mm_tabs {
                                let is_active = active_mm_ext_page
                                    .as_ref()
                                    .is_some_and(|p| p.ext_id == etab.ext_id && p.tab_id == etab.id);
                                let icon = if etab.icon.is_empty() { icons::PUZZLE } else { &etab.icon };
                                if ext_folder_tab_btn(
                                    ui,
                                    &format!("mm_ext_tab_{}_{}", etab.ext_id, etab.id),
                                    icon,
                                    &etab.label,
                                    &etab.badge,
                                    is_active,
                                    accent,
                                ) {
                                    push_click(actions);
                                    actions.push(UiAction::ExtSelectTab {
                                        surface: String::from("main"),
                                        tab_id: format!("{}:{}", etab.ext_id, etab.id),
                                    });
                                }
                            }
                        })
                        .grow(1.0)
                        .px(12.0)
                        .gap(4.0)
                        .no_scrollbar();
                        if show_hint {
                            render_ext_tabs_hint(ui, state, accent, actions);
                            ui.col(|_| {}).w(12.0);
                        }
                    })
                    .w_frac(1.0)
                    .align_center()
                    .gap(8.0);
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
            } else if state.main_menu.group_invite_modal_open {
                let inv_gd = state.host.social.group_detail.clone();
                if let Some(gd) = inv_gd {
                    if state.main_menu.group_invite_group_id == gd.id && gd.can_invite {
                        crate::social_view::render_group_invite_modal(
                            ui, state, &gd, accent, actions,
                        );
                    } else {
                        state.main_menu.group_invite_modal_open = false;
                    }
                } else {
                    state.main_menu.group_invite_modal_open = false;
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
            } else if state.main_menu.calendar_modal_open {
                let mut vy = state.main_menu.calendar_view_year;
                let mut vm = state.main_menu.calendar_view_month;
                let keep_open = crate::widgets::render_calendar_modal(
                    ui,
                    &state.host.clock_text,
                    &state.host.date_text,
                    &mut vy,
                    &mut vm,
                    accent,
                    actions,
                    "mm",
                );
                state.main_menu.calendar_view_year = vy;
                state.main_menu.calendar_view_month = vm;
                state.main_menu.calendar_modal_open = keep_open;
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
    if state.main_menu.exit_menu_open {
        render_exit_menu(ui, state, actions);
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

const SEARCH_SCOPE_PAGES: [(&str, &str); 6] = [
    ("worlds", "dock.worlds"),
    ("avatars", "dock.avatars"),
    ("props", "dock.props"),
    ("friends", "dock.friends"),
    ("discover", "dock.discover"),
    ("settings", "dock.settings"),
];

fn is_scoped_page(tab: &str) -> bool {
    SEARCH_SCOPE_PAGES.iter().any(|(t, _)| *t == tab)
}

/// Locale key of the page the header search can filter, or `None` when the header search is global
/// (non-list pages, extension pages, and detail views).
pub(crate) fn page_search_scope(state: &AppState) -> Option<&'static str> {
    let (_, key) = SEARCH_SCOPE_PAGES
        .iter()
        .find(|(t, _)| *t == state.main_menu.active_tab)?;
    let detail_open = state.host.content.instance_detail.is_some()
        || state.host.content.detail.is_some()
        || state.host.social.group_detail.is_some()
        || state.host.social.user_detail.is_some();
    (!detail_open && state.extensions.mm_active_page.is_none()).then_some(*key)
}

/// True when the header search box currently filters the visible page instead of searching globally.
pub(crate) fn page_filter_active(state: &AppState) -> bool {
    !state.main_menu.search_everywhere && page_search_scope(state).is_some()
}

/// Lowercased, trimmed page filter driven by the header search box (empty when not filtering).
pub(crate) fn page_filter_query(state: &AppState) -> String {
    if page_filter_active(state) {
        state.main_menu.search_input.text().trim().to_ascii_lowercase()
    } else {
        String::new()
    }
}

/// Drops a stale page filter and resets the scope toggle whenever the tab changes.
fn sync_search_scope(state: &mut AppState) {
    if state.main_menu.search_scope_tab == state.main_menu.active_tab {
        return;
    }
    let touches_page_scope = is_scoped_page(&state.main_menu.search_scope_tab)
        || is_scoped_page(&state.main_menu.active_tab);
    if touches_page_scope && !state.main_menu.search_input.text().is_empty() {
        state.main_menu.search_input.set_text("");
    }
    state.main_menu.search_everywhere = false;
    state.main_menu.search_scope_tab = state.main_menu.active_tab.clone();
}

pub(crate) fn submit_global_search(state: &mut AppState, actions: &mut Vec<UiAction>) {
    let q = state.main_menu.search_input.text();
    if q.trim().is_empty() {
        return;
    }
    if state.main_menu.active_tab != "search" {
        push_nav_history(state);
    }
    state.main_menu.active_tab = String::from("search");
    state.main_menu.search_scope_tab = String::from("search");
    state.main_menu.search_everywhere = false;
    state.main_menu.search_filter_kind = String::from("all");
    push_click(actions);
    close_all_detail_overlays(actions);
    actions.push(UiAction::ContentGlobalSearch { query: q });
}

fn render_search_scope_toggle(
    ui: &mut UiContext,
    state: &mut AppState,
    page_label: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let everywhere_label = crate::i18n::t("mmchrome.search_everywhere");
    ui.row(|ui| {
        for (everywhere, label, tip_key, id) in [
            (
                false,
                page_label,
                "mmchrome.search_page_tip",
                "mm_search_scope_page",
            ),
            (
                true,
                everywhere_label.as_ref(),
                "mmchrome.search_everywhere_tip",
                "mm_search_scope_all",
            ),
        ] {
            let active = state.main_menu.search_everywhere == everywhere;
            let (hovered, clicked) = seg_btn(ui, id, label, active, accent);
            if hovered {
                state.main_menu.hovered_tooltip = crate::i18n::t(tip_key).into_owned();
            }
            if clicked && !active {
                push_click(actions);
                state.main_menu.search_everywhere = everywhere;
                if everywhere {
                    submit_global_search(state, actions);
                }
            }
        }
    })
    .align_center()
    .h(crate::theme::hit() + 4.0)
    .p(2.0)
    .gap(2.0)
    .clip()
    .bg(tile_idle_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(9.0, 2.0);
}

/// Segment button for a `.h(theme::hit() + 4.0).p(2.0).clip()` segmented group. Returns (hovered, clicked).
pub(crate) fn seg_btn(
    ui: &mut UiContext,
    id: &str,
    label: &str,
    active: bool,
    accent: Color,
) -> (bool, bool) {
    let resp = ui
        .btn_with(id, |ui| {
            ui.txt(label)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED });
        })
        .center()
        .min_w(crate::theme::hit())
        .h_frac(1.0)
        .px(10.0)
        .py(0.0)
        .bg(if active {
            crate::theme::tint_bg(accent, 50)
        } else {
            Color::TRANSPARENT
        })
        .hover_bg(if active {
            crate::theme::tint_bg(accent, 78)
        } else {
            tile_idle_hover()
        })
        .bevel_rounded(7.0, 1.2);
    (resp.hovered(), resp.clicked())
}

fn render_main_header(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    sync_search_scope(state);
    let scope_key = page_search_scope(state);
    let local = page_filter_active(state);
    let page_label = scope_key.map(|k| crate::i18n::t(k).into_owned());

    ui.row(|ui| {
        let search_bar_rect = ui
            .row(|ui| {
                let mut go_clicked = false;
                if local {
                    icons::icon(ui, icons::SEARCH, 14.0).fg(accent).px(8.0);
                } else {
                    go_clicked = ui
                        .tap_btn_with("mm_btn_global_search", |ui| {
                            icons::icon(ui, icons::SEARCH, 14.0).fg(accent);
                        })
                        .center()
                        .w(crate::theme::text_box(32.0))
                        .h_frac(1.0)
                        .py(0.0)
                        .bg(Color::TRANSPARENT)
                        .hover_bg(crate::theme::tint_bg(accent, 52))
                        .bevel_rounded(7.0, 1.2)
                        .clicked();
                }
                let search_ph = match (&page_label, local) {
                    (Some(label), true) => {
                        crate::i18n::tf("mmchrome.search_page_ph", &[("page", label.as_str())])
                    }
                    _ => crate::i18n::t("mm.search_placeholder").into_owned(),
                };
                let mut inp = ui
                    .input("mm_search_input", &mut state.main_menu.search_input).sz(crate::theme::fs(12.0))
                    .placeholder(&search_ph)
                    .bg(Color::TRANSPARENT)
                    .fg(TEXT_PRIMARY)
                    .min_h(crate::theme::hit())
                    .grow(1.0);
                let submitted = inp.submitted();
                if state.host.is_vr && inp.clicked() {
                    actions.push(UiAction::OpenVirtualKeyboard {
                        surface_id: 0,
                        field_id: String::from("mm_search_input"),
                        initial_text: state.main_menu.search_input.text(),
                        title: crate::i18n::t("common.search").into_owned(),
                        placeholder: search_ph,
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

                if (submitted || go_clicked) && !local {
                    submit_global_search(state, actions);
                }
            })
            .align_center()
            .w(crate::theme::text_box(if local { 270.0 } else { 340.0 }))
            .h(crate::theme::text_box(34.0).max(crate::theme::hit() + 4.0))
            .px(6.0)
            .py(0.0)
            .gap(4.0)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(9.0, 2.0)
            .prev_rect();
        if let Some(r) = search_bar_rect {
            state.main_menu.spotlight_rects.insert("mm_search_bar", r);
        }

        if let Some(label) = &page_label {
            render_search_scope_toggle(ui, state, label, accent, actions);
        }

        ui.col(|_| {}).grow(1.0);

        let (mic_icon, mic_key, mic_color) = if state.host.is_muted {
            (icons::MIC_OFF, "dock.unmute", RED)
        } else {
            (icons::MIC, "dock.mute", EMERALD)
        };
        let mic_resp = ui
            .tap_btn_with("mm_header_mute", |ui| {
                icons::icon(ui, mic_icon, 15.0).fg(mic_color);
            })
            .center()
            .w(crate::theme::text_box(34.0))
            .h(crate::theme::text_box(34.0))
            .py(0.0)
            .bg(crate::theme::tint_bg(mic_color, 28))
            .hover_bg(crate::theme::tint_bg(mic_color, 54))
            .bd(1.0, tint_alpha(mic_color, 120))
            .bevel_rounded(9.0, 2.0);
        if mic_resp.hovered() {
            state.main_menu.hovered_tooltip = crate::i18n::t(mic_key).into_owned();
        }
        if mic_resp.clicked() {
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
            .tap_btn_with("mm_header_telemetry", |ui| {
                ui.row(|ui| {
                    ui.col(|_| {})
                        .w(5.0)
                        .h(5.0)
                        .r(2.5)
                        .bg(fps_color);
                    ui.txt(&format!("{} FPS", state.host.fps.max(0)))
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .fg(fps_color);
                    ui.col(|_| {})
                        .w(1.0)
                        .h(10.0)
                        .bg(Color::rgba(148, 163, 184, 65));
                    ui.txt(&format!("{} ms", state.host.game_ping.max(0)))
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED);
                })
                .align_center()
                .gap(4.0);
            })
            .center()
            .min_w(crate::theme::text_box(100.0))
            .h(crate::theme::text_box(34.0))
            .px(8.0)
            .py(0.0)
            .bg(card_inner_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_rounded(9.0, 2.0)
            .clicked()
        {
            push_click(actions);
            state.main_menu.calendar_modal_open = false;
            state.main_menu.info_modal_open = true;
        }

        let clock_open = state.main_menu.calendar_modal_open;
        let clock_resp = ui
            .tap_btn_with("mm_header_clock", |ui| {
                let clock = if state.host.clock_text.is_empty() {
                    "--:--"
                } else {
                    &state.host.clock_text
                };
                ui.txt(clock)
                    .sz(crate::theme::fs(12.5))
                    .bold()
                    .align(TextAlign::Center)
                    .fg(TEXT_PRIMARY);
            })
            .center()
            .min_w(crate::theme::text_box(68.0))
            .h(crate::theme::text_box(34.0))
            .px(13.0)
            .py(0.0)
            .bg(if clock_open {
                crate::theme::tint_bg(accent, 42)
            } else {
                card_inner_bg()
            })
            .hover_bg(tile_idle_hover())
            .bd(
                1.0,
                if clock_open {
                    tint_alpha(accent, 175)
                } else {
                    border_subtle()
                },
            )
            .bevel_rounded(9.0, 2.0);
        if clock_resp.hovered() {
            state.main_menu.hovered_tooltip =
                crate::i18n::t("clock.open_calendar_tip").into_owned();
        }
        if clock_resp.clicked() {
            push_click(actions);
            state.main_menu.info_modal_open = false;
            state.main_menu.calendar_modal_open = !state.main_menu.calendar_modal_open;
            if state.main_menu.calendar_modal_open {
                state.main_menu.calendar_view_year = 0;
                state.main_menu.calendar_view_month = 0;
            }
        }
    })
    .align_center()
    .w_frac(1.0)
    .px(12.0)
    .gap(6.0);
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
            crate::theme::tint_bg(accent, 52),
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
        .tap_btn_with(id, |ui| {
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
    if id == "mm_dock_props" {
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

#[allow(clippy::too_many_arguments)]
fn dock_exit_btn(
    ui: &mut UiContext,
    state: &mut AppState,
    id: &'static str,
    icon: &str,
    label: &str,
    tip: &str,
    armed: bool,
    tone: Color,
) -> bool {
    let (bg, hover_bg, bd, fg, icon_col) = if armed {
        (
            crate::theme::tint_bg(tone, 54),
            crate::theme::tint_bg(tone, 78),
            tint_alpha(tone, 195),
            TEXT_PRIMARY,
            tone,
        )
    } else {
        (
            tile_idle_bg(),
            tile_idle_hover(),
            border_subtle(),
            TEXT_MUTED,
            tone,
        )
    };

    let resp = ui
        .tap_btn_with(id, |ui| {
            ui.row(|ui| {
                icons::icon(ui, icon, 15.0).fg(icon_col);
                if !label.is_empty() {
                    ui.txt(label).sz(crate::theme::fs(12.0)).semibold().fg(fg);
                }
            })
            .center()
            .grow(1.0)
            .gap(6.0);
        })
        .min_w(if label.is_empty() {
            crate::theme::hit()
        } else {
            crate::theme::text_box(72.0)
        })
        .h(crate::theme::hit())
        .px(9.0)
        .py(5.0)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if armed { 1.5 } else { 1.0 }, bd)
        .bevel_corners_rounded(7.0, 7.0, 3.0, 3.0, 1.8);
    if let Some(r) = resp.prev_rect() {
        state.main_menu.spotlight_rects.insert(id, r);
    }
    if resp.hovered() {
        state.main_menu.hovered_tooltip = String::from(tip);
    }
    resp.clicked()
}

/// One-shot hint chip at the end of the bottom mod/extension tab row.
fn render_ext_tabs_hint(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let body_clicked = ui
        .tap_btn_with("mm_ext_tabs_hint", |ui| {
            ui.row(|ui| {
                icons::icon(ui, icons::BACK, 15.0).fg(accent);
                ui.txt(crate::i18n::t("mmchrome.ext_hint").as_ref())
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY);
            })
            .center()
            .grow(1.0)
            .gap(8.0);
        })
        .center()
        .h(crate::theme::hit())
        .px(12.0)
        .py(0.0)
        .bg(crate::theme::tint_bg(accent, 24))
        .hover_bg(crate::theme::tint_bg(accent, 52))
        .bd(1.0, tint_alpha(accent, 140))
        .bevel_rounded(9.0, 1.6)
        .clicked();
    let close = ui
        .tap_btn_with("mm_ext_tabs_hint_close", |ui| {
            icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
        })
        .center()
        .w(crate::theme::hit())
        .h(crate::theme::hit())
        .p(0.0)
        .bg(tile_idle_bg())
        .hover_bg(crate::theme::tint_bg(RED, 60))
        .bd(1.0, border_subtle())
        .bevel_rounded(9.0, 1.6);
    if close.hovered() {
        state.main_menu.hovered_tooltip = crate::i18n::t("common.close").into_owned();
    }
    if body_clicked || close.clicked() {
        push_click(actions);
        dismiss_ext_tabs_hint(state, actions);
    }
}

/// Hides the extension tab hint now and persists it so it never shows again.
fn dismiss_ext_tabs_hint(state: &mut AppState, actions: &mut Vec<UiAction>) {
    if state.main_menu.ext_tabs_hint_dismissed || state.host.ext_tabs_hint_seen {
        return;
    }
    state.main_menu.ext_tabs_hint_dismissed = true;
    actions.push(UiAction::DismissExtTabsHint);
}

fn dock_badge(ui: &mut UiContext, text: &str, color: Color) {
    ui.txt(text)
        .sz(crate::theme::fs(11.0))
        .bold()
        .fg(Color::rgb(12, 18, 28))
        .bg(color)
        .px(5.0)
        .py(1.0)
        .bevel_rounded(3.5, 1.0);
}

#[allow(clippy::too_many_arguments)]
fn dock_nav_btn(
    ui: &mut UiContext,
    id: &str,
    icon: &str,
    label: &str,
    badge: &str,
    active: bool,
    accent: Color,
) -> bool {
    let (bg, hover_bg, bd, fg, icon_col) = if active {
        (
            card_bg(),
            crate::theme::tint_bg(accent, 52),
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

    ui.tap_btn_with(id, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icon, 15.0).fg(icon_col);
            ui.txt(label)
                .sz(crate::theme::fs(12.0))
                .semibold()
                .fg(fg);
            if !badge.is_empty() {
                dock_badge(ui, badge, AMBER);
            }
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

fn ext_folder_tab_btn(
    ui: &mut UiContext,
    id: &str,
    icon: &str,
    label: &str,
    badge: &str,
    active: bool,
    accent: Color,
) -> bool {
    let (bg, hover_bg, bd, fg, icon_col) = if active {
        (
            card_bg(),
            crate::theme::tint_bg(accent, 52),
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

    ui.tap_btn_with(id, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icon, 15.0).fg(icon_col);
            ui.txt(label)
                .sz(crate::theme::fs(12.0))
                .semibold()
                .fg(fg);
            if !badge.is_empty() {
                dock_badge(ui, badge, accent);
            }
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
    .bevel_corners_rounded(3.0, 3.0, 7.0, 7.0, 1.8)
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
                "",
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
            let badge = if tab_id != "messages" || unread_msgs == 0 {
                String::new()
            } else if unread_msgs > 99 {
                String::from("99+")
            } else {
                unread_msgs.to_string()
            };
            let is_active = state.main_menu.active_tab == tab_id;
            if dock_nav_btn(ui, &btn_id, icon, label.as_ref(), &badge, is_active, accent) {
                push_click(actions);
                nav_reset_to_tab(state, tab_id, actions);
            }
        }

        ui.col(|_| {}).grow(1.0);

        let exit_open = state.main_menu.exit_menu_open;
        let exit_lbl = crate::i18n::t("mmchrome.exit");
        let exit_lbl = if dock_fits_exit_label(ui, exit_lbl.as_ref()) {
            exit_lbl
        } else {
            "".into()
        };
        let exit_tip = crate::i18n::t("mmchrome.exit_tip");
        if dock_exit_btn(
            ui,
            state,
            "mm_dock_exit",
            POWER,
            exit_lbl.as_ref(),
            exit_tip.as_ref(),
            exit_open,
            RED,
        ) {
            push_click(actions);
            set_exit_menu_open(state, !exit_open);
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

/// No text measurement API: estimate the dock's natural width (semibold ~0.6 em per Latin char,
/// 1 em per CJK char) to decide whether the Exit button can keep its label.
fn dock_fits_exit_label(ui: &UiContext, exit_lbl: &str) -> bool {
    let em = crate::theme::fs(12.0);
    let chrome = 18.0 + crate::theme::ic(15.0) + 6.0;
    let btn_w = |label: &str| {
        let text: f32 = label
            .chars()
            .map(|c| if (c as u32) >= 0x2E80 { em } else { em * 0.6 })
            .sum();
        (chrome + text).max(crate::theme::text_box(72.0))
    };
    let tabs = [
        "dock.home",
        "dock.friends",
        "dock.avatars",
        "dock.worlds",
        "dock.props",
        "dock.messages",
        "dock.discover",
        "dock.settings",
    ];
    let tabs_w: f32 = tabs.iter().map(|k| btn_w(crate::i18n::t(k).as_ref()) + 4.0).sum();
    tabs_w + btn_w(exit_lbl) + 24.0 + 32.0 <= ui.viewport_size()[0]
}

fn set_exit_menu_open(state: &mut AppState, open: bool) {
    state.main_menu.exit_menu_open = open;
    if !open {
        state.main_menu.leave_confirm = false;
        state.main_menu.quit_confirm = false;
    }
}

/// Exit popover under the dock Exit button. Each option arms on the first click and fires on the second.
fn render_exit_menu(ui: &mut UiContext, state: &mut AppState, actions: &mut Vec<UiAction>) {
    let Some(btn) = state.main_menu.spotlight_rects.get("mm_dock_exit").copied() else {
        return;
    };
    let menu_w = crate::theme::text_box(250.0);
    let (mx, my) = ((btn.x + btn.w - menu_w).max(8.0), btn.y + btn.h + 4.0);
    let mut open = true;
    let mut picked: Option<bool> = None;
    let leave_armed = state.main_menu.leave_confirm;
    let quit_armed = state.main_menu.quit_confirm;
    let mut tip: Option<&'static str> = None;
    // The transparent full-viewport catcher also covers the Exit button, so clicking it again closes the menu.
    ui.overlay(|ui| {
        ui.zstack(|ui| {
            if ui
                .btn_with("mm_exit_menu_dismiss", |_| {})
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
                for (quit, id, icon, label_key, tip_key, armed_key, armed, tone) in [
                    (
                        false,
                        "mm_exit_leave",
                        icons::LOGOUT,
                        "mmchrome.leave_instance",
                        "mmchrome.leave_tip",
                        "mmchrome.leave_armed_tip",
                        leave_armed,
                        AMBER,
                    ),
                    (
                        true,
                        "mm_exit_quit",
                        POWER,
                        "mmchrome.quit_game",
                        "mmchrome.quit_tip",
                        "mmchrome.quit_armed_tip",
                        quit_armed,
                        RED,
                    ),
                ] {
                    let resp = ui
                        .tap_btn_with(id, |ui| {
                            ui.row(|ui| {
                                icons::icon(ui, icon, 17.0).fg(tone);
                                ui.col(|ui| {
                                    ui.txt(crate::i18n::t(label_key).as_ref())
                                        .sz(crate::theme::fs(12.5))
                                        .semibold()
                                        .fg(TEXT_PRIMARY);
                                    if armed {
                                        ui.txt(crate::i18n::t(armed_key).as_ref())
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(tone)
                                            .wrap();
                                    }
                                })
                                .grow(1.0)
                                .gap(2.0);
                            })
                            .align_center()
                            .grow(1.0)
                            .gap(10.0);
                        })
                        .w_frac(1.0)
                        .min_h(crate::theme::hit())
                        .px(12.0)
                        .py(6.0)
                        .bg(if armed {
                            crate::theme::tint_bg(tone, 54)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(crate::theme::tint_bg(tone, 78))
                        .bd(
                            if armed { 1.5 } else { 1.0 },
                            if armed { tint_alpha(tone, 195) } else { border_subtle() },
                        )
                        .bevel_rounded(7.0, 1.4);
                    if resp.hovered() && !armed {
                        tip = Some(tip_key);
                    }
                    if resp.clicked() {
                        picked = Some(quit);
                    }
                }
            })
            .pos(mx, my)
            .w(menu_w)
            .p(6.0)
            .gap(5.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.0, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .grow(1.0);

    if let Some(key) = tip {
        state.main_menu.hovered_tooltip = crate::i18n::t(key).into_owned();
    }
    match picked {
        Some(false) if leave_armed => {
            push_click(actions);
            set_exit_menu_open(state, false);
            actions.push(UiAction::DisconnectInstance);
            return;
        }
        Some(true) if quit_armed => {
            push_click(actions);
            set_exit_menu_open(state, false);
            actions.push(UiAction::QuitApplication);
            return;
        }
        Some(quit) => {
            state.main_menu.leave_confirm = !quit;
            state.main_menu.quit_confirm = quit;
            actions.push(UiAction::PlayUiSound {
                sound: String::from("Select"),
            });
        }
        None => {}
    }
    if !open {
        set_exit_menu_open(state, false);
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
                                .tap_btn_with("mm_info_modal_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .center()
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
                            .tap_btn_with("mm_modal_open_inst", |ui| {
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
                            .bg(crate::theme::tint_bg(accent, 45))
                            .hover_bg(crate::theme::tint_bg(accent, 78))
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
