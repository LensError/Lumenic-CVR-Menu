use lumenic::{Color, ImageFit, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, ContentDetailSnapshot, InstanceDetailSnapshot, UiAction};
use crate::theme::{
    push_click, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg, EMERALD, RED,
    SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};

fn render_detail_metadata_badges(
    ui: &mut UiContext,
    detail: &ContentDetailSnapshot,
    accent: Color,
) {
    ui.row_wrap(|ui| {
        let (vis_lbl, vis_col) = if detail.is_public {
            ("Public", EMERALD)
        } else if detail.is_shared {
            ("Shared", Color::rgb(56, 189, 248))
        } else {
            ("Private", TEXT_MUTED)
        };
        ui.row(|ui| {
            ui.txt(vis_lbl)
                .sz(crate::theme::fs(10.0))
                .semibold()
                .fg(vis_col);
        })
        .px(8.0)
        .py(3.5)
        .bg(tint_alpha(vis_col, 28))
        .bd(1.0, tint_alpha(vis_col, 130))
        .bevel_rounded(5.0, 1.2);

        if !detail.file_size_text.is_empty() {
            ui.row(|ui| {
                ui.txt(&detail.file_size_text)
                    .sz(crate::theme::fs(10.0))
                    .semibold()
                    .fg(TEXT_PRIMARY);
            })
            .px(8.0)
            .py(3.5)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2);
        }

        if !detail.uploaded_at.is_empty() {
            ui.row(|ui| {
                ui.txt(&format!("Uploaded {}", detail.uploaded_at))
                    .sz(crate::theme::fs(10.0))
                    .fg(TEXT_MUTED);
            })
            .px(8.0)
            .py(3.5)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2);
        }

        if !detail.updated_at.is_empty() && detail.updated_at != detail.uploaded_at {
            ui.row(|ui| {
                ui.txt(&format!("Updated {}", detail.updated_at))
                    .sz(crate::theme::fs(10.0))
                    .fg(TEXT_MUTED);
            })
            .px(8.0)
            .py(3.5)
            .bg(tile_idle_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(5.0, 1.2);
        }

        for tag in &detail.tags {
            ui.row(|ui| {
                ui.txt(tag)
                    .sz(crate::theme::fs(10.0))
                    .semibold()
                    .fg(AMBER);
            })
            .px(8.0)
            .py(3.5)
            .bg(tint_alpha(AMBER, 26))
            .bd(1.0, tint_alpha(AMBER, 125))
            .bevel_rounded(5.0, 1.2);
        }

        for plat in detail.platforms.iter().take(2) {
            ui.row(|ui| {
                ui.txt(plat)
                    .sz(crate::theme::fs(10.0))
                    .semibold()
                    .fg(accent);
            })
            .px(8.0)
            .py(3.5)
            .bg(tint_alpha(accent, 24))
            .bd(1.0, tint_alpha(accent, 110))
            .bevel_rounded(5.0, 1.2);
        }
    })
    .align_center()
    .gap(6.0);
}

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

    let icon_p = match detail.kind.as_str() {
        "world" => icons::WORLD,
        "avatar" => icons::AVATAR,
        _ => icons::CUBE,
    };

    ui.col(|ui| {
        // Header bar with Back
        ui.row(|ui| {
            if ui
                .btn_with("mm_det_back", |ui| {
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
        .shadow(14.0, SHADOW_CARD);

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
            .shadow(14.0, SHADOW_CARD);
        } else if !detail.error.is_empty() {
            ui.col(|ui| {
                ui.txt(&detail.error).sz(crate::theme::fs(12.5)).fg(AMBER).wrap();
            })
            .center()
            .grow(1.0)
            .p(16.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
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
                                .sz(crate::theme::fs(9.5))
                                .semibold()
                                .fg(EMERALD)
                                .px(6.0)
                                .py(2.0)
                                .bg(tint_alpha(EMERALD, 28))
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
                                .h(340.0)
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
                            .h(340.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(9.0, 1.6);
                        }

                        if detail.kind == "avatar" {
                            ui.txt("3D Studio previews avatars worn in this instance")
                                .sz(crate::theme::fs(9.5))
                                .align(TextAlign::Center)
                                .fg(TEXT_DIM)
                                .w_frac(1.0);
                        }
                        ui.col(|_| {}).grow(1.0);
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
                                .btn_with("mm_det_wear_av", |ui| {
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
                                .bg(tint_alpha(EMERALD, if detail.is_current_avatar { 30 } else { 52 }))
                                .hover_bg(tint_alpha(EMERALD, 80))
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
                                    .btn_with("mm_det_open_aas", |ui| {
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
                            .btn_with("mm_det_spawn_prop", |ui| {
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
                            .bg(tint_alpha(accent, 52))
                            .hover_bg(tint_alpha(accent, 85))
                            .bd(1.5, tint_alpha(accent, 195))
                            .bevel_rounded(7.5, 1.4)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::ContentSpawnProp {
                                prop_id: detail.id.clone(),
                            });
                        }
                        ui.txt("Place to spawn - Right-Click (Desktop) or Grip (VR) to cancel")
                            .sz(crate::theme::fs(9.5))
                            .align(TextAlign::Center)
                            .fg(TEXT_DIM)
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
                                        .btn_with("mm_det_pin_btn", |ui| {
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
                                            tint_alpha(accent, 42)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(
                                            1.0,
                                            if is_pinned {
                                                tint_alpha(accent, 185)
                                            } else {
                                                border_subtle()
                                            },
                                        )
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
                                        .btn_with("mm_det_share_btn", |ui| {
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
                                        .bg(tint_alpha(accent, 34))
                                        .hover_bg(tint_alpha(accent, 64))
                                        .bd(1.0, tint_alpha(accent, 165))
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
                                        .btn_with("mm_det_release_share_btn", |ui| {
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
                                            tint_alpha(RED, 75)
                                        } else {
                                            tint_alpha(RED, 22)
                                        })
                                        .hover_bg(tint_alpha(RED, 65))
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
                                .sz(crate::theme::fs(10.0))
                                .fg(RED)
                                .wrap()
                                .w_frac(1.0);
                        }
                    }
                })
                .w(360.0)
                .h_frac(1.0)
                .p(11.0)
                .gap(9.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.5, 2.0)
                .shadow(14.0, SHADOW_CARD);

                // --- RIGHT DETAILS COLUMN: AUTHOR + METADATA + DESCRIPTION + FAVORITES ---
                ui.col(|ui| {
                    // Author Card
                    if !detail.author_name.is_empty() {
                        if ui
                            .btn_with("mm_det_author_card", |ui| {
                                ui.row(|ui| {
                                    if let Some(tex) =
                                        state.main_textures.get(&detail.author_image_key)
                                    {
                                        ui.img(tex)
                                            .w(42.0)
                                            .h(42.0)
                                            .fit(ImageFit::Cover)
                                            .hexagon_pointy()
                                            .r(3.5)
                                            .bd(1.5, tint_alpha(accent, 185));
                                    } else {
                                        let init = detail
                                            .author_name
                                            .chars()
                                            .next()
                                            .unwrap_or('A')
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
                                        .w(42.0)
                                        .h(42.0)
                                        .bg(tint_alpha(accent, 28))
                                        .bd(1.5, tint_alpha(accent, 160))
                                        .hexagon_pointy()
                                        .r(3.5);
                                    }

                                    ui.col(|ui| {
                                        let cr = crate::i18n::t("cb.creator");
                                    ui.txt(cr.as_ref()).sz(crate::theme::fs(9.5)).semibold().fg(TEXT_DIM);
                                        ui.txt(&detail.author_name)
                                            .sz(crate::theme::fs(13.0))
                                            .bold()
                                            .fg(TEXT_PRIMARY)
                                            .ellipsis();
                                    })
                                    .gap(2.0)
                                    .grow(1.0);

                                    if !detail.author_id.is_empty() {
                                        ui.row(|ui| {
                                            let vp = crate::i18n::t("cb.view_profile");
                                ui.txt(vp.as_ref())
                                                .sz(crate::theme::fs(10.0))
                                                .semibold()
                                                .fg(TEXT_MUTED);
                                            icons::icon(ui, icons::CHEVRON_RIGHT, 12.0)
                                                .fg(TEXT_DIM);
                                        })
                                        .align_center()
                                        .gap(3.0);
                                    }
                                })
                                .align_center()
                                .gap(10.0)
                                .grow(1.0);
                            })
                            .p(9.0)
                            .bg(card_inner_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(8.5, 1.5)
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

                    // Metadata Badges Row
                    render_detail_metadata_badges(ui, detail, accent);

                    // Description Card
                    ui.col(|ui| {
                        let desc_lbl = crate::i18n::t("cb.description");
                        ui.txt(desc_lbl.as_ref())
                            .sz(crate::theme::fs(10.5))
                            .semibold()
                            .fg(TEXT_DIM);
                        ui.scroll("mm_det_desc_scroll", |ui| {
                            let desc = if detail.description.trim().is_empty() {
                                "No description provided."
                            } else {
                                &detail.description
                            };
                            ui.txt(desc).sz(crate::theme::fs(12.0)).fg(TEXT_MUTED).wrap();
                        })
                        .grow(1.0)
                        .no_scrollbar();
                    })
                    .grow(1.0)
                    .p(10.0)
                    .gap(6.0)
                    .bg(card_inner_bg())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(8.5, 1.5);

                    // Compact Favorites / Categories dropdown trigger (opens searchable multi-select modal)
                    render_detail_categories_trigger(ui, state, detail, accent, actions);
                })
                .grow(1.0)
                .h_frac(1.0)
                .p(12.0)
                .gap(9.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.5, 2.0)
                .shadow(14.0, SHADOW_CARD);
            })
            .grow(1.0)
            .gap(9.0);
        } else {
            ui.row(|ui| {
                // Left: Banner (or 360 World Pano) + Description + Primary Actions
                ui.col(|ui| {
                    let has_pano = detail.kind == "world" && !detail.pano_url.is_empty();
                    let use_pano = has_pano
                        && state.main_menu.world_pano_enabled
                        && !crate::main_menu::has_active_modal(state);
                    if use_pano {
                        let [vw, vh] = ui.viewport_size();
                        let pano_target = format!("worldpano:{}", detail.pano_url);
                        let pano_resp = ui
                            .col(|ui| {
                                ui.row(|ui| {
                                    ui.txt("360° World Preview - Drag to look")
                                        .sz(crate::theme::fs(9.5))
                                        .semibold()
                                        .fg(TEXT_MUTED)
                                        .grow(1.0);
                                    if ui
                                        .btn_with("mm_det_pano_toggle_2d", |ui| {
                                            ui.txt("2D Image").sz(crate::theme::fs(9.5)).semibold().fg(TEXT_PRIMARY);
                                        })
                                        .px(7.0)
                                        .py(2.5)
                                        .bg(Color::rgba(11, 15, 24, 210))
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(4.5, 1.2)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        state.main_menu.world_pano_enabled = false;
                                    }
                                })
                                .align_center()
                                .gap(6.0);

                                ui.txt("").grow(1.0);
                            })
                            .w_frac(1.0)
                            .h(220.0)
                            .p(7.0)
                            .bg_radial(Color::rgb(26, 36, 54), Color::rgb(10, 14, 22))
                            .bd(1.0, tint_alpha(accent, 110))
                            .bevel_rounded(8.0, 1.3);

                        state.main_menu.aas_preview_rendered = true;
                        if let Some(r) = pano_resp.prev_rect() {
                            let stage_r = lumenic::Rect::new(
                                r.x + 2.0,
                                r.y + 26.0,
                                (r.w - 4.0).max(1.0),
                                (r.h - 28.0).max(1.0),
                            );
                            state.main_menu.aas_preview_rect =
                                Some([stage_r.x, stage_r.y, stage_r.w, stage_r.h]);

                            let norm = [
                                (stage_r.x / vw.max(1.0)).clamp(0.0, 1.0),
                                (stage_r.y / vh.max(1.0)).clamp(0.0, 1.0),
                                (stage_r.w / vw.max(1.0)).clamp(0.0, 1.0),
                                (stage_r.h / vh.max(1.0)).clamp(0.0, 1.0),
                            ];
                            let rect_changed = state
                                .main_menu
                                .aas_last_preview_sync
                                .map(|prev| {
                                    prev.iter()
                                        .zip(norm.iter())
                                        .any(|(a, b)| (a - b).abs() > 0.002)
                                })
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
                    } else {
                        if let Some(tex) = state.main_textures.get(&detail.image_key) {
                            ui.img(tex)
                                .w_frac(1.0)
                                .h(220.0)
                                .fit(ImageFit::Cover)
                                .bevel_rounded(8.0, 1.3);
                        } else {
                            ui.col(|ui| {
                                icons::icon(ui, icon_p, 42.0)
                                    .fg(Color::rgba(148, 163, 184, 75));
                            })
                            .center()
                            .w_frac(1.0)
                            .h(220.0)
                            .bg(card_inner_bg())
                            .bevel_rounded(8.0, 1.3);
                        }
                        if has_pano {
                            if ui
                                .btn_with("mm_det_pano_toggle_360", |ui| {
                                    let p360 = crate::i18n::t("cb.open_360_preview");
                                ui.txt(p360.as_ref())
                                        .sz(crate::theme::fs(10.5))
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .align(TextAlign::Center)
                                        .grow(1.0);
                                })
                                .w_frac(1.0)
                                .py(5.0)
                                .bg(tint_alpha(accent, 38))
                                .hover_bg(tint_alpha(accent, 68))
                                .bd(1.0, tint_alpha(accent, 150))
                                .bevel_rounded(5.5, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state.main_menu.world_pano_enabled = true;
                            }
                        }
                    }

                    // Creator card for World
                    if !detail.author_name.is_empty() {
                        if ui
                            .btn_with("mm_det_world_author_card", |ui| {
                                ui.row(|ui| {
                                    if let Some(tex) =
                                        state.main_textures.get(&detail.author_image_key)
                                    {
                                        ui.img(tex)
                                            .w(36.0)
                                            .h(36.0)
                                            .fit(ImageFit::Cover)
                                            .hexagon_pointy()
                                            .r(3.0)
                                            .bd(1.5, tint_alpha(accent, 175));
                                    } else {
                                        let init = detail
                                            .author_name
                                            .chars()
                                            .next()
                                            .unwrap_or('C')
                                            .to_ascii_uppercase()
                                            .to_string();
                                        ui.col(|ui| {
                                            ui.txt(&init)
                                                .sz(crate::theme::fs(13.5))
                                                .bold()
                                                .align(TextAlign::Center)
                                                .fg(accent);
                                        })
                                        .center()
                                        .w(36.0)
                                        .h(36.0)
                                        .bg(tint_alpha(accent, 28))
                                        .bd(1.5, tint_alpha(accent, 155))
                                        .hexagon_pointy()
                                        .r(3.0);
                                    }

                                    ui.col(|ui| {
                                        ui.txt("Creator").sz(crate::theme::fs(9.0)).semibold().fg(TEXT_DIM);
                                        ui.txt(&detail.author_name)
                                            .sz(crate::theme::fs(12.0))
                                            .bold()
                                            .fg(TEXT_PRIMARY)
                                            .ellipsis();
                                    })
                                    .gap(1.0)
                                    .grow(1.0);

                                    if !detail.author_id.is_empty() {
                                        ui.row(|ui| {
                                            let vp = crate::i18n::t("cb.view_profile");
                                ui.txt(vp.as_ref())
                                                .sz(crate::theme::fs(10.0))
                                                .semibold()
                                                .fg(TEXT_MUTED);
                                            icons::icon(ui, icons::CHEVRON_RIGHT, 12.0)
                                                .fg(TEXT_DIM);
                                        })
                                        .align_center()
                                        .gap(3.0);
                                    }
                                })
                                .align_center()
                                .gap(9.0)
                                .grow(1.0);
                            })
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

                    // Metadata Badges Row for World (file size, upload/updated dates, visibility, platforms)
                    render_detail_metadata_badges(ui, detail, accent);

                    ui.scroll("mm_det_desc_scroll", |ui| {
                        let desc = if detail.description.trim().is_empty() {
                            "No description provided."
                        } else {
                            &detail.description
                        };
                        ui.txt(desc).sz(crate::theme::fs(12.0)).fg(TEXT_MUTED).wrap();
                    })
                    .grow(1.0)
                    .no_scrollbar();

                    // Compact Favorites / Categories dropdown trigger (opens searchable multi-select modal)
                    render_detail_categories_trigger(ui, state, detail, accent, actions);

                    // Primary action buttons
                    ui.row(|ui| {
                        let home_fb = state
                            .main_gestures
                            .feedback_label("mm_det_set_home")
                            .map(|s| s.to_string());
                        if ui
                            .btn_with("mm_det_set_home", |ui| {
                                ui.row(|ui| {
                                    icons::icon(
                                        ui,
                                        if home_fb.is_some() { icons::CHECK } else { icons::HOME },
                                        15.0,
                                    )
                                    .fg(if home_fb.is_some() { EMERALD } else { accent });
                                    ui.txt(home_fb.as_deref().unwrap_or("Set as Home World"))
                                        .sz(crate::theme::fs(12.0))
                                        .semibold()
                                        .fg(if home_fb.is_some() { EMERALD } else { TEXT_PRIMARY });
                                })
                                .center()
                                .grow(1.0)
                                .gap(6.0);
                            })
                            .grow(1.0)
                            .py(9.0)
                            .bg(if home_fb.is_some() { tint_alpha(EMERALD, 36) } else { tile_idle_bg() })
                            .hover_bg(if home_fb.is_some() { tint_alpha(EMERALD, 52) } else { tile_idle_hover() })
                            .bd(1.0, if home_fb.is_some() { tint_alpha(EMERALD, 165) } else { border_subtle() })
                            .bevel_rounded(7.0, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            state
                                .main_gestures
                                .set_feedback("mm_det_set_home", "Home Set!", 1.6);
                            actions.push(UiAction::ContentSetHomeWorld {
                                world_id: detail.id.clone(),
                            });
                        }

                                if !detail.id.is_empty() && detail.error.is_empty() {
                                    let is_pinned = state.host.content.pinned_items.iter().any(|p| {
                                        p.kind.eq_ignore_ascii_case("world")
                                            && p.id.eq_ignore_ascii_case(&detail.id)
                                    });
                                    if ui
                                        .btn_with("mm_det_world_pin_btn", |ui| {
                                            ui.row(|ui| {
                                                icons::icon(ui, icons::PIN, 14.0).fg(if is_pinned {
                                                    accent
                                                } else {
                                                    TEXT_MUTED
                                                });
                                                ui.txt(if is_pinned {
                                                    "Pinned to QM"
                                                } else {
                                                    "Pin to QM"
                                                })
                                                .sz(crate::theme::fs(12.0))
                                                .semibold()
                                                .fg(if is_pinned {
                                                    TEXT_PRIMARY
                                                } else {
                                                    TEXT_MUTED
                                                });
                                            })
                                            .center()
                                            .grow(1.0)
                                            .gap(6.0);
                                        })
                                        .grow(1.0)
                                        .py(9.0)
                                        .bg(if is_pinned {
                                            tint_alpha(accent, 42)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(
                                            1.0,
                                            if is_pinned {
                                                tint_alpha(accent, 185)
                                            } else {
                                                border_subtle()
                                            },
                                        )
                                        .bevel_rounded(7.0, 1.3)
                                        .clicked()
                                    {
                                        push_click(actions);
                                        actions.push(UiAction::ContentTogglePin {
                                            kind: String::from("world"),
                                            id: detail.id.clone(),
                                        });
                                    }
                                }
                    })
                    .gap(8.0);
                })
                .grow(1.05)
                .h_frac(1.0)
                .p(12.0)
                .gap(10.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.5, 2.0)
                .shadow(14.0, SHADOW_CARD);

                // Right panel for Worlds: Active Instances + Create New Instance
                if detail.kind == "world" {
                    ui.col(|ui| {
                        // Create Instance Card
                        ui.col(|ui| {
                            let ci = crate::i18n::t("cb.create_instance");
                            ui.txt(ci.as_ref())
                                .sz(crate::theme::fs(13.0))
                                .bold()
                                .fg(TEXT_PRIMARY);
                            let my_groups = state.host.social.my_groups.clone();
                            let creating_inst = state.host.content.creating_instance;
                            let create_err = state.host.content.create_instance_error.clone();
                            crate::widgets::render_create_instance_form(
                                ui,
                                "mm_ci",
                                &detail.id,
                                &mut state.host.default_instance_privacy,
                                &mut state.host.default_instance_region,
                                &mut state.host.default_instance_group_id,
                                &my_groups,
                                creating_inst,
                                &create_err,
                                true,
                                accent,
                                actions,
                            );
                        })
                        .p(11.0)
                        .gap(7.0)
                        .bg(card_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(10.5, 2.0)
                        .shadow(14.0, SHADOW_CARD);

                        // Active Instances List
                        ui.col(|ui| {
                            ui.txt(&format!("Active Instances ({})", detail.instances.len()))
                                .sz(crate::theme::fs(13.0))
                                .bold()
                                .fg(TEXT_PRIMARY);

                            if detail.instances.is_empty() {
                                ui.col(|ui| {
                                    let ni = crate::i18n::t("cb.no_instances");
                                    ui.txt(ni.as_ref())
                                        .sz(crate::theme::fs(11.5))
                                        .fg(TEXT_DIM);
                                })
                                .center()
                                .grow(1.0);
                            } else {
                                ui.scroll("mm_det_inst_scroll", |ui| {
                                    for inst in &detail.instances {
                                        ui.col(|ui| {
                                            // Main clickable card body -> opens Instance Details
                                            if ui
                                                .btn_with(&format!("mm_det_inst_card_{}", inst.id), |ui| {
                                                    ui.col(|ui| {
                                                        ui.txt(&inst.name)
                                                            .sz(crate::theme::fs(12.0))
                                                            .semibold()
                                                            .fg(TEXT_PRIMARY)
                                                            .ellipsis();
                                                        let meta = format!(
                                                            "{} / {} players  |  {}",
                                                            inst.player_count,
                                                            inst.max_players.max(inst.player_count),
                                                            if inst.region.is_empty() {
                                                                "Global"
                                                            } else {
                                                                &inst.region
                                                            }
                                                        );
                                                        ui.txt(&meta)
                                                            .sz(crate::theme::fs(10.5))
                                                            .fg(TEXT_MUTED);

                                                        // Bottom player preview strip
                                                        if !inst.members.is_empty() || inst.player_count > 0 {
                                                            render_instance_member_strip(
                                                                ui,
                                                                state,
                                                                &inst.members,
                                                                inst.player_count,
                                                                accent,
                                                            );
                                                        }
                                                    })
                                                    .gap(2.5)
                                                    .grow(1.0);
                                                })
                                                .grow(1.0)
                                                .p(8.0)
                                                .bg(Color::TRANSPARENT)
                                                .hover_bg(tile_idle_hover())
                                                .borderless()
                                                .bevel_rounded(6.0, 1.2)
                                                .clicked()
                                            {
                                                push_click(actions);
                                                crate::main_menu::push_nav_history(state);
                                                actions.push(UiAction::ContentLoadInstanceDetail {
                                                    instance_id: inst.id.clone(),
                                                });
                                            }

                                            ui.row(|ui| {
                                                if ui
                                                    .btn_with(&format!("mm_det_join_{}", inst.id), |ui| {
                                                        let j = crate::i18n::t("common.join");
                                            ui.txt(j.as_ref())
                                                            .sz(crate::theme::fs(11.5))
                                                            .bold()
                                                            .align(TextAlign::Center)
                                                            .fg(TEXT_PRIMARY)
                                                            .grow(1.0);
                                                    })
                                                    .grow(2.0)
                                                    .py(7.5)
                                                    .bg(tint_alpha(EMERALD, 52))
                                                    .hover_bg(tint_alpha(EMERALD, 85))
                                                    .bd(1.5, tint_alpha(EMERALD, 195))
                                                    .bevel_rounded(6.5, 1.3)
                                                    .clicked()
                                                {
                                                    push_click(actions);
                                                    actions.push(UiAction::ContentJoinInstance {
                                                        instance_id: inst.id.clone(),
                                                    });
                                                }

                                                if ui
                                                    .btn_with(&format!("mm_det_portal_{}", inst.id), |ui| {
                                                        let p = crate::i18n::t("common.portal");
                                            ui.txt(p.as_ref())
                                                            .sz(crate::theme::fs(11.0))
                                                            .semibold()
                                                            .align(TextAlign::Center)
                                                            .fg(TEXT_PRIMARY)
                                                            .grow(1.0);
                                                    })
                                                    .grow(1.0)
                                                    .py(7.5)
                                                    .bg(tile_idle_bg())
                                                    .hover_bg(tile_idle_hover())
                                                    .bd(1.5, border_subtle())
                                                    .bevel_rounded(6.5, 1.3)
                                                    .clicked()
                                                {
                                                    push_click(actions);
                                                    actions.push(UiAction::ContentDropPortal {
                                                        instance_id: inst.id.clone(),
                                                    });
                                                }
                                            })
                                            .w_frac(1.0)
                                            .px(5.0)
                                            .pb(5.0)
                                            .gap(7.0);
                                        })
                                        .p(4.0)
                                        .gap(1.0)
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
                    })
                    .grow(1.15)
                    .h_frac(1.0)
                    .gap(9.0);
                }
            })
            .grow(1.0)
            .gap(10.0);
        }
    })
    .grow(1.0)
    .gap(9.0);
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
                            .btn_with("mm_share_refresh", |ui| {
                                icons::icon(ui, icons::RELOAD, 14.0).fg(TEXT_MUTED);
                            })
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
                            .btn_with("mm_share_close", |ui| {
                                icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_PRIMARY);
                            })
                            .p(6.0)
                            .bg(tile_idle_bg())
                            .hover_bg(tint_alpha(RED, 60))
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
                                .sz(crate::theme::fs(10.5))
                                .fg(RED)
                                .wrap()
                                .grow(1.0);
                        })
                        .px(9.0)
                        .py(6.0)
                        .bg(tint_alpha(RED, 28))
                        .bd(1.0, tint_alpha(RED, 130))
                        .bevel_rounded(6.0, 1.2);
                    } else if !detail.share_status.is_empty() {
                        ui.row(|ui| {
                            icons::icon(ui, icons::CHECK, 13.0).fg(EMERALD);
                            ui.txt(&detail.share_status)
                                .sz(crate::theme::fs(10.5))
                                .fg(EMERALD)
                                .ellipsis()
                                .grow(1.0);
                        })
                        .align_center()
                        .gap(6.0)
                        .px(9.0)
                        .py(6.0)
                        .bg(tint_alpha(EMERALD, 24))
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
                                                .btn_with(&row_btn_id, |ui| {
                                                    ui.txt(rev_lbl.as_ref())
                                                        .sz(crate::theme::fs(10.0))
                                                        .semibold()
                                                        .fg(RED);
                                                })
                                                .px(8.0)
                                                .py(4.0)
                                                .bg(tint_alpha(RED, 26))
                                                .hover_bg(tint_alpha(RED, 65))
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
                                .gap(5.0)
                                .no_scrollbar();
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
                                        .btn_with(id, |ui| {
                                            ui.txt(&lbl)
                                                .sz(crate::theme::fs(10.5))
                                                .semibold()
                                                .align(TextAlign::Center)
                                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                                .grow(1.0);
                                        })
                                        .grow(1.0)
                                        .py(5.5)
                                        .bg(if active {
                                            tint_alpha(accent, 52)
                                        } else {
                                            tile_idle_bg()
                                        })
                                        .hover_bg(tile_idle_hover())
                                        .bd(
                                            1.0,
                                            if active {
                                                tint_alpha(accent, 195)
                                            } else {
                                                border_subtle()
                                            },
                                        )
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
                                    )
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
                                                        .sz(crate::theme::fs(10.0))
                                                        .semibold()
                                                        .fg(EMERALD);
                                                })
                                                .align_center()
                                                .gap(3.0)
                                                .px(7.0)
                                                .py(3.5)
                                                .bg(tint_alpha(EMERALD, 24))
                                                .bd(1.0, tint_alpha(EMERALD, 110))
                                                .bevel_rounded(5.0, 1.1);
                                            } else {
                                                let sh_lbl = crate::i18n::t("cb.share");
                                                if ui
                                                    .btn_with(&btn_id, |ui| {
                                                        ui.txt(sh_lbl.as_ref())
                                                            .sz(crate::theme::fs(10.0))
                                                            .semibold()
                                                            .fg(TEXT_PRIMARY);
                                                    })
                                                    .px(9.0)
                                                    .py(4.0)
                                                    .bg(tint_alpha(accent, 45))
                                                    .hover_bg(tint_alpha(accent, 80))
                                                    .bd(1.0, tint_alpha(accent, 180))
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
                                .gap(5.0)
                                .no_scrollbar();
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
                .bd(1.5, accent)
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
        .btn_with("mm_det_cats_trigger", |ui| {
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
                        .sz(crate::theme::fs(10.0))
                        .bold()
                        .fg(AMBER)
                        .px(6.0)
                        .py(1.5)
                        .bg(tint_alpha(AMBER, 32))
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
            tint_alpha(AMBER, 26)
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
                                    .sz(crate::theme::fs(10.0))
                                    .semibold()
                                    .fg(AMBER)
                                    .px(7.0)
                                    .py(2.5)
                                    .bg(tint_alpha(AMBER, 30))
                                    .bd(1.0, tint_alpha(AMBER, 130))
                                    .bevel_rounded(5.0, 1.0);
                            }

                            if ui
                                .btn_with("mm_cat_pick_new", |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::ADD, 13.0).fg(accent);
                                        ui.txt("New")
                                            .sz(crate::theme::fs(10.5))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .align_center()
                                    .gap(3.0);
                                })
                                .px(8.0)
                                .py(4.5)
                                .bg(tint_alpha(accent, 34))
                                .hover_bg(tint_alpha(accent, 68))
                                .bd(1.0, tint_alpha(accent, 155))
                                .bevel_rounded(6.0, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state.main_menu.cb_create_cat_kind = Some(String::from(list_kind));
                                state.main_menu.cb_create_cat_input.set_text("");
                                actions.push(UiAction::ContentClearCategoryFeedback);
                            }

                            if ui
                                .btn_with("mm_cat_pick_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_PRIMARY);
                                })
                                .p(6.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tint_alpha(RED, 60))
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
                                )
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
                                        .btn_with(&format!("mm_cat_pick_row_{ckey}"), |ui| {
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
                                                    tint_alpha(AMBER, 38)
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
                                            tint_alpha(AMBER, 30)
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
                            .gap(5.0)
                            .no_scrollbar();
                        }
                    })
                    .w(480.0)
                    .h(430.0)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(24, 24, 24, 250))
                    .bd(1.5, accent)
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
                            .sz(crate::theme::fs(8.5))
                            .bold()
                            .align(TextAlign::Center)
                            .fg(accent);
                    })
                    .center()
                    .w(18.0)
                    .h(18.0)
                    .bg(tint_alpha(accent, 30))
                    .hexagon_pointy()
                    .r(2.0);
                }
                ui.txt(&m.name)
                    .sz(crate::theme::fs(9.5))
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
                .sz(crate::theme::fs(9.5))
                .semibold()
                .fg(accent)
                .px(6.0)
                .py(2.0)
                .bg(tint_alpha(accent, 24))
                .bd(1.0, tint_alpha(accent, 95))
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
                .btn_with("mm_id_back", |ui| {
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
                        .sz(crate::theme::fs(10.5))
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
        .shadow(14.0, SHADOW_CARD);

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
            .shadow(14.0, SHADOW_CARD);
            return;
        }

        if !inst.error.is_empty() {
            ui.col(|ui| {
                ui.txt(&inst.error).sz(crate::theme::fs(12.5)).fg(AMBER).wrap();
            })
            .center()
            .grow(1.0)
            .p(16.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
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
                                    .btn_with("mm_id_world_author", |ui| {
                                        ui.txt(&format!("by {}", inst.world_author_name))
                                            .sz(crate::theme::fs(10.5))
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
                                .btn_with("mm_id_open_world", |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::WORLD, 12.5).fg(TEXT_PRIMARY);
                                        let wd = crate::i18n::t("cb.world_details");
                                ui.txt(wd.as_ref())
                                            .sz(crate::theme::fs(10.5))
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
                                ui.txt(&inst.privacy).sz(crate::theme::fs(10.5)).semibold().fg(priv_col);
                            })
                            .px(8.0)
                            .py(4.5)
                            .bg(tint_alpha(priv_col, 28))
                            .bd(1.0, tint_alpha(priv_col, 130))
                            .bevel_rounded(5.5, 1.2);
                        }
                        if !inst.region.is_empty() {
                            ui.row(|ui| {
                                ui.txt(&inst.region).sz(crate::theme::fs(10.5)).semibold().fg(TEXT_PRIMARY);
                            })
                            .px(8.0)
                            .py(4.5)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(5.5, 1.2);
                        }
                        let cnt = format!("{shown_players} / {max_players} Players");
                        ui.row(|ui| {
                            ui.txt(&cnt).sz(crate::theme::fs(10.5)).semibold().fg(EMERALD);
                        })
                        .px(8.0)
                        .py(4.5)
                        .bg(tint_alpha(EMERALD, 28))
                        .bd(1.0, tint_alpha(EMERALD, 130))
                        .bevel_rounded(5.5, 1.2);
                    })
                    .align_center()
                    .gap(6.0);

                    if !inst.game_mode_name.is_empty() {
                        ui.row(|ui| {
                            ui.txt("Game Mode").sz(crate::theme::fs(10.5)).fg(TEXT_DIM).grow(1.0);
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
                            .btn_with("mm_id_owner_card", |ui| {
                                ui.row(|ui| {
                                    if let Some(tex) = state.main_textures.get(&inst.owner_image_key) {
                                        ui.img(tex)
                                            .w(38.0)
                                            .h(38.0)
                                            .fit(ImageFit::Cover)
                                            .hexagon_pointy()
                                            .r(3.0)
                                            .bd(1.5, tint_alpha(accent, 175));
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
                                        .bg(tint_alpha(accent, 28))
                                        .bd(1.5, tint_alpha(accent, 155))
                                        .hexagon_pointy()
                                        .r(3.0);
                                    }

                                    ui.col(|ui| {
                                        let ih = crate::i18n::t("cb.instance_host");
                            ui.txt(ih.as_ref())
                                            .sz(crate::theme::fs(9.5))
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
                                                    .sz(crate::theme::fs(9.5))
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
                            .btn_with("mm_id_group_card", |ui| {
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
                                        .sz(crate::theme::fs(9.5))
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
                        .bg(tint_alpha(AMBER, 26))
                        .bd(1.0, tint_alpha(AMBER, 130))
                        .bevel_rounded(7.0, 1.3);
                    }
                })
                .grow(1.0)
                .gap(8.0)
                .no_scrollbar();

                // Primary Action Buttons pinned at bottom of overview card
                ui.row(|ui| {
                    if ui
                        .btn_with("mm_id_join", |ui| {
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
                            tint_alpha(EMERALD, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(if inst.can_join {
                            tint_alpha(EMERALD, 85)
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
                        .btn_with("mm_id_portal", |ui| {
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
            .shadow(14.0, SHADOW_CARD);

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
                                        .btn_with(&format!("mm_id_m_{}", m.id), |ui| {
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
                                                        .bd(1.5, tint_alpha(accent, 160));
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
                                                    .bg(tint_alpha(accent, 30))
                                                    .bd(1.5, tint_alpha(accent, 160))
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
                    .gap(8.0)
                    .no_scrollbar();
                }
            })
            .grow(1.0)
            .h_frac(1.0)
            .p(11.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .grow(1.0)
        .gap(9.0);
    })
    .grow(1.0)
    .gap(9.0);
}
