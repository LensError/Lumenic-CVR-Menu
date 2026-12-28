use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, Rect, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, AvatarSettingEntry, UiAction};
use crate::theme::{
    push_click, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg, EMERALD, RED,
    SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};

/// Shared GPU-composited 3D Avatar Turntable stage used across Main Menu (AAS, User Details,
/// Avatar Details) and Quick Menu (Home, Player Details).
#[allow(clippy::too_many_arguments)]
pub fn render_avatar_turntable_stage(
    ui: &mut UiContext,
    state: &mut AppState,
    surface_id: u32,
    target: &str,
    drag_id: &str,
    status_text: &str,
    _accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let [vw, vh] = ui.viewport_size();
    let modal_msg = crate::i18n::t("aas.modal_active").into_owned();
    let effective_status = if !state.host.disclaimer_accepted
        || crate::onboarding::is_active(state)
        || state.host.show_whats_new
        || state.host.update_status.show_modal
        || state.host.system_alert.is_some()
        || state.main_menu.active_dropdown.is_some()
    {
        &modal_msg
    } else {
        status_text
    };
    let has_status = !effective_status.trim().is_empty();

    let stage_resp = ui
        .col(|ui| {
            ui.col(|ui| {
                if has_status {
                    if crate::theme::font_scale() <= 1.6 {
                        icons::icon(ui, icons::AVATAR, 30.0)
                            .fg(Color::rgba(148, 163, 184, 90));
                    }
                    ui.txt(effective_status)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(TEXT_MUTED)
                        .wrap();
                } else {
                    ui.txt("").grow(1.0);
                }
            })
            .center()
            .grow(1.0)
            .gap(6.0)
            .px(8.0);

            if !has_status {
                let hint = crate::i18n::t("aas.drag_to_spin");
                ui.txt(hint.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .align(TextAlign::Center)
                    .fg(TEXT_DIM)
                    .w_frac(1.0)
                    .wrap();
            }
        })
        .grow(1.0)
        .w_frac(1.0)
        .p(8.0)
        .clip()
        .bg_radial(Color::rgb(26, 36, 54), Color::rgb(10, 14, 22))
        .bd(1.0, border_subtle())
        .bevel_rounded(8.5, 1.5);

    if has_status {
        return;
    }

    if surface_id == 0 {
        state.main_menu.aas_preview_rendered = true;
    } else {
        state.quick.avatar_preview_rendered = true;
    }

    if let Some(r) = stage_resp.prev_rect() {
        let stage_r = Rect::new(
            r.x + 2.0,
            r.y + 2.0,
            (r.w - 4.0).max(1.0),
            (r.h - 22.0).max(1.0),
        );

        let norm = [
            (stage_r.x / vw.max(1.0)).clamp(0.0, 1.0),
            (stage_r.y / vh.max(1.0)).clamp(0.0, 1.0),
            (stage_r.w / vw.max(1.0)).clamp(0.0, 1.0),
            (stage_r.h / vh.max(1.0)).clamp(0.0, 1.0),
        ];

        let (rect_slot, last_sync, target_slot, drag_slot) = if surface_id == 0 {
            (
                &mut state.main_menu.aas_preview_rect,
                &mut state.main_menu.aas_last_preview_sync,
                &mut state.main_menu.aas_preview_target,
                &mut state.main_menu.aas_preview_dragging,
            )
        } else {
            (
                &mut state.quick.avatar_preview_rect,
                &mut state.quick.last_avatar_preview_sync,
                &mut state.quick.avatar_preview_target,
                &mut state.quick.avatar_preview_dragging,
            )
        };

        *rect_slot = Some([stage_r.x, stage_r.y, stage_r.w, stage_r.h]);

        let rect_changed = last_sync
            .map(|prev| {
                prev.iter()
                    .zip(norm.iter())
                    .any(|(a, b)| (a - b).abs() > 0.002)
            })
            .unwrap_or(true);
        let target_changed = target_slot.as_str() != target;

        if rect_changed || target_changed {
            *last_sync = Some(norm);
            *target_slot = target.to_owned();
            actions.push(UiAction::SyncAvatarPreview {
                surface_id,
                active: true,
                target: target.to_owned(),
                x: norm[0],
                y: norm[1],
                w: norm[2],
                h: norm[3],
            });
        }

        let g = ui.interact(ui.id(drag_id), stage_r);
        if g.dragging {
            *drag_slot = true;
            let delta_norm = g.delta[0] / stage_r.w.max(1.0);
            actions.push(UiAction::AvatarPreviewRotate {
                delta: delta_norm,
                is_dragging: true,
            });
        } else if *drag_slot {
            *drag_slot = false;
            actions.push(UiAction::AvatarPreviewRotate {
                delta: 0.0,
                is_dragging: false,
            });
        }
    }
}

/// Renders the beta-aligned 3-column Advanced Avatar Settings page:
/// Left: Live 3D Avatar Preview turntable + Auto Apply / Apply / Discard controls.
/// Middle: Profile list with Default, active/staged indicators, Edit mode (reorder/save/delete), and Add New Profile.
/// Right: Scrollable parameter controls reflecting staged values when Auto Apply is off.
pub fn render_avatar_settings_page(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let entries = std::mem::take(&mut state.host.avatar_settings.entries);
    let profiles = std::mem::take(&mut state.host.avatar_settings.profiles);
    let auto_apply = state.host.avatar_settings.auto_apply;
    let has_staged = state.host.avatar_settings.has_staged;
    let current_profile = state.host.avatar_settings.current_profile.clone();
    let staged_profile = state.host.avatar_settings.staged_profile.clone();
    let active_profile_display = if !staged_profile.is_empty() {
        staged_profile.as_str()
    } else if current_profile.is_empty() {
        "default"
    } else {
        current_profile.as_str()
    };
    let is_vr = state.host.is_vr;

    ui.row(|ui| {
        // =====================================================================
        // COLUMN 1: LIVE 3D AVATAR PREVIEW TURNTABLE + STAGING ACTIONS
        // =====================================================================
        ui.col(|ui| {
            // Top bar: Back to Home + Preview title
            ui.row(|ui| {
                if ui
                    .tap_btn_with("mm_aas_back", |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::BACK, 14.0).fg(TEXT_PRIMARY);
                            let b = crate::i18n::t("common.back");
                            ui.txt(b.as_ref()).sz(crate::theme::fs(11.0)).semibold().fg(TEXT_PRIMARY);
                        })
                        .center()
                        .gap(3.0);
                    })
                    .px(9.0)
                    .py(5.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.5, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    crate::main_menu::nav_go_back(state, "home", actions);
                }

                let ap = crate::i18n::t("aas.avatar_preview");
                ui.txt(ap.as_ref())
                    .sz(crate::theme::fs(12.0))
                    .bold()
                    .fg(TEXT_PRIMARY)
                    .align(TextAlign::Right)
                    .grow(1.0);
            })
            .align_center()
            .gap(6.0);

            render_avatar_turntable_stage(
                ui,
                state,
                0,
                "local",
                "mm_aas_preview_drag",
                "",
                accent,
                actions,
            );

            // Apply / Discard staged changes controls
            ui.row(|ui| {
                let apply_bg = if has_staged {
                    crate::theme::tint_bg(EMERALD, 64)
                } else {
                    tile_idle_bg()
                };
                let apply_bd = if has_staged {
                    tint_alpha(EMERALD, 210)
                } else {
                    border_subtle()
                };
                if ui
                    .tap_btn_with("mm_aas_apply_staged", |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::CHECK, 14.0)
                                .fg(if has_staged { EMERALD } else { TEXT_DIM });
                            ui.txt(if has_staged {
                                "Apply Changes"
                            } else {
                                "Up to Date"
                            })
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(if has_staged { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .center()
                        .gap(5.0)
                        .grow(1.0);
                    })
                    .grow(1.0)
                    .py(7.0)
                    .bg(apply_bg)
                    .hover_bg(if has_staged {
                        crate::theme::tint_bg(EMERALD, 90)
                    } else {
                        tile_idle_hover()
                    })
                    .bd(1.0, apply_bd)
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                    && has_staged
                {
                    push_click(actions);
                    actions.push(UiAction::AvatarApplyStaged);
                }

                if has_staged
                    && ui
                        .tap_btn_with("mm_aas_discard_staged", |ui| {
                            icons::icon(ui, icons::CLOSE, 14.0).fg(AMBER);
                        })
                        .center()
                        .px(9.0)
                        .py(7.0)
                        .bg(crate::theme::tint_bg(AMBER, 42))
                        .hover_bg(crate::theme::tint_bg(AMBER, 70))
                        .bd(1.0, tint_alpha(AMBER, 175))
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::AvatarDiscardStaged);
                }
            })
            .gap(6.0);

            // Auto Apply Changes toggle row
            if ui
                .tap_btn_with("mm_aas_auto_apply", |ui| {
                    ui.row(|ui| {
                        let aa = crate::i18n::t("aas.auto_apply");
                        ui.txt(aa.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                        let on_off = if auto_apply {
                            crate::i18n::t("common.on")
                        } else {
                            crate::i18n::t("common.off")
                        };
                        ui.txt(on_off.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .fg(if auto_apply { EMERALD } else { TEXT_MUTED })
                            .bg(if auto_apply {
                                crate::theme::tint_bg(EMERALD, 42)
                            } else {
                                card_inner_bg()
                            })
                            .bd(
                                1.0,
                                if auto_apply {
                                    tint_alpha(EMERALD, 180)
                                } else {
                                    border_subtle()
                                },
                            )
                            .px(7.0)
                            .py(2.0)
                            .bevel_rounded(4.5, 1.2);
                    })
                    .align_center()
                    .gap(6.0)
                    .grow(1.0);
                })
                .px(9.0)
                .py(6.0)
                .bg(card_inner_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::AvatarSetAutoApply {
                    enabled: !auto_apply,
                });
            }
        })
        .w(258.0)
        .p(10.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        // =====================================================================
        // COLUMN 2: PROFILES PANEL (DEFAULT + SAVED + EDIT/REORDER + ADD NEW)
        // =====================================================================
        let edit_mode = state.main_menu.aas_profile_edit_mode;
        if edit_mode {
            let target = profiles
                .iter()
                .find(|profile| **profile == state.main_menu.aas_profile_editor_target)
                .cloned()
                .or_else(|| {
                    profiles
                        .iter()
                        .find(|profile| **profile == active_profile_display)
                        .cloned()
                })
                .or_else(|| profiles.first().cloned())
                .unwrap_or_default();
            if state.main_menu.aas_profile_editor_target != target {
                state.main_menu.aas_profile_editor_target = target;
            }
        }
        ui.col(|ui| {
            ui.row(|ui| {
                ui.txt("Profiles")
                    .sz(crate::theme::fs(13.0))
                    .bold()
                    .fg(TEXT_PRIMARY)
                    .grow(1.0);

                if ui
                    .tap_btn_with("mm_aas_prof_edit", |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::EDIT, 13.0)
                                .fg(if edit_mode { accent } else { TEXT_MUTED });
                            ui.txt(if edit_mode { "Done" } else { "Edit" })
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(if edit_mode { TEXT_PRIMARY } else { TEXT_MUTED });
                        })
                        .center()
                        .gap(4.0);
                    })
                    .px(10.0)
                    .py(6.0)
                    .bg(if edit_mode {
                        crate::theme::tint_bg(accent, 48)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if edit_mode { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(5.0, 1.2)
                    .clicked()
                {
                    push_click(actions);
                    let next_edit_mode = !edit_mode;
                    state.main_menu.aas_profile_edit_mode = next_edit_mode;
                    if next_edit_mode {
                        state.main_menu.aas_profile_editor_target =
                            if profiles.iter().any(|profile| profile == active_profile_display) {
                                active_profile_display.to_owned()
                            } else {
                                profiles.first().cloned().unwrap_or_default()
                            };
                    }
                }
            })
            .align_center()
            .gap(6.0);

            ui.scroll("mm_aas_profiles_scroll", |ui| {
                let default_selected = active_profile_display.eq_ignore_ascii_case("default");
                if ui
                    .tap_btn_with("mm_aas_prof_default", |ui| {
                        ui.row(|ui| {
                            ui.txt("Default")
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(if default_selected {
                                    TEXT_PRIMARY
                                } else {
                                    TEXT_MUTED
                                })
                                .grow(1.0);
                            if default_selected {
                                ui.txt(if !staged_profile.is_empty() {
                                    "STAGED"
                                } else {
                                    "ACTIVE"
                                })
                                .sz(crate::theme::fs(11.0))
                                .bold()
                                .fg(if !staged_profile.is_empty() {
                                    AMBER
                                } else {
                                    accent
                                });
                            }
                        })
                        .align_center()
                        .gap(4.0)
                        .grow(1.0);
                    })
                    .px(9.0)
                    .py(8.0)
                    .bg(if default_selected {
                        crate::theme::tint_bg(accent, 42)
                    } else {
                        card_inner_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if default_selected { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                    && !edit_mode
                {
                    push_click(actions);
                    actions.push(UiAction::AvatarLoadProfile {
                        profile: String::from("default"),
                        mode: String::new(),
                    });
                }

                for (idx, prof) in profiles.iter().enumerate() {
                    let is_selected = active_profile_display == prof.as_str();
                    let is_staged_this = !staged_profile.is_empty() && staged_profile == *prof;
                    let editor_selected =
                        edit_mode && state.main_menu.aas_profile_editor_target == *prof;
                    let highlighted = if edit_mode {
                        editor_selected
                    } else {
                        is_selected
                    };

                    if ui
                        .tap_btn_with(&format!("mm_aas_prof_item_{idx}"), |ui| {
                            ui.col(|ui| {
                                ui.row(|ui| {
                                    ui.txt(prof)
                                        .sz(crate::theme::fs(11.5))
                                        .semibold()
                                        .fg(if highlighted {
                                            TEXT_PRIMARY
                                        } else {
                                            TEXT_MUTED
                                        })
                                        .ellipsis()
                                        .grow(1.0);
                                    if is_selected && !edit_mode {
                                        ui.txt(if is_staged_this { "STAGED" } else { "ACTIVE" })
                                            .sz(crate::theme::fs(11.0))
                                            .bold()
                                            .fg(if is_staged_this { AMBER } else { accent });
                                    }
                                })
                                .align_center()
                                .gap(5.0)
                                .grow(1.0);

                                if edit_mode && editor_selected {
                                    ui.txt("Selected for editing")
                                        .sz(crate::theme::fs(11.0))
                                        .fg(accent);
                                }
                            })
                            .gap(2.0)
                            .grow(1.0);
                        })
                        .w_frac(1.0)
                        .px(10.0)
                        .py(7.0)
                        .bg(if highlighted {
                            crate::theme::tint_bg(accent, 42)
                        } else {
                            card_inner_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, if highlighted { tint_alpha(accent, 175) } else { border_subtle() })
                        .bevel_rounded(6.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        if edit_mode {
                            state.main_menu.aas_profile_editor_target = prof.clone();
                        } else {
                            actions.push(UiAction::AvatarLoadProfile {
                                profile: prof.clone(),
                                mode: String::new(),
                            });
                        }
                    }
                }
            })
            .grow(1.0)
            .gap(5.0);

            if edit_mode {
                let selected = profiles
                    .iter()
                    .position(|profile| profile == &state.main_menu.aas_profile_editor_target)
                    .or_else(|| {
                        profiles
                            .iter()
                            .position(|profile| profile == active_profile_display)
                    })
                    .or_else(|| (!profiles.is_empty()).then_some(0));

                ui.col(|ui| {
                    ui.row(|ui| {
                        ui.txt("Selected Preset")
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .fg(TEXT_MUTED)
                            .grow(1.0);
                    })
                    .align_center()
                    .gap(5.0);

                    if let Some(idx) = selected {
                        let profile = profiles[idx].as_str();
                        ui.txt(profile)
                            .sz(crate::theme::fs(12.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis();

                        if ui
                            .tap_btn_with("mm_aas_prof_save_selected", |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icons::SAVE, 14.0).fg(EMERALD);
                                    ui.col(|ui| {
                                        ui.txt("Save Current to Preset")
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                        ui.txt("Updates the current avatar settings")
                                            .sz(crate::theme::fs(11.0))
                                            .fg(TEXT_MUTED);
                                    })
                                    .gap(1.0)
                                    .grow(1.0);
                                })
                                .align_center()
                                .gap(7.0)
                                .grow(1.0);
                            })
                            .w_frac(1.0)
                            .px(9.0)
                            .py(8.0)
                            .bg(crate::theme::tint_bg(EMERALD, 38))
                            .hover_bg(crate::theme::tint_bg(EMERALD, 68))
                            .bd(1.0, tint_alpha(EMERALD, 165))
                            .bevel_rounded(6.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::AvatarSaveProfile {
                                profile: profiles[idx].clone(),
                            });
                        }

                        ui.row(|ui| {
                            let up_enabled = idx > 0;
                            if ui
                                .tap_btn_with("mm_aas_prof_move_up", |ui| {
                                    ui.txt("Move Up")
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(if up_enabled { TEXT_PRIMARY } else { TEXT_DIM })
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(7.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(5.5, 1.3)
                                .opacity(if up_enabled { 1.0 } else { 0.5 })
                                .clicked()
                                && up_enabled
                            {
                                push_click(actions);
                                let mut reordered = profiles.clone();
                                reordered.swap(idx - 1, idx);
                                actions.push(UiAction::AvatarReorderProfiles {
                                    profiles: reordered,
                                });
                            }

                            let down_enabled = idx + 1 < profiles.len();
                            if ui
                                .tap_btn_with("mm_aas_prof_move_down", |ui| {
                                    ui.txt("Move Down")
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(if down_enabled {
                                            TEXT_PRIMARY
                                        } else {
                                            TEXT_DIM
                                        })
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(7.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(5.5, 1.3)
                                .opacity(if down_enabled { 1.0 } else { 0.5 })
                                .clicked()
                                && down_enabled
                            {
                                push_click(actions);
                                let mut reordered = profiles.clone();
                                reordered.swap(idx, idx + 1);
                                actions.push(UiAction::AvatarReorderProfiles {
                                    profiles: reordered,
                                });
                            }
                        })
                        .gap(5.0);

                        if ui
                            .tap_btn_with("mm_aas_prof_delete_selected", |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icons::TRASH, 13.0).fg(RED);
                                    ui.txt("Delete Preset")
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(RED)
                                        .grow(1.0);
                                })
                                .align_center()
                                .gap(6.0)
                                .grow(1.0);
                            })
                            .w_frac(1.0)
                            .px(8.0)
                            .py(7.0)
                            .bg(crate::theme::tint_bg(RED, 28))
                            .hover_bg(crate::theme::tint_bg(RED, 52))
                            .bd(1.0, tint_alpha(RED, 135))
                            .bevel_rounded(5.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::AvatarDeleteProfile {
                                profile: profiles[idx].clone(),
                            });
                            state.main_menu.aas_profile_editor_target.clear();
                        }
                    } else {
                        ui.txt("Create a preset below, then select it here to save, reorder, or delete.")
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_MUTED)
                            .wrap();
                    }
                })
                .w_frac(1.0)
                .p(9.0)
                .gap(7.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(7.0, 1.3);
            } else {
                ui.col(|ui| {
                    ui.txt("Save a new preset")
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .fg(TEXT_PRIMARY);
                    ui.txt("Captures the current avatar settings.")
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .wrap();

                    let mut inp_resp = ui
                        .input(
                            "mm_aas_new_profile",
                            &mut state.main_menu.aas_new_profile_input,
                        ).sz(crate::theme::fs(12.0)).min_h(crate::theme::hit())
                        .placeholder("Preset name (max 12)")
                        .w_frac(1.0)
                        .px(9.0)
                        .py(7.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.0, 1.2);

                    if is_vr && inp_resp.clicked() {
                        actions.push(UiAction::OpenVirtualKeyboard {
                            surface_id: 0,
                            field_id: String::from("mm_aas_new_profile"),
                            initial_text: state.main_menu.aas_new_profile_input.text(),
                            title: String::from("New Avatar Profile"),
                            placeholder: String::from("Profile name..."),
                            max_len: 12,
                            hidden: false,
                        });
                    }

                    let draft: String = state
                        .main_menu
                        .aas_new_profile_input
                        .text()
                        .trim()
                        .chars()
                        .take(12)
                        .collect();
                    let can_save = !draft.is_empty() && !draft.eq_ignore_ascii_case("default");
                    if ui
                        .tap_btn_with("mm_aas_prof_add", |ui| {
                            ui.row(|ui| {
                                icons::icon(ui, icons::ADD, 14.0)
                                    .fg(if can_save { accent } else { TEXT_DIM });
                                ui.txt("Save Preset")
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(if can_save { TEXT_PRIMARY } else { TEXT_MUTED });
                            })
                            .center()
                            .gap(5.0)
                            .grow(1.0);
                        })
                        .w_frac(1.0)
                        .py(9.0)
                        .bg(if can_save {
                            crate::theme::tint_bg(accent, 42)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(if can_save {
                            crate::theme::tint_bg(accent, 72)
                        } else {
                            tile_idle_hover()
                        })
                        .bd(1.0, if can_save { tint_alpha(accent, 175) } else { border_subtle() })
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                        && can_save
                    {
                        push_click(actions);
                        actions.push(UiAction::AvatarSaveProfile { profile: draft });
                        state.main_menu.aas_new_profile_input = lumenic::TextEditState::new();
                    }
                })
                .w_frac(1.0)
                .p(9.0)
                .gap(6.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(7.0, 1.3);
            }
        })
        .w(264.0)
        .p(10.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        // =====================================================================
        // COLUMN 3: ADVANCED PARAMETER CONTROLS GRID
        // =====================================================================
        ui.col(|ui| {
            // Header bar
            ui.row(|ui| {
                icons::icon(ui, icons::SLIDERS, 16.0).fg(accent);
                let aas_hdr = crate::i18n::t("mm.tool.avatar_settings");
                ui.txt(&format!("{} ({})", aas_hdr.as_ref(), entries.len()))
                    .sz(crate::theme::fs(14.0))
                    .bold()
                    .fg(TEXT_PRIMARY)
                    .grow(1.0);

                if !auto_apply && has_staged {
                    let sp = crate::i18n::t("aas.staged_preview");
                    ui.txt(sp.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .fg(AMBER)
                        .bg(crate::theme::tint_bg(AMBER, 34))
                        .bd(1.0, tint_alpha(AMBER, 150))
                        .px(7.0)
                        .py(2.5)
                        .bevel_rounded(4.5, 1.2);
                }

                if ui
                    .tap_btn_with("mm_aas_reset_def", |ui| {
                        let rd = crate::i18n::t("aas.reset_defaults");
                        ui.txt(rd.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .px(9.0)
                    .py(5.0)
                    .bg(crate::theme::tint_bg(accent, 38))
                    .hover_bg(crate::theme::tint_bg(accent, 68))
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.5, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::AvatarResetDefaults);
                }
            })
            .align_center()
            .gap(7.0);

            // Pinned full-width Global Avatar Height bar (GS2 UniversalScaling)
            {
                let cur_h = state.host.avatar_settings.avatar_height.max(0.05);
                let init_h = state.host.avatar_settings.initial_height.max(0.05);
                let min_h = state.host.avatar_settings.scale_min.max(0.05);
                let max_h = state.host.avatar_settings.scale_max.max(min_h + 0.05);
                let allowed = state.host.avatar_settings.scaling_allowed;
                let mult = cur_h / init_h;

                ui.col(|ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::AVATAR, 14.0).fg(if allowed { accent } else { AMBER });
                        let gh = crate::i18n::t("aas.global_height");
                        ui.txt(gh.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);

                        if !allowed {
                            let lbw = crate::i18n::t("aas.locked_by_world");
                            ui.txt(lbw.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .bold()
                                .fg(AMBER)
                                .bg(crate::theme::tint_bg(AMBER, 34))
                                .bd(1.0, tint_alpha(AMBER, 150))
                                .px(6.0)
                                .py(2.0)
                                .bevel_rounded(4.0, 1.2);
                        } else {
                            ui.txt(&format!("{cur_h:.2}m ({mult:.2}x)"))
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(accent)
                                .bg(crate::theme::tint_bg(accent, 30))
                                .bd(1.0, border_subtle())
                                .px(7.0)
                                .py(2.0)
                                .bevel_rounded(4.5, 1.2);

                            if ui
                                .tap_btn_with("mm_aas_reset_height", |ui| {
                                    ui.txt(&format!("Reset ({init_h:.2}m)"))
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(TEXT_PRIMARY);
                                })
                                .px(7.5)
                                .py(3.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(4.5, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state
                                    .main_menu
                                    .avatar_sliders
                                    .insert(String::from("__universal_height"), (init_h, init_h));
                                actions.push(UiAction::AvatarResetHeight);
                            }
                        }
                    })
                    .align_center()
                    .gap(6.0);

                    if allowed {
                        let (cur_s, last_s) = state
                            .main_menu
                            .avatar_sliders
                            .entry(String::from("__universal_height"))
                            .or_insert((cur_h, cur_h));
                        if (*last_s - cur_h).abs() > 0.005 {
                            *cur_s = cur_h;
                            *last_s = cur_h;
                        }
                        let mut h_val = cur_s.clamp(min_h, max_h);
                        let h_txt = format!("{h_val:.2} m");
                        if crate::widgets::styled_slider(
                            ui,
                            "__universal_height",
                            "Height",
                            &h_txt,
                            &mut h_val,
                            min_h..=max_h,
                            accent,
                            true,
                            false,
                        )
                        .changed
                        {
                            *cur_s = h_val;
                            *last_s = h_val;
                            actions.push(UiAction::AvatarSetHeight { height: h_val });
                        }
                    }
                })
                .w_frac(1.0)
                .p(8.5)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(7.5, 1.4);

                ui.txt("Persisted globally by ChilloutVR. Worlds can still lock or clamp this range.")
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .px(2.0);
            }

            // Parameter grid
            if entries.is_empty() {
                ui.col(|ui| {
                    icons::icon(ui, icons::AVATAR, 34.0).fg(TEXT_DIM);
                    ui.txt("Current avatar has no Advanced Avatar Settings")
                        .sz(crate::theme::fs(13.0))
                        .semibold()
                        .fg(TEXT_MUTED);
                })
                .center()
                .grow(1.0)
                .gap(8.0);
            } else {
                let aas_rect = ui
                    .scroll("mm_aas_scroll", |ui| {
                        for chunk in entries.chunks(2) {
                            ui.row(|ui| {
                                for entry in chunk {
                                    render_param_card(ui, state, entry, accent, actions);
                                }
                                if chunk.len() == 1 {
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
                    "mm_aas_scroll",
                    "mm_aas_top",
                    aas_rect,
                    accent,
                    actions,
                );
            }
        })
        .grow(1.0)
        .h_frac(1.0)
        .p(11.0)
        .gap(9.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();
    })
    .grow(1.0)
    .gap(9.0);

    state.host.avatar_settings.entries = entries;
    state.host.avatar_settings.profiles = profiles;
}

#[allow(clippy::too_many_arguments)]
fn render_slider_axis(
    ui: &mut UiContext,
    state: &mut AppState,
    key: &str,
    label: &str,
    host_val: f32,
    min_v: f32,
    max_v: f32,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let safe_max = if max_v > min_v { max_v } else { min_v + 1.0 };
    let sliders = &mut state.main_menu.avatar_sliders;
    if !sliders.contains_key(key) {
        sliders.insert(key.to_owned(), (host_val, host_val));
    }
    let (cur, last_host) = sliders
        .get_mut(key)
        .expect("slider entry inserted above");
    if (*last_host - host_val).abs() > 0.001 {
        *cur = host_val;
        *last_host = host_val;
    }
    let mut v = cur.clamp(min_v, safe_max);
    let val_txt = format!("{v:.2}");
    if crate::widgets::styled_slider(
        ui,
        key,
        label,
        &val_txt,
        &mut v,
        min_v..=safe_max,
        accent,
        true,
        false,
    )
    .changed
    {
        *cur = v;
        *last_host = v;
        actions.push(UiAction::AvatarSetParam {
            param: key.to_owned(),
            value: v,
        });
    }
}

fn format_aas_number(v: f32) -> String {
    if !v.is_finite() {
        return String::from("0");
    }
    let rounded = (v * 10000.0).round() / 10000.0;
    let clean = if rounded == 0.0 { 0.0 } else { rounded };
    let s = format!("{clean:.4}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-0" {
        String::from("0")
    } else {
        trimmed.to_owned()
    }
}

#[allow(clippy::too_many_arguments)]
fn render_number_input_axis(
    ui: &mut UiContext,
    state: &mut AppState,
    key: &str,
    label: &str,
    host_val: f32,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let is_vr = state.host.is_vr;
    let (buf, last_host) = state
        .main_menu
        .avatar_inputs
        .entry(key.to_owned())
        .or_insert_with(|| (lumenic::TextEditState::with_text(&format_aas_number(host_val)), host_val));
    if (*last_host - host_val).abs() > 0.0001 {
        buf.set_text(&format_aas_number(host_val));
        *last_host = host_val;
    }

    let mut commit_val: Option<f32> = None;
    ui.row(|ui| {
        if !label.is_empty() {
            ui.txt(label)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(TEXT_MUTED)
                .min_w(16.0);
        }

        if ui
            .tap_btn_with(&format!("mm_aas_dec_{key}"), |ui| {
                icons::icon(ui, "remove", 13.0).fg(TEXT_PRIMARY);
            })
            .center()
            .bg(tile_idle_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2)
            .clicked()
        {
            let cur = buf.text().trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(host_val);
            commit_val = Some(cur - 1.0);
        }

        let inp_id = format!("mm_aas_num_{key}");
        let mut inp = ui
            .input(&inp_id, buf)
            .sz(crate::theme::fs(12.0))
            .min_h(crate::theme::hit())
            .bg(tile_idle_bg())
            .fg(TEXT_PRIMARY)
            .grow(1.0);
        let submitted = inp.submitted();
        if is_vr && inp.clicked() {
            actions.push(UiAction::OpenVirtualKeyboard {
                surface_id: 0,
                field_id: inp_id.clone(),
                initial_text: buf.text(),
                title: if label.is_empty() { key.to_owned() } else { label.to_owned() },
                placeholder: String::from("0"),
                max_len: 32,
                hidden: false,
            });
        }

        if ui
            .tap_btn_with(&format!("mm_aas_inc_{key}"), |ui| {
                icons::icon(ui, icons::ADD, 13.0).fg(TEXT_PRIMARY);
            })
            .center()
            .bg(tile_idle_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2)
            .clicked()
        {
            let cur = buf.text().trim().parse::<f32>().ok().filter(|v| v.is_finite()).unwrap_or(host_val);
            commit_val = Some(cur + 1.0);
        }

        let apply_clicked = ui
            .tap_btn_with(&format!("mm_aas_set_{key}"), |ui| {
                icons::icon(ui, icons::CHECK, 13.0).fg(accent);
            })
            .center()
            .bg(crate::theme::tint_bg(accent, 40))
            .hover_bg(crate::theme::tint_bg(accent, 72))
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2)
            .clicked();

        if submitted || apply_clicked {
            if let Ok(parsed) = buf.text().trim().parse::<f32>() {
                if parsed.is_finite() {
                    commit_val = Some(parsed);
                }
            }
        }
    })
    .align_center()
    .gap(5.0);

    if let Some(val) = commit_val {
        push_click(actions);
        buf.set_text(&format_aas_number(val));
        *last_host = val;
        actions.push(UiAction::AvatarSetParam {
            param: key.to_owned(),
            value: val,
        });
    }
}

fn render_param_card(
    ui: &mut UiContext,
    state: &mut AppState,
    entry: &AvatarSettingEntry,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.col(|ui| match entry.kind.as_str() {
        "toggle" => {
            let on = entry.val_x >= 0.5;
            ui.row(|ui| {
                ui.txt(&entry.name)
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis()
                    .grow(1.0);
                if ui
                    .tap_btn_with(&format!("mm_aas_tog_{}", entry.param), |ui| {
                        ui.txt(if on { "ON" } else { "OFF" })
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(if on { TEXT_PRIMARY } else { TEXT_MUTED })
                            .grow(1.0);
                    })
                    .w(54.0)
                    .py(5.0)
                    .bg(if on { crate::theme::tint_bg(EMERALD, 58) } else { tile_idle_bg() })
                    .hover_bg(tile_idle_hover())
                    .bd(
                        1.0,
                        if on {
                            tint_alpha(EMERALD, 195)
                        } else {
                            border_subtle()
                        },
                    )
                    .bevel_rounded(5.5, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::AvatarSetParam {
                        param: entry.param.clone(),
                        value: if on { 0.0 } else { 1.0 },
                    });
                }
            })
            .align_center()
            .gap(8.0);
        }
        "dropdown" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            let cur_idx = entry.val_x.round().max(0.0) as usize;
            let selected_label = entry
                .options
                .get(cur_idx)
                .map(String::as_str)
                .unwrap_or("Select an option");
            if ui
                .tap_btn_with(&format!("mm_aas_dd_{}", entry.param), |ui| {
                    ui.row(|ui| {
                        ui.txt(selected_label)
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis()
                            .grow(1.0);
                        icons::icon(ui, icons::CHEVRON_DOWN, 14.0).fg(accent);
                    })
                    .align_center()
                    .gap(6.0)
                    .grow(1.0);
                })
                .w_frac(1.0)
                .px(9.0)
                .py(7.0)
                .bg(crate::theme::tint_bg(accent, 32))
                .hover_bg(crate::theme::tint_bg(accent, 58))
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                let options = entry
                    .options
                    .iter()
                    .enumerate()
                    .map(|(idx, label)| crate::state::DropdownOption {
                        label: label.clone(),
                        action: UiAction::AvatarSetParam {
                            param: entry.param.clone(),
                            value: idx as f32,
                        },
                        selected: idx == cur_idx,
                    })
                    .collect();
                state.main_menu.active_dropdown = Some(crate::state::ActiveDropdown {
                    title: entry.name.clone(),
                    options,
                });
            }
        }
        "colorpicker" => {
            let swatch = Color::rgb(
                (entry.val_x.clamp(0.0, 1.0) * 255.0) as u8,
                (entry.val_y.clamp(0.0, 1.0) * 255.0) as u8,
                (entry.val_z.clamp(0.0, 1.0) * 255.0) as u8,
            );
            ui.row(|ui| {
                ui.txt(&entry.name)
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis()
                    .grow(1.0);
                ui.col(|_| {})
                    .w(28.0)
                    .h(16.0)
                    .bg(swatch)
                    .bd(1.0, border_subtle())
                    .bevel_rounded(4.0, 1.3);
            })
            .align_center()
            .gap(6.0);
            render_slider_axis(
                ui,
                state,
                &format!("{}-r", entry.param),
                "R",
                entry.val_x,
                0.0,
                1.0,
                Color::rgb(239, 68, 68),
                actions,
            );
            render_slider_axis(
                ui,
                state,
                &format!("{}-g", entry.param),
                "G",
                entry.val_y,
                0.0,
                1.0,
                EMERALD,
                actions,
            );
            render_slider_axis(
                ui,
                state,
                &format!("{}-b", entry.param),
                "B",
                entry.val_z,
                0.0,
                1.0,
                Color::rgb(59, 130, 246),
                actions,
            );
        }
        "joystick2d" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            render_slider_axis(
                ui,
                state,
                &format!("{}-x", entry.param),
                "X",
                entry.val_x,
                entry.min_x,
                entry.max_x,
                accent,
                actions,
            );
            render_slider_axis(
                ui,
                state,
                &format!("{}-y", entry.param),
                "Y",
                entry.val_y,
                entry.min_y,
                entry.max_y,
                accent,
                actions,
            );
        }
        "joystick3d" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            render_slider_axis(
                ui,
                state,
                &format!("{}-x", entry.param),
                "X",
                entry.val_x,
                entry.min_x,
                entry.max_x,
                accent,
                actions,
            );
            render_slider_axis(
                ui,
                state,
                &format!("{}-y", entry.param),
                "Y",
                entry.val_y,
                entry.min_y,
                entry.max_y,
                accent,
                actions,
            );
            render_slider_axis(
                ui,
                state,
                &format!("{}-z", entry.param),
                "Z",
                entry.val_z,
                entry.min_z,
                entry.max_z,
                accent,
                actions,
            );
        }
        "inputsingle" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            render_number_input_axis(
                ui,
                state,
                &entry.param,
                "",
                entry.val_x,
                accent,
                actions,
            );
        }
        "inputvector2" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            render_number_input_axis(
                ui,
                state,
                &format!("{}-x", entry.param),
                "X",
                entry.val_x,
                accent,
                actions,
            );
            render_number_input_axis(
                ui,
                state,
                &format!("{}-y", entry.param),
                "Y",
                entry.val_y,
                accent,
                actions,
            );
        }
        "inputvector3" => {
            ui.txt(&entry.name)
                .sz(crate::theme::fs(11.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .ellipsis();
            render_number_input_axis(
                ui,
                state,
                &format!("{}-x", entry.param),
                "X",
                entry.val_x,
                accent,
                actions,
            );
            render_number_input_axis(
                ui,
                state,
                &format!("{}-y", entry.param),
                "Y",
                entry.val_y,
                accent,
                actions,
            );
            render_number_input_axis(
                ui,
                state,
                &format!("{}-z", entry.param),
                "Z",
                entry.val_z,
                accent,
                actions,
            );
        }
        _ => {
            render_slider_axis(
                ui,
                state,
                &entry.param,
                &entry.name,
                entry.val_x,
                entry.min_x,
                entry.max_x,
                accent,
                actions,
            );
        }
    })
    .grow(1.0)
    .p(9.0)
    .gap(5.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(7.0, 1.3);
}
