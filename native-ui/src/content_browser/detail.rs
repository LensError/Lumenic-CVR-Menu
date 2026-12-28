use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, ImageFit, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, ContentDetailSnapshot, InstanceDetailSnapshot, UiAction};
use crate::theme::{
    push_click, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg, EMERALD, RED,
    SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};

pub(super) fn render_detail_view(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    if state.main_menu.share_modal_open && state.main_menu.share_modal_content_id != detail.id {
        state.main_menu.share_modal_open = false;
    }
    if state.main_menu.release_share_confirm && state.main_menu.share_modal_content_id != detail.id {
        state.main_menu.release_share_confirm = false;
    }
    if state.main_menu.cb_cat_picker_open && state.main_menu.cb_cat_picker_content_id != detail.id {
        state.main_menu.cb_cat_picker_open = false;
    }
    reset_detail_ui_state(state, &detail.id);

    let icon_p = match detail.kind.as_str() {
        "world" => icons::WORLD,
        "avatar" => icons::AVATAR,
        _ => icons::CUBE,
    };

    ui.col(|ui| {
        // Header bar with Back
        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_det_back", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::BACK, 14.0).fg(TEXT_PRIMARY);
                        let b = crate::i18n::t("common.back");
                        ui.txt(b.as_ref()).sz(crate::theme::fs(11.5)).semibold().fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(4.0);
                })
                .px(11.0)
                .py(6.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                let fallback = state.main_menu.active_tab.clone();
                crate::main_menu::nav_go_back(state, &fallback, actions);
            }

            icons::icon(ui, icon_p, 16.0).fg(accent);
            let title = if !detail.name.is_empty() {
                &detail.name
            } else if !detail.error.is_empty() {
                "Details Unavailable"
            } else {
                "Loading details..."
            };
            ui.txt(title)
                .sz(crate::theme::fs(15.0))
                .bold()
                .fg(TEXT_PRIMARY)
                .ellipsis()
                .grow(1.0);

            if !detail.loading && !detail.id.is_empty() {
                crate::widgets::copy_id_btn(
                    ui,
                    &mut state.main_gestures,
                    "mm_det_copy_id",
                    &detail.id,
                    accent,
                    actions,
                );
            }
        })
        .align_center()
        .px(12.0)
        .py(8.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.0, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        if detail.loading {
            ui.col(|ui| {
                icons::icon(ui, icon_p, 30.0).fg(accent);
                let ld = crate::i18n::t("cb.loading_details");
                ui.txt(ld.as_ref())
                    .sz(crate::theme::fs(13.0))
                    .semibold()
                    .fg(TEXT_MUTED);
            })
            .center()
            .grow(1.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
        } else if !detail.error.is_empty() {
            ui.col(|ui| {
                ui.txt(&detail.error).sz(crate::theme::fs(12.5)).fg(AMBER).wrap();
                if !detail.id.is_empty()
                    && crate::widgets::retry_btn(ui, "mm_det_retry", accent)
                {
                    push_click(actions);
                    actions.push(UiAction::ContentLoadDetail {
                        kind: detail.kind.clone(),
                        id: detail.id.clone(),
                    });
                }
            })
            .center()
            .grow(1.0)
            .gap(10.0)
            .p(16.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
        } else if detail.kind == "avatar" || detail.kind == "prop" {
            // =================================================================
            // OVERHAULED 2-COLUMN SHOWCASE LAYOUT FOR AVATARS & PROPS
            // =================================================================
            ui.row(|ui| {
                // --- LEFT SHOWCASE COLUMN (360px): SQUARE IMAGE OR LIVE 3D STUDIO + PRIMARY CTA ---
                ui.col(|ui| {
                    let modal_over_3d = (state.main_menu.share_modal_open
                        && state.main_menu.share_modal_content_id == detail.id)
                        || state.main_menu.cb_cat_picker_open
                        || state.main_menu.cb_create_cat_kind.is_some()
                        || state.main_menu.cb_delete_cat_confirm.is_some();
                    if detail.kind == "avatar" && detail.has_3d_preview && !modal_over_3d {
                        let avtr_target = format!("avatar:{}", detail.id);
                        ui.row(|ui| {
                            icons::icon(ui, icons::AVATAR, 14.0).fg(accent);
                            ui.txt("3D Avatar Studio")
                                .sz(crate::theme::fs(11.5))
                                .semibold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            ui.txt("Live")
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(EMERALD)
                                .px(6.0)
                                .py(2.0)
                                .bg(crate::theme::tint_bg(EMERALD, 28))
                                .bevel_rounded(4.0, 1.0);
                        })
                        .align_center()
                        .gap(6.0);

                        crate::avatar_settings_view::render_avatar_turntable_stage(
                            ui,
                            state,
                            0,
                            &avtr_target,
                            "mm_avtr_det_turntable_drag",
                            "",
                            accent,
                            actions,
                        );
                    } else {
                        if let Some(tex) = state.main_textures.get(&detail.image_key) {
                            ui.img(tex)
                                .w_frac(1.0)
                                .grow(1.0)
                                .min_h(120.0)
                                .fit(ImageFit::Cover)
                                .bevel_rounded(9.0, 1.6)
                                .bd(1.0, border_subtle());
                        } else {
                            ui.col(|ui| {
                                icons::icon(ui, icon_p, 48.0)
                                    .fg(Color::rgba(148, 163, 184, 75));
                            })
                            .center()
                            .w_frac(1.0)
                            .grow(1.0)
                            .min_h(120.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(9.0, 1.6);
                        }

                        if detail.kind == "avatar" {
                            ui.txt("3D Studio previews avatars worn in this instance")
                                .sz(crate::theme::fs(11.0))
                                .align(TextAlign::Center)
                                .fg(TEXT_DIM)
                                .wrap()
                                .w_frac(1.0);
                        }
                    }

                    // Primary CTA(s) pinned at bottom of left showcase
                    if !detail.can_use {
                        ui.row(|ui| {
                            ui.txt(if detail.kind == "avatar" {
                                "Private Avatar - No Access"
                            } else {
                                "Private Prop - No Access"
                            })
                            .sz(crate::theme::fs(11.5))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(TEXT_MUTED)
                            .grow(1.0);
                        })
                        .w_frac(1.0)
                        .py(10.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(7.5, 1.4);
                    } else if detail.kind == "avatar" {
                        ui.row(|ui| {
                            if ui
                                .tap_btn_with("mm_det_wear_av", |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::CHECK, 15.0).fg(EMERALD);
                                        ui.txt(if detail.is_current_avatar {
                                            "Wearing Avatar"
                                        } else {
                                            "Wear Avatar"
                                        })
                                        .sz(crate::theme::fs(12.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY);
                                    })
                                    .center()
                                    .grow(1.0)
                                    .gap(6.0);
                                })
                                .grow(1.0)
                                .py(10.0)
                                .bg(crate::theme::tint_bg(EMERALD, if detail.is_current_avatar { 30 } else { 52 }))
                                .hover_bg(crate::theme::tint_bg(EMERALD, 80))
                                .bd(1.5, tint_alpha(EMERALD, 195))
                                .bevel_rounded(7.5, 1.4)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::ContentWearAvatar {
                                    avatar_id: detail.id.clone(),
                                });
                            }

                            if detail.is_current_avatar
                                && ui
                                    .tap_btn_with("mm_det_open_aas", |ui| {
                                        ui.txt("Settings")
                                            .sz(crate::theme::fs(11.5))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .px(12.0)
                                    .py(10.0)
                                    .bg(tile_idle_bg())
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, border_subtle())
                                    .bevel_rounded(7.5, 1.4)
                                    .clicked()
                            {
                                push_click(actions);
                                crate::main_menu::push_nav_history(state);
                                actions.push(UiAction::ContentCloseDetail);
                                state.main_menu.active_tab = String::from("avatarSettings");
                            }
                        })
                        .gap(7.0);
                    } else {
                        if ui
                            .tap_btn_with("mm_det_spawn_prop", |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icons::CUBE, 15.0).fg(accent);
                                    ui.txt("Spawn Prop")
                                        .sz(crate::theme::fs(12.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY);
                                })
                                .center()
                                .grow(1.0)
                                .gap(6.0);
                            })
                            .w_frac(1.0)
                            .py(10.0)
                            .bg(crate::theme::tint_bg(accent, 52))
                            .hover_bg(crate::theme::tint_bg(accent, 85))
                            .bd(1.5, border_subtle())
                            .bevel_rounded(7.5, 1.4)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::ContentSpawnProp {
                                prop_id: detail.id.clone(),
                            });
                        }
                        let hint = crate::i18n::t("cb.spawn_cancel_hint");
                        ui.txt(hint.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .align(TextAlign::Center)
                            .fg(TEXT_DIM)
                            .wrap()
                            .w_frac(1.0);
                    }

                    // Pin to Quick Menu + Share / Remove Share actions
                    if !detail.id.is_empty() && detail.error.is_empty() {
                        let is_pinned = state.host.content.pinned_items.iter().any(|p| {
                            p.kind.eq_ignore_ascii_case(&detail.kind)
                                && p.id.eq_ignore_ascii_case(&detail.id)
                        });
                        let allow_pin = detail.kind == "world" || detail.can_use || is_pinned;
                        let is_shareable_kind =
                            detail.kind == "avatar" || detail.kind == "prop";
                        let allow_share = is_shareable_kind && detail.is_mine;
                        let allow_release =
                            is_shareable_kind && detail.is_shared && !detail.is_mine;
                        let has_side_action = allow_share || allow_release;
                        if allow_pin || has_side_action {
                            ui.row(|ui| {
                                if allow_pin
                                    && ui
                                        .tap_btn_with("mm_det_pin_btn", |ui| {
                                            ui.row(|ui| {
                                                icons::icon(ui, icons::PIN, 13.5).fg(if is_pinned {
                                                    accent
                                                } else {
                                                    TEXT_MUTED
                                                });
                                                ui.txt(if is_pinned {
                                                    "Pinned"
                                                } else if has_side_action {
                                                    "Pin"
                                                } else {
                                                    "Pin to Quick Menu"
                                                })
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(if is_pinned {
                                                    TEXT_PRIMARY
                                                } else {
                                                    TEXT_MUTED
                                                });
                                            })
                                            .center()
                                            .grow(1.0)
                                            .gap(5.0);
                                        })
                                        .grow(1.0)
                                        .py(7.5)
                                        .bg(if is_pinned {
                                            crate::theme::tint_bg(accent, 42)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, if is_pinned { tint_alpha(accent, 175) } else { border_subtle() })
                                        .bevel_rounded(6.5, 1.3)
                                        .clicked()
                                {
                                    push_click(actions);
                                    actions.push(UiAction::ContentTogglePin {
                                        kind: detail.kind.clone(),
                                        id: detail.id.clone(),
                                    });
                                }

                                if allow_share
                                    && ui
                                        .tap_btn_with("mm_det_share_btn", |ui| {
                                            ui.row(|ui| {
                                                icons::icon(ui, icons::SHARE, 13.5).fg(accent);
                                                let sh_lbl = crate::i18n::t("cb.share");
                                                ui.txt(sh_lbl.as_ref())
                                                    .sz(crate::theme::fs(11.0))
                                                    .semibold()
                                                    .fg(TEXT_PRIMARY);
                                            })
                                            .center()
                                            .grow(1.0)
                                            .gap(5.0);
                                        })
                                        .grow(1.0)
                                        .py(7.5)
                                        .bg(crate::theme::tint_bg(accent, 34))
                                        .hover_bg(crate::theme::tint_bg(accent, 64))
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(6.5, 1.3)
                                        .clicked()
                                {
                                    push_click(actions);
                                    state.main_menu.share_modal_open = true;
                                    state.main_menu.share_modal_content_id = detail.id.clone();
                                    state.main_menu.share_filter_input.set_text("");
                                    actions.push(UiAction::ContentLoadShares {
                                        kind: detail.kind.clone(),
                                        id: detail.id.clone(),
                                    });
                                }

                                if allow_release {
                                    let confirming = state.main_menu.release_share_confirm
                                        && state.main_menu.share_modal_content_id == detail.id;
                                    let rel_lbl = if detail.share_busy {
                                        crate::i18n::t("cb.removing_share")
                                    } else if confirming {
                                        crate::i18n::t("cb.confirm_remove_share")
                                    } else {
                                        crate::i18n::t("cb.remove_share")
                                    };
                                    if ui
                                        .tap_btn_with("mm_det_release_share_btn", |ui| {
                                            ui.row(|ui| {
                                                icons::icon(ui, icons::TRASH, 13.5).fg(RED);
                                                ui.txt(rel_lbl.as_ref())
                                                    .sz(crate::theme::fs(11.0))
                                                    .semibold()
                                                    .fg(if confirming { TEXT_PRIMARY } else { RED })
                                                    .ellipsis();
                                            })
                                            .center()
                                            .grow(1.0)
                                            .gap(5.0);
                                        })
                                        .grow(1.0)
                                        .py(7.5)
                                        .bg(if confirming {
                                            crate::theme::tint_bg(RED, 75)
                                        } else {
                                            crate::theme::tint_bg(RED, 22)
                                        })
                                        .hover_bg(crate::theme::tint_bg(RED, 65))
                                        .bd(
                                            1.0,
                                            if confirming {
                                                tint_alpha(RED, 210)
                                            } else {
                                                tint_alpha(RED, 110)
                                            },
                                        )
                                        .bevel_rounded(6.5, 1.3)
                                        .opacity(if detail.share_busy { 0.55 } else { 1.0 })
                                        .clicked()
                                        && !detail.share_busy
                                    {
                                        push_click(actions);
                                        if confirming {
                                            state.main_menu.release_share_confirm = false;
                                            actions.push(UiAction::ContentReleaseMyShare {
                                                kind: detail.kind.clone(),
                                                id: detail.id.clone(),
                                            });
                                        } else {
                                            state.main_menu.share_modal_content_id =
                                                detail.id.clone();
                                            state.main_menu.release_share_confirm = true;
                                        }
                                    }
                                }
                            })
                            .gap(6.0);
                        }

                        if allow_release && !detail.share_error.is_empty() {
                            ui.txt(&detail.share_error)
                                .sz(crate::theme::fs(11.0))
                                .fg(RED)
                                .wrap()
                                .w_frac(1.0);
                        }
                    }
                })
                .w(crate::theme::text_box(290.0))
                .h_frac(1.0)
                .p(11.0)
                .gap(9.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.5, 2.0)
                .shadow(14.0, SHADOW_CARD).card_glow();

                // --- RIGHT DETAILS COLUMN: AUTHOR + METADATA + DESCRIPTION + FAVORITES + DETAILS ---
                ui.scroll("mm_det_info_scroll", |ui| {
                    render_creator_card(ui, state, detail, accent, actions, "mm_det_author_card", 42.0);
                    render_detail_key_chips(ui, detail);
                    render_detail_description(ui, state, detail, accent, actions);
                    render_detail_categories_trigger(ui, state, detail, accent, actions);
                    render_detail_details_foldout(ui, state, detail, actions);
                })
                .min_h(crate::theme::hit())
                .grow(1.0)
                .h_frac(1.0)
                .p(12.0)
                .gap(9.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.5, 2.0)
                .shadow(14.0, SHADOW_CARD).card_glow();
            })
            .grow(1.0)
            .gap(9.0);
        } else {
            render_world_detail(ui, state, detail, icon_p, accent, actions);
        }
    })
    .grow(1.0)
    .gap(9.0);
}

const DESC_CLAMP_LINES: f32 = 3.0;
const DESC_LINE_H: f32 = 1.45;

fn reset_detail_ui_state(state: &mut AppState, detail_id: &str) {
    let mm = &mut state.main_menu;
    if mm.det_ui_id != detail_id {
        mm.det_ui_id = detail_id.to_string();
        mm.det_desc_expanded = false;
        mm.det_desc_overflow = false;
        mm.det_details_open = false;
        mm.det_inst_opts_open = false;
    }
}

fn detail_chip(ui: &mut UiContext, text: &str, fg: Color, bg: Color, bd: Color) {
    ui.txt(text)
        .sz(crate::theme::fs(11.0))
        .semibold()
        .fg(fg)
        .px(8.0)
        .py(3.5)
        .bg(bg)
        .bd(1.0, bd)
        .bevel_rounded(5.0, 1.2);
}

/// Up-front chips: visibility, file size and platforms. Dates, tags and the ID live in the Details foldout.
fn render_detail_key_chips(ui: &mut UiContext, detail: &ContentDetailSnapshot) {
    ui.row_wrap(|ui| {
        let (vis_key, vis_col) = if detail.is_public {
            ("common.public", EMERALD)
        } else if detail.is_shared {
            ("cb.shared_badge", Color::rgb(56, 189, 248))
        } else {
            ("common.private", TEXT_MUTED)
        };
        let vis = crate::i18n::t(vis_key);
        detail_chip(
            ui,
            vis.as_ref(),
            vis_col,
            crate::theme::tint_bg(vis_col, 28),
            tint_alpha(vis_col, 130),
        );
        if !detail.file_size_text.is_empty() {
            detail_chip(ui, &detail.file_size_text, TEXT_PRIMARY, tile_idle_bg(), border_subtle());
        }
        for plat in detail.platforms.iter().take(2) {
            detail_chip(ui, plat, TEXT_MUTED, tile_idle_bg(), border_subtle());
        }
    })
    .w_frac(1.0)
    .align_center()
    .gap(6.0);
}

fn render_creator_card(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
    id: &str,
    avatar: f32,
) {
    if detail.author_name.is_empty() {
        return;
    }
    if ui
        .tap_btn_with(id, |ui| {
            ui.row(|ui| {
                if let Some(tex) = state.main_textures.get(&detail.author_image_key) {
                    ui.img(tex)
                        .w(avatar)
                        .h(avatar)
                        .fit(ImageFit::Cover)
                        .hexagon_pointy()
                        .r(3.0)
                        .bd(1.5, border_subtle());
                } else {
                    let init = detail
                        .author_name
                        .chars()
                        .next()
                        .unwrap_or('C')
                        .to_uppercase()
                        .to_string();
                    ui.col(|ui| {
                        ui.txt(&init)
                            .sz(crate::theme::fs(13.5))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(accent);
                    })
                    .center()
                    .w(avatar)
                    .h(avatar)
                    .bg(crate::theme::tint_bg(accent, 28))
                    .bd(1.5, border_subtle())
                    .hexagon_pointy()
                    .r(3.0);
                }

                ui.col(|ui| {
                    let cr = crate::i18n::t("cb.creator");
                    ui.txt(cr.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_DIM);
                    ui.txt(&detail.author_name)
                        .sz(crate::theme::fs(12.5))
                        .bold()
                        .fg(TEXT_PRIMARY)
                        .wrap();
                })
                .gap(1.0)
                .grow(1.0);

                if !detail.author_id.is_empty() {
                    ui.row(|ui| {
                        let vp = crate::i18n::t("cb.view_profile");
                        ui.txt(vp.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_MUTED);
                        icons::icon(ui, icons::CHEVRON_RIGHT, 12.0).fg(TEXT_DIM);
                    })
                    .align_center()
                    .gap(3.0);
                }
            })
            .align_center()
            .gap(9.0)
            .grow(1.0);
        })
        .w_frac(1.0)
        .p(7.5)
        .bg(card_inner_bg())
        .hover_bg(tile_idle_hover())
        .bd(1.0, border_subtle())
        .bevel_rounded(7.5, 1.3)
        .clicked()
        && !detail.author_id.is_empty()
    {
        push_click(actions);
        crate::main_menu::push_nav_history(state);
        state.main_menu.user_detail_tab = 0;
        actions.push(UiAction::ContentCloseDetail);
        actions.push(UiAction::SocialLoadUserDetail {
            user_id: detail.author_id.clone(),
        });
    }
}

/// Description clamped to `DESC_CLAMP_LINES` with an in-place Show more / Show less foldout.
fn render_detail_description(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let empty = detail.description.trim().is_empty();
    let expanded = state.main_menu.det_desc_expanded && !empty;
    let has_toggle = !empty && (expanded || state.main_menu.det_desc_overflow);
    let clamp_h = (crate::theme::fs(12.0) * DESC_LINE_H * DESC_CLAMP_LINES).ceil();
    let mut toggled = false;
    let mut text_h: Option<f32> = None;
    ui.col(|ui| {
        ui.row(|ui| {
            let lbl = crate::i18n::t("cb.description");
            ui.txt(lbl.as_ref())
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(TEXT_DIM)
                .grow(1.0);
            if has_toggle {
                let key = if expanded { "cb.show_less" } else { "cb.show_more" };
                toggled = ui
                    .tap_btn_with("mm_det_desc_toggle", |ui| {
                        ui.row(|ui| {
                            ui.txt(crate::i18n::t(key).as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(accent);
                            icons::icon(
                                ui,
                                if expanded { "expand_less" } else { "expand_more" },
                                15.0,
                            )
                            .fg(accent);
                        })
                        .center()
                        .gap(3.0);
                    })
                    .px(8.0)
                    .bg(Color::TRANSPARENT)
                    .hover_bg(tile_idle_hover())
                    .borderless()
                    .bevel_rounded(6.0, 1.2)
                    .clicked();
            }
        })
        .align_center()
        .gap(6.0);

        if empty {
            let nd = crate::i18n::t("cb.no_description");
            ui.txt(nd.as_ref())
                .sz(crate::theme::fs(12.0))
                .fg(TEXT_DIM)
                .wrap();
        } else {
            let mut body_text = |ui: &mut UiContext| {
                text_h = ui
                    .txt(&detail.description)
                    .sz(crate::theme::fs(12.0))
                    .line_height(DESC_LINE_H)
                    .fg(TEXT_MUTED)
                    .wrap()
                    .w_frac(1.0)
                    .prev_rect()
                    .map(|r| r.h);
            };
            if expanded || !state.main_menu.det_desc_overflow {
                ui.col(body_text).w_frac(1.0);
            } else {
                // A scrollbar-less scroll window is the clamp: it clips like `.clip()` but the
                // clipping stays visible to hit-testing and the layout audit.
                ui.scroll("mm_det_desc_clamp", |ui| body_text(ui))
                    .w_frac(1.0)
                    .h(clamp_h)
                    .min_h(crate::theme::hit())
                    .no_scrollbar();
            }
        }
    })
    .w_frac(1.0)
    .px(10.0)
    .pt(if has_toggle { 2.0 } else { 9.0 })
    .pb(10.0)
    .gap(if has_toggle { 0.0 } else { 5.0 })
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.5, 1.5);

    if let Some(h) = text_h {
        state.main_menu.det_desc_overflow = h > clamp_h + 1.0;
    }
    if toggled {
        push_click(actions);
        state.main_menu.det_desc_expanded = !expanded;
    }
}

/// Collapsible secondary metadata: upload/update dates, tags and the content ID.
fn render_detail_details_foldout(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    actions: &mut Vec<UiAction>,
) {
    let open = state.main_menu.det_details_open;
    let mut toggled = false;
    ui.col(|ui| {
        toggled = ui
            .tap_btn_with("mm_det_details_toggle", |ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::INFO, 15.0).fg(TEXT_MUTED);
                    let dl = crate::i18n::t("cb.details");
                    ui.txt(dl.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                    icons::icon(ui, if open { "expand_less" } else { "expand_more" }, 17.0)
                        .fg(TEXT_MUTED);
                })
                .align_center()
                .gap(7.0)
                .grow(1.0);
            })
            .w_frac(1.0)
            .px(10.0)
            .bg(Color::TRANSPARENT)
            .hover_bg(tile_idle_hover())
            .borderless()
            .bevel_rounded(8.0, 1.4)
            .clicked();

        if open {
            ui.col(|ui| {
                if !detail.uploaded_at.is_empty() {
                    let l = crate::i18n::t("cb.uploaded");
                    crate::widgets::info_stat_row(ui, l.as_ref(), &detail.uploaded_at, TEXT_PRIMARY, 10.0);
                }
                if !detail.updated_at.is_empty() && detail.updated_at != detail.uploaded_at {
                    let l = crate::i18n::t("cb.updated");
                    crate::widgets::info_stat_row(ui, l.as_ref(), &detail.updated_at, TEXT_PRIMARY, 10.0);
                }
                if !detail.tags.is_empty() {
                    ui.row(|ui| {
                        let l = crate::i18n::t("cb.tags");
                        ui.txt(l.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .fg(TEXT_MUTED);
                        ui.row_wrap(|ui| {
                            for tag in &detail.tags {
                                detail_chip(
                                    ui,
                                    tag,
                                    AMBER,
                                    crate::theme::tint_bg(AMBER, 26),
                                    tint_alpha(AMBER, 125),
                                );
                            }
                        })
                        .grow(1.0)
                        .gap(5.0);
                    })
                    .align_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(6.0)
                    .bg(card_inner_bg())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.0, 1.3);
                }
                if !detail.id.is_empty() {
                    let l = crate::i18n::t("cb.content_id");
                    crate::widgets::info_stat_row(ui, l.as_ref(), &detail.id, TEXT_MUTED, 10.0);
                }
            })
            .w_frac(1.0)
            .px(8.0)
            .pb(8.0)
            .gap(5.0);
        }
    })
    .w_frac(1.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.5, 1.5);

    if toggled {
        push_click(actions);
        state.main_menu.det_details_open = !open;
    }
}

/// Banner height shrinks as text grows so the info and actions below keep their room.
fn world_banner_h() -> f32 {
    (212.0 / crate::theme::font_scale().max(0.1)).clamp(130.0, 190.0)
}

fn render_world_media(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    icon_p: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let banner_h = world_banner_h();
    let has_pano = detail.kind == "world" && !detail.pano_url.is_empty();
    let use_pano = has_pano
        && state.main_menu.world_pano_enabled
        && !state.main_menu.det_inst_opts_open
        && !crate::main_menu::has_active_modal(state);

    if use_pano {
        let [vw, vh] = ui.viewport_size();
        let pano_target = format!("worldpano:{}", detail.pano_url);
        let mut stage_rect: Option<lumenic::Rect> = None;
        let mut to_2d = false;
        ui.col(|ui| {
            ui.row(|ui| {
                icons::icon(ui, "360", 16.0).fg(accent);
                let hint = crate::i18n::t("cb.pano_drag_hint");
                ui.txt(hint.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_MUTED)
                    .wrap()
                    .grow(1.0);
                to_2d = ui
                    .tap_btn_with("mm_det_pano_toggle_2d", |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, "image", 15.0).fg(TEXT_PRIMARY);
                            let l = crate::i18n::t("cb.view_2d");
                            ui.txt(l.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        })
                        .center()
                        .gap(5.0);
                    })
                    .px(11.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(6.0, 1.3)
                    .clicked();
            })
            .align_center()
            .gap(7.0);

            stage_rect = ui
                .col(|_| {})
                .w_frac(1.0)
                .h(banner_h)
                .bg_radial(Color::rgb(26, 36, 54), Color::rgb(10, 14, 22))
                .bd(1.0, border_subtle())
                .bevel_rounded(8.0, 1.3)
                .prev_rect();
        })
        .w_frac(1.0)
        .gap(6.0);

        if to_2d {
            push_click(actions);
            state.main_menu.world_pano_enabled = false;
        }

        state.main_menu.aas_preview_rendered = true;
        if let Some(r) = stage_rect {
            // Inset by the 1px border so the 3D view never paints over the frame.
            let stage_r = lumenic::Rect::new(r.x + 1.0, r.y + 1.0, (r.w - 2.0).max(1.0), (r.h - 2.0).max(1.0));
            state.main_menu.aas_preview_rect = Some([stage_r.x, stage_r.y, stage_r.w, stage_r.h]);

            let norm = [
                (stage_r.x / vw.max(1.0)).clamp(0.0, 1.0),
                (stage_r.y / vh.max(1.0)).clamp(0.0, 1.0),
                (stage_r.w / vw.max(1.0)).clamp(0.0, 1.0),
                (stage_r.h / vh.max(1.0)).clamp(0.0, 1.0),
            ];
            let rect_changed = state
                .main_menu
                .aas_last_preview_sync
                .map(|prev| prev.iter().zip(norm.iter()).any(|(a, b)| (a - b).abs() > 0.002))
                .unwrap_or(true);
            let target_changed = state.main_menu.aas_preview_target != pano_target;
            if rect_changed || target_changed {
                state.main_menu.aas_last_preview_sync = Some(norm);
                state.main_menu.aas_preview_target = pano_target.clone();
                actions.push(UiAction::SyncAvatarPreview {
                    surface_id: 0,
                    active: true,
                    target: pano_target,
                    x: norm[0],
                    y: norm[1],
                    w: norm[2],
                    h: norm[3],
                });
            }

            let g = ui.interact(ui.id("mm_world_pano_drag"), stage_r);
            if g.dragging {
                state.main_menu.aas_preview_dragging = true;
                actions.push(UiAction::WorldPanoLook {
                    delta_x: g.delta[0] / stage_r.w.max(1.0),
                    delta_y: g.delta[1] / stage_r.h.max(1.0),
                    is_dragging: true,
                });
            } else if state.main_menu.aas_preview_dragging {
                state.main_menu.aas_preview_dragging = false;
                actions.push(UiAction::WorldPanoLook {
                    delta_x: 0.0,
                    delta_y: 0.0,
                    is_dragging: false,
                });
            }
        }
        return;
    }

    let mut to_360 = false;
    ui.zstack(|ui| {
        if let Some(tex) = state.main_textures.get(&detail.image_key) {
            ui.img(tex)
                .w_frac(1.0)
                .h(banner_h)
                .fit(ImageFit::Cover)
                .bevel_rounded(8.0, 1.3);
        } else {
            ui.col(|ui| {
                icons::icon(ui, icon_p, 42.0).fg(Color::rgba(148, 163, 184, 75));
            })
            .center()
            .w_frac(1.0)
            .h(banner_h)
            .bg(card_inner_bg())
            .bevel_rounded(8.0, 1.3);
        }
        if has_pano {
            ui.col(|ui| {
                ui.row(|ui| {
                to_360 = ui
                    .tap_btn_with("mm_det_pano_toggle_360", |ui| {
                        ui.row(|ui| {
                            icons::icon(ui, "360", 16.0).fg(TEXT_PRIMARY);
                            let l = crate::i18n::t("cb.view_360");
                            ui.txt(l.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        })
                        .center()
                        .gap(5.0);
                    })
                    .px(11.0)
                    .bg(Color::rgba(11, 15, 24, 215))
                    .hover_bg(crate::theme::tint_bg(accent, 70))
                    .bd(1.0, tint_alpha(accent, 150))
                    .bevel_rounded(6.0, 1.3)
                    .clicked();
                })
                .w_frac(1.0)
                .justify_end();
            })
            .justify_end()
            .align_end()
            .p(8.0);
        }
    })
    .w_frac(1.0)
    .h(banner_h);

    if to_360 {
        push_click(actions);
        state.main_menu.world_pano_enabled = true;
    }
}

fn render_world_actions(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let home_fb = state
        .main_gestures
        .feedback_label("mm_det_set_home")
        .map(|s| s.to_string());
    let can_pin = !detail.id.is_empty() && detail.error.is_empty();
    let is_pinned = state.host.content.pinned_items.iter().any(|p| {
        p.kind.eq_ignore_ascii_case("world") && p.id.eq_ignore_ascii_case(&detail.id)
    });
    let mut set_home = false;
    let mut toggle_pin = false;
    ui.row(|ui| {
        let home_lbl = crate::i18n::t("cb.set_home_world");
        set_home = ui
            .tap_btn_with("mm_det_set_home", |ui| {
                ui.row(|ui| {
                    icons::icon(ui, if home_fb.is_some() { icons::CHECK } else { icons::HOME }, 15.0)
                        .fg(if home_fb.is_some() { EMERALD } else { accent });
                    ui.txt(home_fb.as_deref().unwrap_or(home_lbl.as_ref()))
                        .sz(crate::theme::fs(12.0))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(if home_fb.is_some() { EMERALD } else { TEXT_PRIMARY })
                        .wrap();
                })
                .center()
                .grow(1.0)
                .gap(6.0);
            })
            .grow(1.0)
            .px(10.0)
            .py(4.0)
            .bg(if home_fb.is_some() { crate::theme::tint_bg(EMERALD, 36) } else { tile_idle_bg() })
            .hover_bg(if home_fb.is_some() { crate::theme::tint_bg(EMERALD, 52) } else { tile_idle_hover() })
            .bd(1.0, if home_fb.is_some() { tint_alpha(EMERALD, 165) } else { border_subtle() })
            .bevel_rounded(7.0, 1.3)
            .clicked();

        if can_pin {
            let pin_lbl = crate::i18n::t(if is_pinned { "cb.pinned_qm" } else { "cb.pin_qm" });
            toggle_pin = ui
                .tap_btn_with("mm_det_world_pin_btn", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::PIN, 15.0).fg(if is_pinned { accent } else { TEXT_MUTED });
                        ui.txt(pin_lbl.as_ref())
                            .sz(crate::theme::fs(12.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(if is_pinned { TEXT_PRIMARY } else { TEXT_MUTED })
                            .wrap();
                    })
                    .center()
                    .grow(1.0)
                    .gap(6.0);
                })
                .grow(1.0)
                .px(10.0)
                .py(4.0)
                .bg(if is_pinned { crate::theme::tint_bg(accent, 42) } else { tile_idle_bg() })
                .hover_bg(tile_idle_hover())
                .bd(1.0, if is_pinned { tint_alpha(accent, 175) } else { border_subtle() })
                .bevel_rounded(7.0, 1.3)
                .clicked();
        }
    })
    .w_frac(1.0)
    .gap(8.0);

    if set_home {
        push_click(actions);
        let done = crate::i18n::t("cb.home_set");
        state.main_gestures.set_feedback("mm_det_set_home", done.as_ref(), 1.6);
        actions.push(UiAction::ContentSetHomeWorld {
            world_id: detail.id.clone(),
        });
    }
    if toggle_pin {
        push_click(actions);
        actions.push(UiAction::ContentTogglePin {
            kind: String::from("world"),
            id: detail.id.clone(),
        });
    }
}

fn render_world_detail(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    icon_p: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let is_world = detail.kind == "world";
    let mut opts_anchor: Option<lumenic::Rect> = None;
    ui.row(|ui| {
        ui.col(|ui| {
            render_world_media(ui, state, detail, icon_p, accent, actions);
            ui.scroll("mm_det_info_scroll", |ui| {
                render_creator_card(ui, state, detail, accent, actions, "mm_det_world_author_card", 36.0);
                render_detail_key_chips(ui, detail);
                render_detail_description(ui, state, detail, accent, actions);
                render_detail_categories_trigger(ui, state, detail, accent, actions);
                render_detail_details_foldout(ui, state, detail, actions);
            })
            .grow(1.0)
            .min_h(crate::theme::hit())
            .pr(6.0)
            .gap(8.0);
            if is_world {
                render_world_actions(ui, state, detail, accent, actions);
            }
        })
        .grow(1.0)
        .h_frac(1.0)
        .p(12.0)
        .gap(10.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.5, 2.0)
        .shadow(14.0, SHADOW_CARD)
        .card_glow();

        if is_world {
            opts_anchor = render_world_instances_panel(ui, state, detail, accent, actions);
        }
    })
    .grow(1.0)
    .gap(10.0);

    if is_world && state.main_menu.det_inst_opts_open {
        if let Some(anchor) = opts_anchor {
            render_instance_options_popover(ui, state, anchor, accent, actions);
        }
    }
}

fn instance_options_summary(state: &AppState) -> String {
    let privacy = state.host.default_instance_privacy.as_str();
    let mut out = String::from(crate::widgets::instance_privacy_label(privacy));
    if crate::widgets::is_group_privacy(privacy) {
        if let Some(g) = state
            .host
            .social
            .my_groups
            .iter()
            .find(|g| g.id == state.host.default_instance_group_id)
        {
            out.push_str(" · ");
            out.push_str(&g.name);
        }
    }
    out.push_str(" · ");
    out.push_str(crate::widgets::instance_region_label(&state.host.default_instance_region));
    out
}

/// Right column: Active Instances first, then the compact Create Instance bar. Returns the
/// options chip rect (previous frame) so the popover can anchor to it.
fn render_world_instances_panel(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> Option<lumenic::Rect> {
    let mut chip_rect = None;
    ui.col(|ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::INSTANCE, 17.0).fg(accent);
            let ai = crate::i18n::t("cb.active_instances");
            ui.txt(ai.as_ref())
                .sz(crate::theme::fs(13.0))
                .bold()
                .fg(TEXT_PRIMARY);
            ui.txt(&detail.instances.len().to_string())
                .sz(crate::theme::fs(11.0))
                .bold()
                .fg(accent)
                .px(7.0)
                .py(1.5)
                .bg(crate::theme::tint_bg(accent, 30))
                .bd(1.0, tint_alpha(accent, 130))
                .bevel_rounded(4.5, 1.0);
        })
        .align_center()
        .gap(7.0);

        if detail.instances.is_empty() {
            ui.col(|ui| {
                icons::icon(ui, icons::INSTANCE, 34.0).fg(Color::rgba(148, 163, 184, 75));
                let ni = crate::i18n::t("cb.no_instances");
                ui.txt(ni.as_ref())
                    .sz(crate::theme::fs(11.5))
                    .align(TextAlign::Center)
                    .fg(TEXT_DIM)
                    .wrap();
            })
            .center()
            .grow(1.0)
            .gap(8.0)
            .p(12.0);
        } else {
            ui.scroll("mm_det_inst_scroll", |ui| {
                render_world_instance_rows(ui, state, detail, accent, actions);
            })
            .grow(1.0)
            .min_h(crate::theme::hit())
            .pr(6.0)
            .gap(7.0);
        }

        chip_rect = render_world_create_bar(ui, state, detail, accent, actions);
    })
    .grow(1.1)
    .h_frac(1.0)
    .p(12.0)
    .gap(9.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.5, 2.0)
    .shadow(14.0, SHADOW_CARD)
    .card_glow();
    chip_rect
}

fn render_world_instance_rows(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let member_cap = if crate::theme::font_scale() > 1.3 { 4 } else { 6 };
    let action_w = crate::theme::text_box(84.0);
    for inst in &detail.instances {
        let mut open_card = false;
        let mut join = false;
        let mut portal = false;
        ui.row(|ui| {
            open_card = ui
                .tap_btn_with(&format!("mm_det_inst_card_{}", inst.id), |ui| {
                    ui.col(|ui| {
                        ui.txt(&inst.name)
                            .sz(crate::theme::fs(12.5))
                            .semibold()
                            .fg(TEXT_PRIMARY)
                            .wrap();
                        let players = crate::i18n::tf(
                            "cb.players_count",
                            &[
                                ("count", &inst.player_count.to_string()),
                                ("max", &inst.max_players.max(inst.player_count).to_string()),
                            ],
                        );
                        let region_fallback = crate::i18n::t("cb.global");
                        let region = if inst.region.is_empty() {
                            region_fallback.as_ref()
                        } else {
                            inst.region.as_str()
                        };
                        ui.row(|ui| {
                            icons::icon(ui, icons::PLAYERS, 13.0).fg(TEXT_DIM);
                            ui.txt(&players).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED);
                            ui.txt("·").sz(crate::theme::fs(11.0)).fg(TEXT_DIM);
                            ui.txt(region)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_MUTED);
                        })
                        .align_center()
                        .gap(4.0);
                        if !inst.members.is_empty() || inst.player_count > 0 {
                            let shown = inst.members.len().min(member_cap);
                            render_instance_member_strip(
                                ui,
                                state,
                                &inst.members[..shown],
                                inst.player_count,
                                accent,
                            );
                        }
                    })
                    .gap(3.0)
                    .grow(1.0);
                })
                .grow(1.0)
                .p(7.0)
                .bg(Color::TRANSPARENT)
                .hover_bg(tile_idle_hover())
                .borderless()
                .bevel_rounded(6.0, 1.2)
                .clicked();

            ui.col(|ui| {
                join = ui
                    .tap_btn_with(&format!("mm_det_join_{}", inst.id), |ui| {
                        let j = crate::i18n::t("common.join");
                        ui.txt(j.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                    })
                    .w_frac(1.0)
                    .bg(crate::theme::tint_bg(EMERALD, 52))
                    .hover_bg(crate::theme::tint_bg(EMERALD, 85))
                    .bd(1.5, tint_alpha(EMERALD, 195))
                    .bevel_rounded(6.5, 1.3)
                    .clicked();
                portal = ui
                    .tap_btn_with(&format!("mm_det_portal_{}", inst.id), |ui| {
                        let p = crate::i18n::t("common.portal");
                        ui.txt(p.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                    })
                    .w_frac(1.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(6.5, 1.3)
                    .clicked();
            })
            .w(action_w)
            .gap(6.0)
            .justify_center();
        })
        .w_frac(1.0)
        .p(5.0)
        .gap(6.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(7.0, 1.3);

        if open_card {
            push_click(actions);
            crate::main_menu::push_nav_history(state);
            actions.push(UiAction::ContentLoadInstanceDetail {
                instance_id: inst.id.clone(),
            });
        }
        if join {
            push_click(actions);
            actions.push(UiAction::ContentJoinInstance {
                instance_id: inst.id.clone(),
            });
        }
        if portal {
            push_click(actions);
            actions.push(UiAction::ContentDropPortal {
                instance_id: inst.id.clone(),
            });
        }
    }
}

/// Options chip (opens the privacy/region popover) + Create Instance + Create & Drop Portal.
fn render_world_create_bar(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> Option<lumenic::Rect> {
    let summary = instance_options_summary(state);
    let opts_open = state.main_menu.det_inst_opts_open;
    let creating = state.host.content.creating_instance;
    let privacy = state.host.default_instance_privacy.clone();
    let group_id = state.host.default_instance_group_id.clone();
    let is_group = crate::widgets::is_group_privacy(&privacy);
    let disabled = creating || (is_group && group_id.is_empty());
    let mut chip_rect = None;
    let mut toggle_opts = false;
    let mut create: Option<bool> = None;
    ui.col(|ui| {
        let chip = ui.tap_btn_with("mm_det_inst_opts", |ui| {
            ui.row(|ui| {
                icons::icon(ui, "tune", 16.0).fg(accent);
                ui.txt(&summary)
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .wrap()
                    .grow(1.0);
                icons::icon(ui, if opts_open { "expand_more" } else { "expand_less" }, 17.0)
                    .fg(TEXT_MUTED);
            })
            .align_center()
            .gap(8.0)
            .grow(1.0);
        });
        chip_rect = chip.prev_rect();
        toggle_opts = chip
            .w_frac(1.0)
            .px(10.0)
            .bg(if opts_open { crate::theme::tint_bg(accent, 34) } else { card_inner_bg() })
            .hover_bg(tile_idle_hover())
            .bd(1.0, if opts_open { tint_alpha(accent, 170) } else { border_subtle() })
            .bevel_rounded(7.0, 1.3)
            .clicked();

        let err = &state.host.content.create_instance_error;
        if !err.is_empty() {
            ui.txt(err).sz(crate::theme::fs(11.0)).fg(AMBER).wrap();
        }

        ui.row(|ui| {
            let create_lbl = crate::i18n::t(if creating { "cb.creating" } else { "cb.create_instance" });
            if ui
                .tap_btn_with("mm_ci_create", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::ADD, 16.0).fg(TEXT_PRIMARY);
                        ui.txt(create_lbl.as_ref())
                            .sz(crate::theme::fs(12.0))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(TEXT_PRIMARY)
                            .wrap();
                    })
                    .center()
                    .grow(1.0)
                    .gap(6.0);
                })
                .grow(1.0)
                .px(10.0)
                .bg(if creating { crate::theme::tint_bg(AMBER, 45) } else { crate::theme::tint_bg(EMERALD, 56) })
                .hover_bg(if disabled { crate::theme::tint_bg(AMBER, 45) } else { crate::theme::tint_bg(EMERALD, 88) })
                .bd(1.5, if creating { tint_alpha(AMBER, 180) } else { tint_alpha(EMERALD, 200) })
                .bevel_rounded(7.0, 1.4)
                .opacity(if disabled { 0.55 } else { 1.0 })
                .clicked()
                && !disabled
            {
                create = Some(false);
            }
            if ui
                .tap_btn_with("mm_ci_portal", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::OPEN_NEW, 15.0).fg(accent);
                        let p = crate::i18n::t("common.portal");
                        ui.txt(p.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(5.0);
                })
                .px(14.0)
                .bg(tile_idle_bg())
                .hover_bg(if disabled { tile_idle_bg() } else { tile_idle_hover() })
                .bd(1.0, border_subtle())
                .bevel_rounded(7.0, 1.4)
                .opacity(if disabled { 0.55 } else { 1.0 })
                .clicked()
                && !disabled
            {
                create = Some(true);
            }
        })
        .w_frac(1.0)
        .gap(8.0);
    })
    .w_frac(1.0)
    .pt(10.0)
    .gap(8.0)
    .bd_top(1.0, border_subtle());

    if toggle_opts {
        push_click(actions);
        state.main_menu.det_inst_opts_open = !opts_open;
    }
    if let Some(drop_portal) = create {
        push_click(actions);
        state.main_menu.det_inst_opts_open = false;
        actions.push(UiAction::ContentCreateInstance {
            world_id: detail.id.clone(),
            privacy,
            region: state.host.default_instance_region.clone(),
            group_id: if is_group { group_id } else { String::new() },
            drop_portal,
        });
    }
    chip_rect
}

/// Privacy + group + region picker anchored above the options chip.
fn render_instance_options_popover(
    ui: &mut UiContext,
    state: &mut AppState,
    anchor: lumenic::Rect,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let [vw, vh] = ui.viewport_size();
    let w = crate::theme::text_box(400.0).max(anchor.w).min(vw - 16.0);
    let x = (anchor.x + anchor.w - w).clamp(8.0, (vw - w - 8.0).max(8.0));
    // The card's bottom edge sits 6px above the chip; flex end-alignment avoids measuring the card.
    let bottom_gap = (vh - anchor.y + 6.0).clamp(8.0, vh - 8.0);
    let my_groups = state.host.social.my_groups.clone();
    let mut open = true;
    ui.overlay(|ui| {
        ui.zstack(|ui| {
            if ui
                .btn_with("mm_det_inst_opts_dismiss", |_| {})
                .w_frac(1.0)
                .h_frac(1.0)
                .bg(Color::TRANSPARENT)
                .hover_bg(Color::TRANSPARENT)
                .borderless()
                .r(0.0)
                .clicked()
            {
                open = false;
            }
            ui.col(|ui| {
                ui.col(|ui| {
                    ui.row(|ui| {
                        icons::icon(ui, "tune", 17.0).fg(accent);
                        let t = crate::i18n::t("cb.instance_options");
                        ui.txt(t.as_ref())
                            .sz(crate::theme::fs(13.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                        if ui
                            .tap_btn_with("mm_det_inst_opts_close", |ui| {
                                icons::icon(ui, icons::CLOSE, 17.0).fg(TEXT_MUTED);
                            })
                            .center()
                            .bg(tile_idle_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.3)
                            .clicked()
                        {
                            open = false;
                        }
                    })
                    .align_center()
                    .gap(8.0);

                    let pl = crate::i18n::t("cb.privacy");
                    ui.txt(pl.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_MUTED);
                    crate::widgets::render_instance_options_picker(
                        ui,
                        "mm_ci",
                        &mut state.host.default_instance_privacy,
                        &mut state.host.default_instance_region,
                        &mut state.host.default_instance_group_id,
                        &my_groups,
                        4,
                        false,
                        accent,
                        actions,
                    );
                })
                .w(w)
                .p(12.0)
                .gap(8.0)
                .bg(card_bg())
                .bd(1.0, tint_alpha(accent, 120))
                .bevel_rounded(10.0, 2.0)
                .shadow(18.0, SHADOW_CARD);
            })
            .w_frac(1.0)
            .h_frac(1.0)
            .justify_end()
            .align_start()
            .pl(x)
            .pb(bottom_gap);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .grow(1.0);

    if !open {
        push_click(actions);
        state.main_menu.det_inst_opts_open = false;
    }
}

pub(crate) fn render_content_share_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let instance_candidates: Vec<(String, String, String, bool)> = state
        .host
        .social
        .instance_players
        .iter()
        .filter(|p| !p.is_local && !p.id.is_empty())
        .map(|p| (p.id.clone(), p.name.clone(), p.image_key.clone(), true))
        .collect();

    let mut friend_candidates: Vec<(String, String, String, bool)> = state
        .host
        .social
        .friends
        .iter()
        .filter(|f| !f.id.is_empty())
        .map(|f| (f.id.clone(), f.name.clone(), f.image_key.clone(), f.is_online))
        .collect();
    friend_candidates.sort_by(|a, b| b.3.cmp(&a.3).then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())));

    let inst_count = instance_candidates.len();
    let friends_count = friend_candidates.len();

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(ui, "mm_share_scrim_fx", "mm_share_scrim_hit") {
            push_click(actions);
            state.main_menu.share_modal_open = false;
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                .col(|ui| {
                    // Header
                    ui.row(|ui| {
                        icons::icon(ui, icons::SHARE, 17.0).fg(accent);
                        let title_prefix = crate::i18n::t("cb.share_modal_title");
                        let title = if detail.name.is_empty() {
                            title_prefix.into_owned()
                        } else {
                            format!("{}: {}", title_prefix, detail.name)
                        };
                        ui.txt(&title)
                            .sz(crate::theme::fs(14.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .ellipsis()
                            .grow(1.0);

                        if ui
                            .tap_btn_with("mm_share_refresh", |ui| {
                                icons::icon(ui, icons::RELOAD, 14.0).fg(TEXT_MUTED);
                            })
                            .center()
                            .p(6.0)
                            .bg(tile_idle_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.2)
                            .clicked()
                            && !detail.shares_loading
                        {
                            push_click(actions);
                            actions.push(UiAction::ContentLoadShares {
                                kind: detail.kind.clone(),
                                id: detail.id.clone(),
                            });
                        }

                        if ui
                            .tap_btn_with("mm_share_close", |ui| {
                                icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_PRIMARY);
                            })
                            .center()
                            .p(6.0)
                            .bg(tile_idle_bg())
                            .hover_bg(crate::theme::tint_bg(RED, 60))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.2)
                            .clicked()
                        {
                            push_click(actions);
                            state.main_menu.share_modal_open = false;
                        }
                    })
                    .align_center()
                    .gap(8.0);

                    if !detail.share_error.is_empty() {
                        ui.row(|ui| {
                            ui.txt(&detail.share_error)
                                .sz(crate::theme::fs(11.0))
                                .fg(RED)
                                .wrap()
                                .grow(1.0);
                        })
                        .px(9.0)
                        .py(6.0)
                        .bg(crate::theme::tint_bg(RED, 28))
                        .bd(1.0, tint_alpha(RED, 130))
                        .bevel_rounded(6.0, 1.2);
                    } else if !detail.share_status.is_empty() {
                        ui.row(|ui| {
                            icons::icon(ui, icons::CHECK, 13.0).fg(EMERALD);
                            ui.txt(&detail.share_status)
                                .sz(crate::theme::fs(11.0))
                                .fg(EMERALD)
                                .ellipsis()
                                .grow(1.0);
                        })
                        .align_center()
                        .gap(6.0)
                        .px(9.0)
                        .py(6.0)
                        .bg(crate::theme::tint_bg(EMERALD, 24))
                        .bd(1.0, tint_alpha(EMERALD, 120))
                        .bevel_rounded(6.0, 1.2);
                    }

                    // 2-Column Body: Shared With (left) | Share With Picker (right)
                    ui.row(|ui| {
                        // Left: Active Shares
                        ui.col(|ui| {
                            let sw_lbl = crate::i18n::t("cb.shared_with");
                            ui.txt(&format!("{} ({})", sw_lbl, detail.shared_users.len()))
                                .sz(crate::theme::fs(11.5))
                                .bold()
                                .fg(TEXT_PRIMARY);

                            if detail.shares_loading && !detail.shares_loaded {
                                ui.col(|ui| {
                                    let ld = crate::i18n::t("cb.loading_shares");
                                    ui.txt(ld.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .fg(TEXT_MUTED);
                                })
                                .center()
                                .grow(1.0);
                            } else if detail.shared_users.is_empty() {
                                ui.col(|ui| {
                                    let empty = crate::i18n::t("cb.no_shares_yet");
                                    ui.txt(empty.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .align(TextAlign::Center)
                                        .fg(TEXT_DIM)
                                        .wrap();
                                })
                                .center()
                                .grow(1.0)
                                .p(12.0);
                            } else {
                                ui.scroll("mm_share_active_list", |ui| {
                                    for u in &detail.shared_users {
                                        let row_btn_id = format!("mm_share_revoke_{}", u.id);
                                        ui.row(|ui| {
                                            crate::widgets::hex_avatar(
                                                ui,
                                                state.main_textures.get(&u.image_key),
                                                &u.name,
                                                '?',
                                                26.0,
                                                accent,
                                                1.2,
                                            );
                                            ui.txt(&u.name)
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(TEXT_PRIMARY)
                                                .ellipsis()
                                                .grow(1.0);

                                            let rev_lbl = crate::i18n::t("cb.revoke");
                                            if ui
                                                .tap_btn_with(&row_btn_id, |ui| {
                                                    ui.txt(rev_lbl.as_ref())
                                                        .sz(crate::theme::fs(11.0))
                                                        .semibold()
                                                        .fg(RED);
                                                })
                                                .px(8.0)
                                                .py(4.0)
                                                .bg(crate::theme::tint_bg(RED, 26))
                                                .hover_bg(crate::theme::tint_bg(RED, 65))
                                                .bd(1.0, tint_alpha(RED, 125))
                                                .bevel_rounded(5.0, 1.1)
                                                .opacity(if detail.share_busy { 0.5 } else { 1.0 })
                                                .clicked()
                                                && !detail.share_busy
                                            {
                                                push_click(actions);
                                                actions.push(UiAction::ContentRevokeShare {
                                                    kind: detail.kind.clone(),
                                                    id: detail.id.clone(),
                                                    user_id: u.id.clone(),
                                                });
                                            }
                                        })
                                        .align_center()
                                        .gap(7.0)
                                        .px(7.0)
                                        .py(5.5)
                                        .bg(card_inner_bg())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(6.5, 1.2);
                                    }
                                })
                                .grow(1.0)
                                .gap(5.0);
                            }
                        })
                        .grow(1.0)
                        .h_frac(1.0)
                        .p(9.0)
                        .gap(7.0)
                        .bg(card_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.5, 1.4);

                        // Right: Pick User to Share With
                        ui.col(|ui| {
                            // Tabs: In Instance | Friends
                            ui.row(|ui| {
                                let inst_lbl = format!(
                                    "{} ({})",
                                    crate::i18n::t("cb.in_instance"),
                                    inst_count
                                );
                                let fr_lbl = format!(
                                    "{} ({})",
                                    crate::i18n::t("dock.friends"),
                                    friends_count
                                );
                                for (idx, id, lbl) in [
                                    (0usize, "mm_share_tab_inst", inst_lbl),
                                    (1usize, "mm_share_tab_friends", fr_lbl),
                                ] {
                                    let active = state.main_menu.share_picker_tab == idx;
                                    if ui
                                        .tap_btn_with(id, |ui| {
                                            ui.txt(&lbl)
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .align(TextAlign::Center)
                                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                                .grow(1.0);
                                        })
                                        .grow(1.0)
                                        .py(5.5)
                                        .bg(if active {
                                            crate::theme::tint_bg(accent, 52)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                                        .bevel_rounded(6.0, 1.2)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        state.main_menu.share_picker_tab = idx;
                                    }
                                }
                            })
                            .gap(6.0);

                            // Filter input
                            ui.row(|ui| {
                                icons::icon(ui, icons::SEARCH, 13.5).fg(TEXT_MUTED);
                                let ph = crate::i18n::t("cb.filter_users");
                                let mut f_inp = ui
                                    .input(
                                        "mm_share_filter",
                                        &mut state.main_menu.share_filter_input,
                                    ).sz(crate::theme::fs(12.0)).min_h(crate::theme::hit())
                                    .placeholder(ph.as_ref())
                                    .bg(card_inner_bg())
                                    .fg(TEXT_PRIMARY)
                                    .grow(1.0);
                                if state.host.is_vr && f_inp.clicked() {
                                    actions.push(UiAction::OpenVirtualKeyboard {
                                        surface_id: 0,
                                        field_id: String::from("mm_share_filter"),
                                        initial_text: state.main_menu.share_filter_input.text(),
                                        title: ph.into_owned(),
                                        placeholder: String::from("Filter users..."),
                                        max_len: 64,
                                        hidden: false,
                                    });
                                }
                                crate::widgets::search_clear_btn(
                                    ui,
                                    "mm_share_filter_clear",
                                    &mut state.main_menu.share_filter_input,
                                    actions,
                                );
                            })
                            .align_center()
                            .gap(6.0)
                            .px(7.0)
                            .py(3.5)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.2);

                            let q = state
                                .main_menu
                                .share_filter_input
                                .text()
                                .trim()
                                .to_ascii_lowercase();
                            let source = if state.main_menu.share_picker_tab == 0 {
                                &instance_candidates
                            } else {
                                &friend_candidates
                            };
                            let filtered: Vec<&(String, String, String, bool)> = source
                                .iter()
                                .filter(|(_, name, _, _)| {
                                    q.is_empty() || name.to_ascii_lowercase().contains(&q)
                                })
                                .collect();

                            if filtered.is_empty() {
                                ui.col(|ui| {
                                    let empty_msg = if !q.is_empty() {
                                        crate::i18n::t("cb.no_matching_users")
                                    } else if state.main_menu.share_picker_tab == 0 {
                                        crate::i18n::t("cb.no_players_in_instance")
                                    } else {
                                        crate::i18n::t("mm.no_friends_online")
                                    };
                                    ui.txt(empty_msg.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .align(TextAlign::Center)
                                        .fg(TEXT_DIM)
                                        .wrap();
                                })
                                .center()
                                .grow(1.0)
                                .p(12.0);
                            } else {
                                ui.scroll("mm_share_picker_list", |ui| {
                                    for (uid, uname, uimg, is_online) in filtered {
                                        let already_shared = detail
                                            .shared_users
                                            .iter()
                                            .any(|s| s.id.eq_ignore_ascii_case(uid));
                                        let btn_id = format!("mm_share_send_{uid}");
                                        ui.row(|ui| {
                                            crate::widgets::hex_avatar(
                                                ui,
                                                state.main_textures.get(uimg),
                                                uname,
                                                '?',
                                                26.0,
                                                if *is_online { accent } else { TEXT_MUTED },
                                                1.2,
                                            );
                                            ui.txt(uname)
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(if *is_online {
                                                    TEXT_PRIMARY
                                                } else {
                                                    TEXT_MUTED
                                                })
                                                .ellipsis()
                                                .grow(1.0);

                                            if already_shared {
                                                ui.row(|ui| {
                                                    icons::icon(ui, icons::CHECK, 12.0).fg(EMERALD);
                                                    let shd = crate::i18n::t("cb.shared_badge");
                                                    ui.txt(shd.as_ref())
                                                        .sz(crate::theme::fs(11.0))
                                                        .semibold()
                                                        .fg(EMERALD);
                                                })
                                                .align_center()
                                                .gap(3.0)
                                                .px(7.0)
                                                .py(3.5)
                                                .bg(crate::theme::tint_bg(EMERALD, 24))
                                                .bd(1.0, tint_alpha(EMERALD, 110))
                                                .bevel_rounded(5.0, 1.1);
                                            } else {
                                                let sh_lbl = crate::i18n::t("cb.share");
                                                if ui
                                                    .tap_btn_with(&btn_id, |ui| {
                                                        ui.txt(sh_lbl.as_ref())
                                                            .sz(crate::theme::fs(11.0))
                                                            .semibold()
                                                            .fg(TEXT_PRIMARY);
                                                    })
                                                    .px(9.0)
                                                    .py(4.0)
                                                    .bg(crate::theme::tint_bg(accent, 45))
                                                    .hover_bg(crate::theme::tint_bg(accent, 80))
                                                    .bd(1.0, border_subtle())
                                                    .bevel_rounded(5.0, 1.1)
                                                    .opacity(if detail.share_busy {
                                                        0.5
                                                    } else {
                                                        1.0
                                                    })
                                                    .clicked()
                                                    && !detail.share_busy
                                                {
                                                    push_click(actions);
                                                    actions.push(UiAction::ContentShareWithUser {
                                                        kind: detail.kind.clone(),
                                                        id: detail.id.clone(),
                                                        user_id: uid.clone(),
                                                        user_name: uname.clone(),
                                                    });
                                                }
                                            }
                                        })
                                        .align_center()
                                        .gap(7.0)
                                        .px(7.0)
                                        .py(5.5)
                                        .bg(card_inner_bg())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(6.5, 1.2);
                                    }
                                })
                                .grow(1.0)
                                .gap(5.0);
                            }
                        })
                        .grow(1.15)
                        .h_frac(1.0)
                        .p(9.0)
                        .gap(7.0)
                        .bg(card_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.5, 1.4);
                    })
                    .grow(1.0)
                    .gap(9.0);
                })
                .w(680.0)
                .h(460.0)
                .p(16.0)
                .gap(10.0)
                .bg(Color::rgba(24, 24, 24, 250))
                .bd(1.5, border_subtle())
                .bevel_rounded(12.0, 2.0)
                .shadow(22.0, Color::rgba(0, 0, 0, 200));
                let _ = card.hovered();
                ui.col(|_| {}).grow(1.0);
            })
            .w_frac(1.0);
            ui.col(|_| {}).grow(1.0);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .w_frac(1.0)
    .h_frac(1.0);
}

fn render_detail_categories_trigger(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    _accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let cat_pool = match detail.kind.as_str() {
        "world" => &state.host.content.world_categories,
        "avatar" => &state.host.content.avatar_categories,
        _ => &state.host.content.prop_categories,
    };
    let user_cats: Vec<(&str, &str)> = cat_pool
        .iter()
        .filter(|c| !c.is_system)
        .map(|c| (c.key.as_str(), c.name.as_str()))
        .collect();

    let assigned_names: Vec<&str> = user_cats
        .iter()
        .filter(|(ckey, _)| {
            detail
                .categories
                .iter()
                .any(|k| k.eq_ignore_ascii_case(ckey))
        })
        .map(|(_, cname)| *cname)
        .collect();

    let assigned_count = assigned_names.len();
    let summary = if assigned_count == 0 {
        String::from("Categories: None")
    } else if assigned_count <= 2 {
        format!("Categories: {}", assigned_names.join(", "))
    } else {
        format!(
            "Categories: {}, {} +{} more",
            assigned_names[0],
            assigned_names[1],
            assigned_count - 2
        )
    };

    if ui
        .tap_btn_with("mm_det_cats_trigger", |ui| {
            ui.row(|ui| {
                icons::icon(ui, icons::STAR, 14.0).fg(if assigned_count > 0 {
                    AMBER
                } else {
                    TEXT_MUTED
                });
                ui.txt(&summary)
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(if assigned_count > 0 {
                        TEXT_PRIMARY
                    } else {
                        TEXT_MUTED
                    })
                    .ellipsis()
                    .grow(1.0);
                if assigned_count > 0 {
                    ui.txt(&format!("{assigned_count}"))
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .fg(AMBER)
                        .px(6.0)
                        .py(1.5)
                        .bg(crate::theme::tint_bg(AMBER, 32))
                        .bd(1.0, tint_alpha(AMBER, 130))
                        .bevel_rounded(4.5, 1.0);
                }
                icons::icon(ui, icons::CHEVRON_DOWN, 14.0).fg(TEXT_MUTED);
            })
            .align_center()
            .gap(6.0)
            .grow(1.0);
        })
        .w_frac(1.0)
        .px(10.0)
        .py(7.5)
        .bg(if assigned_count > 0 {
            crate::theme::tint_bg(AMBER, 26)
        } else {
            card_inner_bg()
        })
        .hover_bg(tile_idle_hover())
        .bd(
            1.0,
            if assigned_count > 0 {
                tint_alpha(AMBER, 145)
            } else {
                border_subtle()
            },
        )
        .bevel_rounded(7.5, 1.3)
        .clicked()
    {
        push_click(actions);
        state.main_menu.cb_cat_picker_open = true;
        state.main_menu.cb_cat_picker_content_id = detail.id.clone();
        state.main_menu.cb_cat_picker_filter.set_text("");
        actions.push(UiAction::ContentClearCategoryFeedback);
    }
}

pub(crate) fn render_content_category_picker_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    detail: &ContentDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let list_kind = match detail.kind.as_str() {
        "world" => "worlds",
        "avatar" => "avatars",
        _ => "props",
    };
    let user_cats: Vec<(String, String)> = match detail.kind.as_str() {
        "world" => &state.host.content.world_categories,
        "avatar" => &state.host.content.avatar_categories,
        _ => &state.host.content.prop_categories,
    }
    .iter()
    .filter(|c| !c.is_system)
    .map(|c| (c.key.clone(), c.name.clone()))
    .collect();

    let assigned_count = user_cats
        .iter()
        .filter(|(ckey, _)| {
            detail
                .categories
                .iter()
                .any(|k| k.eq_ignore_ascii_case(ckey))
        })
        .count();

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(ui, "mm_cat_pick_scrim_fx", "mm_cat_pick_scrim_hit") {
            push_click(actions);
            state.main_menu.cb_cat_picker_open = false;
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        // Header
                        ui.row(|ui| {
                            icons::icon(ui, icons::STAR, 17.0).fg(AMBER);
                            let title = if detail.name.is_empty() {
                                String::from("Categories")
                            } else {
                                format!("Categories: {}", detail.name)
                            };
                            ui.txt(&title)
                                .sz(crate::theme::fs(14.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .ellipsis()
                                .grow(1.0);

                            if assigned_count > 0 {
                                ui.txt(&format!("{assigned_count} selected"))
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(AMBER)
                                    .px(7.0)
                                    .py(2.5)
                                    .bg(crate::theme::tint_bg(AMBER, 30))
                                    .bd(1.0, tint_alpha(AMBER, 130))
                                    .bevel_rounded(5.0, 1.0);
                            }

                            if ui
                                .tap_btn_with("mm_cat_pick_new", |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::ADD, 13.0).fg(accent);
                                        ui.txt("New")
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .align_center()
                                    .gap(3.0);
                                })
                                .px(8.0)
                                .py(4.5)
                                .bg(crate::theme::tint_bg(accent, 34))
                                .hover_bg(crate::theme::tint_bg(accent, 68))
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.0, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state.main_menu.cb_create_cat_kind = Some(String::from(list_kind));
                                state.main_menu.cb_create_cat_input.set_text("");
                                actions.push(UiAction::ContentClearCategoryFeedback);
                            }

                            if ui
                                .tap_btn_with("mm_cat_pick_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_PRIMARY);
                                })
                                .center()
                                .p(6.0)
                                .bg(tile_idle_bg())
                                .hover_bg(crate::theme::tint_bg(RED, 60))
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.0, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state.main_menu.cb_cat_picker_open = false;
                            }
                        })
                        .align_center()
                        .gap(7.0);

                        // Search filter
                        ui.row(|ui| {
                            icons::icon(ui, icons::SEARCH, 13.5).fg(TEXT_MUTED);
                            let mut f_inp = ui
                                .input(
                                    "mm_cat_pick_filter",
                                    &mut state.main_menu.cb_cat_picker_filter,
                                ).sz(crate::theme::fs(12.0)).min_h(crate::theme::hit())
                                .placeholder("Filter categories...")
                                .bg(card_inner_bg())
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            if state.host.is_vr && f_inp.clicked() {
                                actions.push(UiAction::OpenVirtualKeyboard {
                                    surface_id: 0,
                                    field_id: String::from("mm_cat_pick_filter"),
                                    initial_text: state.main_menu.cb_cat_picker_filter.text(),
                                    title: String::from("Filter Categories"),
                                    placeholder: String::from("Filter categories..."),
                                    max_len: 48,
                                    hidden: false,
                                });
                            }
                            crate::widgets::search_clear_btn(
                                ui,
                                "mm_cat_pick_filter_clear",
                                &mut state.main_menu.cb_cat_picker_filter,
                                actions,
                            );
                        })
                        .align_center()
                        .gap(6.0)
                        .px(8.0)
                        .py(4.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.5, 1.2);

                        let q = state
                            .main_menu
                            .cb_cat_picker_filter
                            .text()
                            .trim()
                            .to_ascii_lowercase();
                        let filtered: Vec<&(String, String)> = user_cats
                            .iter()
                            .filter(|(_, name)| {
                                q.is_empty() || name.to_ascii_lowercase().contains(&q)
                            })
                            .collect();

                        if filtered.is_empty() {
                            ui.col(|ui| {
                                ui.txt(if user_cats.is_empty() {
                                    "No custom categories yet. Click + New to create one."
                                } else {
                                    "No matching categories."
                                })
                                .sz(crate::theme::fs(11.5))
                                .align(TextAlign::Center)
                                .fg(TEXT_DIM)
                                .wrap();
                            })
                            .center()
                            .grow(1.0)
                            .p(16.0);
                        } else {
                            ui.scroll("mm_cat_pick_list", |ui| {
                                for (ckey, cname) in filtered {
                                    let assigned = detail
                                        .categories
                                        .iter()
                                        .any(|k| k.eq_ignore_ascii_case(ckey));
                                    if ui
                                        .tap_btn_with(&format!("mm_cat_pick_row_{ckey}"), |ui| {
                                            ui.row(|ui| {
                                                ui.col(|ui| {
                                                    if assigned {
                                                        icons::icon(ui, icons::CHECK, 13.0)
                                                            .fg(AMBER);
                                                    }
                                                })
                                                .w(20.0)
                                                .h(20.0)
                                                .center()
                                                .bg(if assigned {
                                                    crate::theme::tint_bg(AMBER, 38)
                                                } else {
                                                    tile_idle_bg()
                                                })
                                                .bd(
                                                    1.0,
                                                    if assigned {
                                                        tint_alpha(AMBER, 195)
                                                    } else {
                                                        border_subtle()
                                                    },
                                                )
                                                .bevel_rounded(4.5, 1.0);

                                                ui.txt(cname)
                                                    .sz(crate::theme::fs(11.5))
                                                    .semibold()
                                                    .fg(if assigned {
                                                        TEXT_PRIMARY
                                                    } else {
                                                        TEXT_MUTED
                                                    })
                                                    .ellipsis()
                                                    .grow(1.0);
                                            })
                                            .align_center()
                                            .gap(9.0)
                                            .grow(1.0);
                                        })
                                        .w_frac(1.0)
                                        .px(10.0)
                                        .py(7.0)
                                        .bg(if assigned {
                                            crate::theme::tint_bg(AMBER, 30)
                                        } else {
                                            card_inner_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(
                                            1.0,
                                            if assigned {
                                                tint_alpha(AMBER, 165)
                                            } else {
                                                border_subtle()
                                            },
                                        )
                                        .bevel_rounded(6.5, 1.2)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        actions.push(UiAction::ContentToggleCategory {
                                            kind: detail.kind.clone(),
                                            id: detail.id.clone(),
                                            category_key: ckey.clone(),
                                        });
                                    }
                                }
                            })
                            .grow(1.0)
                            .gap(5.0);
                        }
                    })
                    .w(480.0)
                    .h(430.0)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(24, 24, 24, 250))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 200));
                let _ = card.hovered();
                ui.col(|_| {}).grow(1.0);
            })
            .w_frac(1.0);
            ui.col(|_| {}).grow(1.0);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .w_frac(1.0)
    .h_frac(1.0);
}

fn instance_member_name_max_w(shown_count: usize) -> f32 {
    if shown_count <= 2 {
        170.0
    } else if shown_count <= 4 {
        128.0
    } else if shown_count <= 8 {
        102.0
    } else {
        88.0
    }
}

pub(crate) fn render_instance_member_strip(
    ui: &mut UiContext,
    state: &AppState,
    members: &[crate::state::InstanceMemberItem],
    player_count: i32,
    accent: Color,
) {
    let shown = members.len().min(12);
    let name_max_w = instance_member_name_max_w(shown);

    ui.row_wrap(|ui| {
        for m in members.iter().take(shown) {
            ui.row(|ui| {
                if let Some(tex) = state.main_textures.get(&m.image_key) {
                    ui.img(tex)
                        .w(18.0)
                        .h(18.0)
                        .fit(ImageFit::Cover)
                        .hexagon_pointy()
                        .r(2.0);
                } else {
                    let init = m
                        .name
                        .chars()
                        .next()
                        .unwrap_or('?')
                        .to_ascii_uppercase()
                        .to_string();
                    ui.col(|ui| {
                        ui.txt(&init)
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(accent);
                    })
                    .center()
                    .w(18.0)
                    .h(18.0)
                    .bg(crate::theme::tint_bg(accent, 30))
                    .hexagon_pointy()
                    .r(2.0);
                }
                ui.txt(&m.name)
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .max_w(name_max_w)
                    .ellipsis();
            })
            .align_center()
            .gap(4.0)
            .px(5.0)
            .py(2.0)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(4.5, 1.0);
        }

        let remaining = player_count.saturating_sub(shown as i32);
        if remaining > 0 {
            let more_txt = if shown == 0 {
                format!("{} in instance", remaining)
            } else {
                format!("+{} more", remaining)
            };
            ui.txt(&more_txt)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(accent)
                .px(6.0)
                .py(2.0)
                .bg(crate::theme::tint_bg(accent, 24))
                .bd(1.0, border_subtle())
                .bevel_rounded(4.5, 1.0);
        }
    })
    .w_frac(1.0)
    .gap(4.0)
    .pt(3.0);
}

fn instance_privacy_color(privacy: &str, accent: Color) -> Color {
    crate::widgets::privacy_badge_color(privacy, accent)
}

pub(crate) fn render_instance_detail_view(
    ui: &mut UiContext,
    state: &mut AppState,
    inst: &InstanceDetailSnapshot,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let priv_col = instance_privacy_color(&inst.privacy, accent);
    let shown_players = inst.player_count.max(inst.members.len() as i32);
    let max_players = inst.max_players.max(shown_players);

    ui.col(|ui| {
        // Header bar
        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_id_back", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::BACK, 14.0).fg(TEXT_PRIMARY);
                        let b = crate::i18n::t("common.back");
                        ui.txt(b.as_ref()).sz(crate::theme::fs(11.5)).semibold().fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(4.0);
                })
                .px(11.0)
                .py(6.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                let fallback = state.main_menu.active_tab.clone();
                crate::main_menu::nav_go_back(state, &fallback, actions);
            }

            icons::icon(ui, icons::INSTANCE, 17.0).fg(accent);
            ui.col(|ui| {
                let title = if inst.name.is_empty() {
                    "Instance Details"
                } else {
                    &inst.name
                };
                ui.txt(title).sz(crate::theme::fs(14.5)).bold().fg(TEXT_PRIMARY).ellipsis();
                if !inst.world_name.is_empty() {
                    ui.txt(&inst.world_name)
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .ellipsis();
                }
            })
            .gap(1.0)
            .grow(1.0);

            if !inst.loading && !inst.id.is_empty() {
                crate::widgets::copy_id_btn(
                    ui,
                    &mut state.main_gestures,
                    "mm_id_copy_id",
                    &inst.id,
                    accent,
                    actions,
                );
            }
        })
        .align_center()
        .px(12.0)
        .py(8.0)
        .gap(8.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.0, 2.0)
        .shadow(14.0, SHADOW_CARD).card_glow();

        if inst.loading {
            ui.col(|ui| {
                icons::icon(ui, icons::INSTANCE, 28.0).fg(accent);
                let li = crate::i18n::t("cb.loading_instance");
                ui.txt(li.as_ref())
                    .sz(crate::theme::fs(13.0))
                    .semibold()
                    .fg(TEXT_MUTED);
            })
            .center()
            .grow(1.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
            return;
        }

        if !inst.error.is_empty() {
            ui.col(|ui| {
                ui.txt(&inst.error).sz(crate::theme::fs(12.5)).fg(AMBER).wrap();
                if !inst.id.is_empty()
                    && crate::widgets::retry_btn(ui, "mm_id_retry", accent)
                {
                    push_click(actions);
                    actions.push(UiAction::ContentLoadInstanceDetail {
                        instance_id: inst.id.clone(),
                    });
                }
            })
            .center()
            .grow(1.0)
            .gap(10.0)
            .p(16.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
            return;
        }

        // Body: Left = World & Instance Overview + Actions | Right = Players in Instance
        ui.row(|ui| {
            // --- LEFT COLUMN: INSTANCE & WORLD OVERVIEW ---
            ui.col(|ui| {
                ui.scroll("mm_id_overview_scroll", |ui| {
                    // World hero banner
                    if let Some(tex) = state.main_textures.get(&inst.world_image_key) {
                        ui.img(tex)
                            .w_frac(1.0)
                            .h(152.0)
                            .fit(ImageFit::Cover)
                            .bevel_rounded(8.0, 1.5)
                            .bd(1.0, border_subtle());
                    } else {
                        ui.col(|ui| {
                            icons::icon(ui, icons::WORLD, 32.0).fg(TEXT_DIM);
                        })
                        .center()
                        .w_frac(1.0)
                        .h(152.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.0, 1.5);
                    }

                    // World info + View World button
                    ui.row(|ui| {
                        ui.col(|ui| {
                            let wname = if inst.world_name.is_empty() {
                                "Unknown World"
                            } else {
                                &inst.world_name
                            };
                            ui.txt(wname)
                                .sz(crate::theme::fs(14.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .ellipsis();
                            if !inst.world_author_name.is_empty() {
                                if ui
                                    .tap_btn_with("mm_id_world_author", |ui| {
                                        ui.txt(&format!("by {}", inst.world_author_name))
                                            .sz(crate::theme::fs(11.0))
                                            .fg(TEXT_MUTED)
                                            .ellipsis();
                                    })
                                    .p(0.0)
                                    .bg(Color::TRANSPARENT)
                                    .hover_bg(Color::TRANSPARENT)
                                    .borderless()
                                    .clicked()
                                    && !inst.world_author_id.is_empty()
                                {
                                    push_click(actions);
                                    crate::main_menu::push_nav_history(state);
                                    state.main_menu.user_detail_tab = 0;
                                    actions.push(UiAction::ContentCloseInstanceDetail);
                                    actions.push(UiAction::ContentCloseDetail);
                                    actions.push(UiAction::SocialLoadUserDetail {
                                        user_id: inst.world_author_id.clone(),
                                    });
                                }
                            }
                        })
                        .gap(2.0)
                        .grow(1.0);

                        if !inst.world_id.is_empty()
                            && ui
                                .tap_btn_with("mm_id_open_world", |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::WORLD, 12.5).fg(TEXT_PRIMARY);
                                        let wd = crate::i18n::t("cb.world_details");
                                ui.txt(wd.as_ref())
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .center()
                                    .gap(5.0);
                                })
                                .px(10.0)
                                .py(6.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.0, 1.3)
                                .clicked()
                        {
                            push_click(actions);
                            crate::main_menu::push_nav_history(state);
                            actions.push(UiAction::ContentCloseInstanceDetail);
                            actions.push(UiAction::ContentLoadDetail {
                                kind: String::from("world"),
                                id: inst.world_id.clone(),
                            });
                        }
                    })
                    .align_center()
                    .gap(8.0);

                    // Metadata chips row (Privacy / Region / Players / Game Mode)
                    ui.row(|ui| {
                        if !inst.privacy.is_empty() {
                            ui.row(|ui| {
                                ui.txt(&inst.privacy).sz(crate::theme::fs(11.0)).semibold().fg(priv_col);
                            })
                            .px(8.0)
                            .py(4.5)
                            .bg(crate::theme::tint_bg(priv_col, 28))
                            .bd(1.0, tint_alpha(priv_col, 130))
                            .bevel_rounded(5.5, 1.2);
                        }
                        if !inst.region.is_empty() {
                            ui.row(|ui| {
                                ui.txt(&inst.region).sz(crate::theme::fs(11.0)).semibold().fg(TEXT_PRIMARY);
                            })
                            .px(8.0)
                            .py(4.5)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(5.5, 1.2);
                        }
                        let cnt = format!("{shown_players} / {max_players} Players");
                        ui.row(|ui| {
                            ui.txt(&cnt).sz(crate::theme::fs(11.0)).semibold().fg(EMERALD);
                        })
                        .px(8.0)
                        .py(4.5)
                        .bg(crate::theme::tint_bg(EMERALD, 28))
                        .bd(1.0, tint_alpha(EMERALD, 130))
                        .bevel_rounded(5.5, 1.2);
                    })
                    .align_center()
                    .gap(6.0);

                    if !inst.game_mode_name.is_empty() {
                        ui.row(|ui| {
                            ui.txt("Game Mode").sz(crate::theme::fs(11.0)).fg(TEXT_DIM).grow(1.0);
                            ui.txt(&inst.game_mode_name)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        })
                        .align_center()
                        .px(10.0)
                        .py(6.5)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.5, 1.3);
                    }

                    // Instance Host / Owner card
                    if !inst.owner_name.is_empty() {
                        if ui
                            .tap_btn_with("mm_id_owner_card", |ui| {
                                ui.row(|ui| {
                                    if let Some(tex) = state.main_textures.get(&inst.owner_image_key) {
                                        ui.img(tex)
                                            .w(38.0)
                                            .h(38.0)
                                            .fit(ImageFit::Cover)
                                            .hexagon_pointy()
                                            .r(3.0)
                                            .bd(1.5, border_subtle());
                                    } else {
                                        let init = inst
                                            .owner_name
                                            .chars()
                                            .next()
                                            .unwrap_or('H')
                                            .to_ascii_uppercase()
                                            .to_string();
                                        ui.col(|ui| {
                                            ui.txt(&init)
                                                .sz(crate::theme::fs(14.0))
                                                .bold()
                                                .align(TextAlign::Center)
                                                .fg(accent);
                                        })
                                        .center()
                                        .w(38.0)
                                        .h(38.0)
                                        .bg(crate::theme::tint_bg(accent, 28))
                                        .bd(1.5, border_subtle())
                                        .hexagon_pointy()
                                        .r(3.0);
                                    }

                                    ui.col(|ui| {
                                        let ih = crate::i18n::t("cb.instance_host");
                            ui.txt(ih.as_ref())
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .fg(TEXT_DIM);
                                        ui.row(|ui| {
                                            ui.txt(&inst.owner_name)
                                                .sz(crate::theme::fs(12.0))
                                                .semibold()
                                                .fg(TEXT_PRIMARY)
                                                .ellipsis()
                                                .grow(1.0);
                                            if !inst.owner_rank.is_empty() {
                                                ui.txt(&inst.owner_rank)
                                                    .sz(crate::theme::fs(11.0))
                                                    .fg(TEXT_MUTED);
                                            }
                                        })
                                        .align_center()
                                        .gap(6.0);
                                    })
                                    .gap(2.0)
                                    .grow(1.0);
                                })
                                .align_center()
                                .gap(9.0)
                                .grow(1.0);
                            })
                            .p(8.0)
                            .bg(card_inner_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(7.5, 1.3)
                            .clicked()
                            && !inst.owner_id.is_empty()
                        {
                            push_click(actions);
                            crate::main_menu::push_nav_history(state);
                            state.main_menu.user_detail_tab = 0;
                            actions.push(UiAction::ContentCloseInstanceDetail);
                            actions.push(UiAction::ContentCloseDetail);
                            actions.push(UiAction::SocialLoadUserDetail {
                                user_id: inst.owner_id.clone(),
                            });
                        }
                    }

                    // Group card (if group instance)
                    if !inst.group_id.is_empty() && !inst.group_name.is_empty() {
                        if ui
                            .tap_btn_with("mm_id_group_card", |ui| {
                                ui.row(|ui| {
                                    if let Some(tex) = state.main_textures.get(&inst.group_image_key) {
                                        ui.img(tex)
                                            .w(36.0)
                                            .h(36.0)
                                            .fit(ImageFit::Cover)
                                            .bevel_rounded(6.0, 1.2)
                                            .bd(1.0, border_subtle());
                                    } else {
                                        icons::icon(ui, icons::PLAYERS, 20.0).fg(accent);
                                    }
                                    ui.col(|ui| {
                                        ui.txt(if inst.group_verified {
                                            "Verified Group Instance"
                                        } else {
                                            "Group Instance"
                                        })
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(Color::rgb(56, 189, 248));
                                        ui.txt(&inst.group_name)
                                            .sz(crate::theme::fs(12.0))
                                            .semibold()
                                            .fg(TEXT_PRIMARY)
                                            .ellipsis();
                                    })
                                    .gap(2.0)
                                    .grow(1.0);
                                })
                                .align_center()
                                .gap(9.0)
                                .grow(1.0);
                            })
                            .p(8.0)
                            .bg(card_inner_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, tint_alpha(Color::rgb(56, 189, 248), 95))
                            .bevel_rounded(7.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            crate::main_menu::push_nav_history(state);
                            actions.push(UiAction::ContentCloseInstanceDetail);
                            actions.push(UiAction::ContentCloseDetail);
                            actions.push(UiAction::SocialLoadGroupDetail {
                                group_id: inst.group_id.clone(),
                            });
                            state.main_menu.active_tab = String::from("friends");
                        }
                    }

                    if !inst.can_join && !inst.cannot_join_reason.is_empty() {
                        ui.row(|ui| {
                            ui.txt(&inst.cannot_join_reason)
                                .sz(crate::theme::fs(11.0))
                                .fg(AMBER)
                                .wrap()
                                .grow(1.0);
                        })
                        .p(8.0)
                        .bg(crate::theme::tint_bg(AMBER, 26))
                        .bd(1.0, tint_alpha(AMBER, 130))
                        .bevel_rounded(7.0, 1.3);
                    }
                })
                .grow(1.0)
                .gap(8.0);

                // Primary Action Buttons pinned at bottom of overview card
                ui.row(|ui| {
                    if ui
                        .tap_btn_with("mm_id_join", |ui| {
                            ui.txt(if inst.can_join {
                                "Join Instance"
                            } else {
                                "Cannot Join"
                            })
                            .sz(crate::theme::fs(12.0))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(if inst.can_join { TEXT_PRIMARY } else { TEXT_DIM })
                            .grow(1.0);
                        })
                        .grow(1.0)
                        .py(9.0)
                        .bg(if inst.can_join {
                            crate::theme::tint_bg(EMERALD, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(if inst.can_join {
                            crate::theme::tint_bg(EMERALD, 85)
                        } else {
                            tile_idle_bg()
                        })
                        .bd(
                            1.5,
                            if inst.can_join {
                                tint_alpha(EMERALD, 195)
                            } else {
                                border_subtle()
                            },
                        )
                        .bevel_rounded(7.0, 1.4)
                        .opacity(if inst.can_join { 1.0 } else { 0.55 })
                        .clicked()
                        && inst.can_join
                    {
                        push_click(actions);
                        actions.push(UiAction::ContentJoinInstance {
                            instance_id: inst.id.clone(),
                        });
                    }

                    if ui
                        .tap_btn_with("mm_id_portal", |ui| {
                            let dp = crate::i18n::t("common.drop_portal");
                            ui.txt(dp.as_ref())
                                .sz(crate::theme::fs(11.5))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                        })
                        .px(14.0)
                        .py(9.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(7.0, 1.4)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::ContentDropPortal {
                            instance_id: inst.id.clone(),
                        });
                    }
                })
                .gap(8.0);
            })
            .w(378.0)
            .h_frac(1.0)
            .p(11.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();

            // --- RIGHT COLUMN: PLAYERS IN INSTANCE ---
            ui.col(|ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::PLAYERS, 15.0).fg(accent);
                    ui.txt(&format!("Players in Instance ({})", inst.members.len()))
                        .sz(crate::theme::fs(12.5))
                        .bold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                })
                .align_center()
                .gap(6.0);

                if inst.members.is_empty() {
                    ui.col(|ui| {
                        icons::icon(ui, icons::PLAYERS, 28.0).fg(TEXT_DIM);
                        ui.txt("No visible players in this instance.")
                            .sz(crate::theme::fs(12.5))
                            .semibold()
                            .fg(TEXT_MUTED);
                    })
                    .center()
                    .grow(1.0)
                    .gap(6.0);
                } else {
                    ui.scroll("mm_id_members_scroll", |ui| {
                        for chunk in inst.members.chunks(2) {
                            ui.row(|ui| {
                                for m in chunk {
                                    if ui
                                        .tap_btn_with(&format!("mm_id_m_{}", m.id), |ui| {
                                            ui.row(|ui| {
                                                if let Some(tex) =
                                                    state.main_textures.get(&m.image_key)
                                                {
                                                    ui.img(tex)
                                                        .w(40.0)
                                                        .h(40.0)
                                                        .fit(ImageFit::Cover)
                                                        .hexagon_pointy()
                                                        .r(3.5)
                                                        .bd(1.5, border_subtle());
                                                } else {
                                                    let init = m
                                                        .name
                                                        .chars()
                                                        .next()
                                                        .unwrap_or('P')
                                                        .to_ascii_uppercase()
                                                        .to_string();
                                                    ui.col(|ui| {
                                                        ui.txt(&init)
                                                            .sz(crate::theme::fs(15.0))
                                                            .bold()
                                                            .align(TextAlign::Center)
                                                            .fg(accent);
                                                    })
                                                    .center()
                                                    .w(40.0)
                                                    .h(40.0)
                                                    .bg(crate::theme::tint_bg(accent, 30))
                                                    .bd(1.5, border_subtle())
                                                    .hexagon_pointy()
                                                    .r(3.5);
                                                }
                                                ui.txt(&m.name)
                                                    .sz(crate::theme::fs(12.5))
                                                    .semibold()
                                                    .fg(TEXT_PRIMARY)
                                                    .ellipsis()
                                                    .grow(1.0);
                                            })
                                            .align_center()
                                            .gap(10.0)
                                            .grow(1.0);
                                        })
                                        .grow(1.0)
                                        .p(8.5)
                                        .bg(card_inner_bg())
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(8.0, 1.3)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        crate::main_menu::push_nav_history(state);
                                        state.main_menu.user_detail_tab = 0;
                                        actions.push(UiAction::ContentCloseInstanceDetail);
                                        actions.push(UiAction::ContentCloseDetail);
                                        actions.push(UiAction::SocialLoadUserDetail {
                                            user_id: m.id.clone(),
                                        });
                                    }
                                }
                                for _ in chunk.len()..2 {
                                    ui.col(|_| {}).grow(1.0);
                                }
                            })
                            .gap(8.0);
                        }
                    })
                    .grow(1.0)
                    .gap(8.0);
                }
            })
            .grow(1.0)
            .h_frac(1.0)
            .p(11.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
        })
        .grow(1.0)
        .gap(9.0);
    })
    .grow(1.0)
    .gap(9.0);
}
