use lumenic::{App, Color, ImageFit, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, GroupModPromptSnapshot, UiAction};
use crate::theme::{
    push_click, resolve_player_accent, tint_alpha, AMBER, border_subtle, card_bg, card_inner_bg,
    EMERALD, RED, SHADOW_CARD, TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};
use crate::uilib_view::{render_uilib_modal, render_uilib_page, render_uilib_toast};

#[allow(clippy::too_many_arguments)]
fn action_tile(
    ui: &mut UiContext,
    gestures: &mut crate::state::ButtonGestureState,
    id: &str,
    icon_path: &str,
    label: &str,
    status: &str,
    active: bool,
    enabled: bool,
    active_color: Color,
    hold_secs: Option<f32>,
    hold_color: Color,
) -> (bool, bool, Option<lumenic::Rect>) {
    let c = crate::widgets::resolve_tile_colors(active, enabled, active_color);

    let compact = crate::theme::fs(10.0) > 12.0;
    let icon_sz = if compact { 14.0 } else { 17.0 };
    let inner_gap = if compact { 1.0 } else { 2.0 };
    let tile_pad = if compact { 3.0 } else { crate::theme::pad(4.0) };

    let resp = ui
        .btn_with(id, |ui| {
            ui.col(|ui| {
                icons::icon(ui, icon_path, icon_sz).fg(c.icon);
                ui.txt(label)
                    .sz(crate::theme::fs(12.0).min(15.0))
                    .semibold()
                    .align(TextAlign::Center)
                    .fg(c.title)
                    .ellipsis()
                    .w_frac(1.0);
                ui.txt(status)
                    .sz(crate::theme::fs(9.5).min(12.0))
                    .medium()
                    .align(TextAlign::Center)
                    .fg(c.status)
                    .ellipsis()
                    .w_frac(1.0);
            })
            .center()
            .gap(inner_gap)
            .grow(1.0);
        })
        .grow(1.0)
        .h_frac(1.0)
        .min_h(if compact { 46.0 } else { crate::theme::tile_min_h() })
        .p(tile_pad)
        .bg(c.bg)
        .hover_bg(c.hover_bg)
        .bd(if active { 1.5 } else { 1.0 }, c.border)
        .bevel_rounded(7.8, 1.3)
        .opacity(if enabled { 1.0 } else { 0.52 });

    let rect = resp.prev_rect();
    if !enabled {
        return (false, false, rect);
    }
    if let Some(secs) = hold_secs {
        let hovered = resp.hovered();
        let clicked = resp.clicked();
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
        (g.clicked, g.long_pressed, rect)
    } else {
        (resp.clicked(), false, rect)
    }
}

/// Renders the Milestone 2+ Obsidian Slate + Player Accent Quick Menu with Player PFP and UILib Mods.
pub fn render_quick_menu(
    ui: &mut UiContext,
    _app: &mut App,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
) {
    let vol_max = state.host.audio_volume_max.max(100);
    // Sync volume sliders whenever CVR settings change externally.
    if state.host.audio_master != state.quick.last_host_master {
        state.quick.last_host_master = state.host.audio_master;
        state.quick.master_slider = state.host.audio_master.clamp(0, vol_max) as f32;
    }
    if state.host.audio_voice != state.quick.last_host_voice {
        state.quick.last_host_voice = state.host.audio_voice;
        state.quick.voice_slider = state.host.audio_voice.clamp(0, vol_max) as f32;
    }
    if state.host.audio_video_player != state.quick.last_host_video {
        state.quick.last_host_video = state.host.audio_video_player;
        state.quick.video_slider = state.host.audio_video_player.clamp(0, vol_max) as f32;
    }

    crate::theme::begin_frame(state);
    crate::i18n::set_active_locale(&state.host.ui_language);
    let accent = resolve_player_accent(state);
    state.quick.avatar_preview_rendered = false;
    let active_uilib_page = state.host.uilib.active_page.take();
    let active_ext_page = state.extensions.qm_active_page.take();
    let ext_tabs = std::mem::take(&mut state.extensions.qm_tabs);
    let tabs = std::mem::take(&mut state.host.uilib.tabs);

    // Menu-wide textured cursor-follow glow shader positioned behind all cards
    let shader_uniforms = crate::widgets::compute_bg_glow_uniforms(
        ui,
        state.quick.qm_root_rect,
        accent,
    );

    let outer_resp = ui
        .zstack(|ui| {
            crate::widgets::render_bg_glow(ui, "qm_bg_glow", 0x4C55_4D01, shader_uniforms);

            ui.col(|ui| {
        // =====================================================================
        // 1. TOP TELEMETRY & PLAYER PFP CARD
        // =====================================================================
        ui.row(|ui| {
            // Clickable Player PFP + Greeting + World (opens local player's own QM Player Details page)
            if ui
                .btn_with("qm_btn_local_profile", |ui| {
                    ui.row(|ui| {
                        let pfp_key = if state.host.local_pfp_key.is_empty() {
                            "local_pfp"
                        } else {
                            &state.host.local_pfp_key
                        };
                        if let Some(tex) = state.quick_textures.get(pfp_key) {
                            ui.img(tex)
                                .w(40.0)
                                .h(40.0)
                                .fit(ImageFit::Cover)
                                .hexagon_pointy().r(3.5)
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
                                    .sz(crate::theme::fs(16.0))
                                    .bold()
                                    .align(TextAlign::Center)
                                    .fg(accent);
                            })
                            .center()
                            .w(40.0)
                            .h(40.0)
                            .bg(tint_alpha(accent, 34))
                            .bd(2.0, border_subtle())
                            .hexagon_pointy().r(3.5);
                        }

                        ui.col(|ui| {
                            let user = if state.host.username.is_empty() {
                                "Player"
                            } else {
                                &state.host.username
                            };
                            let greeting = format!("Welcome, {user}");
                            ui.txt(&greeting).sz(crate::theme::fs(14.5)).bold().fg(TEXT_PRIMARY);

                            let world_raw = if state.host.world_name.is_empty() {
                                "Local World"
                            } else {
                                &state.host.world_name
                            };
                            let world: String = if world_raw.chars().count() > 46 {
                                let mut s: String = world_raw.chars().take(43).collect();
                                s.push_str("...");
                                s
                            } else {
                                world_raw.to_owned()
                            };
                            ui.txt(&world).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED);
                        })
                        .gap(1.5)
                        .grow(1.0);
                    })
                    .align_center()
                    .gap(9.0)
                    .grow(1.0);
                })
                .px(4.0)
                .py(2.0)
                .bg(Color::TRANSPARENT)
                .hover_bg(Color::rgba(148, 163, 184, 24))
                .borderless()
                .bevel_rounded(7.0, 1.3)
                .grow(1.0)
                .clicked()
            {
                state.quick.go_home_confirm = false;
                state.quick.show_info_modal = false;
                push_click(actions);
                actions.push(UiAction::OpenLocalPlayerQmPage);
            }

            // Slim clickable Telemetry Pill (FPS + Ping -> System Info modal) + Right-Aligned Clock
            ui.row(|ui| {
                let fps_col = if state.host.fps >= 60 {
                    EMERALD
                } else if state.host.fps >= 36 {
                    AMBER
                } else {
                    RED
                };
                let fps_txt = format!("{} FPS", state.host.fps.max(0));
                let ping_txt = format!("{} ms", state.host.game_ping.max(0));

                if ui
                    .btn_with("qm_btn_fps_info", |ui| {
                        ui.row(|ui| {
                            ui.col(|_| {})
                                .w(6.0)
                                .h(6.0)
                                .r(3.0)
                                .bg(fps_col);
                            ui.txt(&fps_txt).sz(crate::theme::fs(11.5)).bold().fg(fps_col);
                            ui.col(|_| {})
                                .w(1.0)
                                .h(12.0)
                                .bg(Color::rgba(148, 163, 184, 65));
                            ui.txt(&ping_txt).sz(crate::theme::fs(11.0)).semibold().fg(TEXT_MUTED);
                        })
                        .align_center()
                        .gap(6.0);
                    })
                    .h(crate::theme::text_box(36.0))
                    .bg(if state.quick.show_info_modal {
                        tint_alpha(accent, 45)
                    } else {
                        card_inner_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if state.quick.show_info_modal { tint_alpha(accent, 175) } else { border_subtle() })
                    .px(10.0)
                    .py(0.0)
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    state.quick.show_info_modal = !state.quick.show_info_modal;
                }

                ui.col(|_| {})
                    .w(1.0)
                    .h(crate::theme::text_box(28.0))
                    .bg(Color::rgba(148, 163, 184, 55));

                ui.col(|ui| {
                    let clock = if state.host.clock_text.is_empty() {
                        "--:--"
                    } else {
                        &state.host.clock_text
                    };
                    ui.txt(clock)
                        .sz(crate::theme::fs(15.5))
                        .bold()
                        .align(TextAlign::Right)
                        .fg(TEXT_PRIMARY)
                        .w_frac(1.0);
                    if !state.host.date_text.is_empty() {
                        ui.txt(&state.host.date_text)
                            .sz(crate::theme::fs(10.0))
                            .medium()
                            .align(TextAlign::Right)
                            .fg(TEXT_MUTED)
                            .w_frac(1.0);
                    }
                })
                .w(crate::theme::text_box(78.0))
                .pt(2.0)
                .gap(1.0);
            })
            .align_center()
            .gap(10.0);
        })
        .align_center()
        .px(11.0)
        .py(7.0)
        .gap(10.0)
        .bg(card_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.9, 2.0)
        .shadow(14.0, SHADOW_CARD);

        // =====================================================================
        // 2. NATIVE FOLDER TABS + CONTENT TRAY
        // =====================================================================
        ui.col(|ui| {
            render_quick_native_tabs(
                ui,
                state,
                actions,
                &tabs,
                &ext_tabs,
                active_ext_page.as_ref(),
                active_ext_page.is_some(),
                accent,
            );

            ui.col(|ui| {
                if let Some(ref ext_page) = active_ext_page {
                    crate::ext_view::render_ext_page(ui, state, "quick", ext_page, accent, actions);
                } else if let Some(ref page) = active_uilib_page {
                    render_uilib_page(ui, state, page, accent, actions);
                } else {
                    crate::ext_view::render_slot_only(ui, state, "quick", "qm.home.banner", accent, actions);
                    render_home_center(ui, state, accent, actions);
                }
            })
            .grow(1.0)
            .w_frac(1.0)
            .p(4.0)
            .gap(8.0)
            .bg(card_bg())
            .bd(1.5, border_subtle())
            .bevel_rounded(10.1, 2.0)
            .shadow(12.0, SHADOW_CARD);
        })
        .grow(1.0)
        .w_frac(1.0)
        .gap(-2.0);

        // =====================================================================
        // 3. UILIB AND EXTENSION TAB BAR
        // =====================================================================
        render_quick_addon_tabs(
            ui,
            state,
            actions,
            &tabs,
            &ext_tabs,
            active_ext_page.as_ref(),
            accent,
        );
        state.host.uilib.active_page = active_uilib_page;
        state.extensions.qm_active_page = active_ext_page;
        state.extensions.qm_tabs = ext_tabs;
        state.host.uilib.tabs = tabs;
    })
            .w_frac(1.0)
            .h_frac(1.0)
            .px(24.0)
            .py(38.0)
            .gap(10.0);

            if !state.host.disclaimer_accepted {
                crate::settings_view::render_first_use_disclaimer_modal(
                    ui, state, accent, actions, "qm",
                );
            } else if crate::onboarding::is_quick_tour_active(state) {
                crate::onboarding::render_quick_tour_overlay(ui, state, accent, actions);
            } else if state.host.show_whats_new {
                crate::settings_view::render_whats_new_modal(
                    ui, state, accent, actions, "qm",
                );
            } else if state.host.update_status.show_modal {
                crate::settings_view::render_mod_update_modal(
                    ui, state, accent, actions, "qm",
                );
            } else if let Some(alert) = state.host.system_alert.take() {
                if crate::settings_view::render_system_alert_modal(
                    ui, &alert, accent, actions, "qm",
                ) {
                    state.host.system_alert = Some(alert);
                }
            } else if let Some(ext_modal) = state.extensions.qm_modal.take() {
                crate::ext_view::render_ext_modal(ui, state, "quick", &ext_modal, accent, actions);
                state.extensions.qm_modal = Some(ext_modal);
            } else if let Some(modal) = state.host.uilib.modal.take() {
                render_uilib_modal(ui, state, &modal, accent, actions);
                state.host.uilib.modal = Some(modal);
            } else if let Some(prompt) = state.host.content.group_mod_prompt.take() {
                state.quick.qm_world_modal = None;
                render_group_mod_prompt_modal(ui, &prompt, accent, actions, "qm");
                state.host.content.group_mod_prompt = Some(prompt);
            } else if let Some((world_id, world_name)) = state.quick.qm_world_modal.take() {
                if render_qm_world_instance_modal(ui, state, &world_id, &world_name, accent, actions)
                {
                    state.quick.qm_world_modal = Some((world_id, world_name));
                }
            } else if state.quick.qm_presets_open {
                render_qm_presets_drawer(ui, state, accent, actions);
            } else if state.quick.show_info_modal {
                render_system_info_modal(ui, state, accent, actions);
            }
            render_uilib_toast(ui, &state.host.uilib.toast, accent);
        })
        .w_frac(1.0)
        .h_frac(1.0);

    if let Some(r) = outer_resp.prev_rect() {
        state.quick.qm_root_rect = Some([r.x, r.y, r.w, r.h]);
    }

    if !state.quick.avatar_preview_rendered {
        state.quick.avatar_preview_rect = None;
        if state.quick.avatar_preview_dragging {
            state.quick.avatar_preview_dragging = false;
            actions.push(UiAction::AvatarPreviewRotate {
                delta: 0.0,
                is_dragging: false,
            });
        }
        if state.quick.last_avatar_preview_sync.take().is_some() {
            state.quick.avatar_preview_target.clear();
            actions.push(UiAction::SyncAvatarPreview {
                surface_id: 1,
                active: false,
                target: String::new(),
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            });
        }
    }

    if !state.quick.hovered_tooltip.is_empty() {
        let tip = state.quick.hovered_tooltip.clone();
        crate::main_menu::render_floating_tooltip(
            ui,
            &tip,
            accent,
            &mut state.quick.tooltip_layout,
        );
    }
    state.quick.hovered_tooltip.clear();
}

fn info_stat_row(ui: &mut UiContext, label: &str, value: &str, value_col: Color) {
    crate::widgets::info_stat_row(ui, label, value, value_col, 9.0);
}

fn render_system_info_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.overlay(|ui| {
        ui.zstack(|ui| {
            if crate::theme::modal_scrim(ui, "qm_info_modal_scrim_fx", "qm_info_modal_scrim") {
                push_click(actions);
                state.quick.show_info_modal = false;
            }

            ui.col(|ui| {
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            ui.txt(crate::i18n::t("qm.system_telemetry").as_ref())
                                .sz(crate::theme::fs(15.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            if ui
                                .btn_with("qm_info_modal_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .p(5.0)
                                .bg(Color::TRANSPARENT)
                                .hover_bg(Color::rgba(239, 68, 68, 80))
                                .bevel_rounded(4.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                state.quick.show_info_modal = false;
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
                        let fps_val = format!("{} FPS", state.host.fps.max(0));
                        info_stat_row(ui, crate::i18n::t("mm.frame_rate").as_ref(), &fps_val, fps_col);

                        let gping_val = format!("{} ms", state.host.game_ping.max(0));
                        info_stat_row(ui, crate::i18n::t("mm.game_ping").as_ref(), &gping_val, TEXT_PRIMARY);

                        let vping_val = format!("{} ms", state.host.voice_ping.max(0));
                        info_stat_row(ui, crate::i18n::t("mm.voice_ping").as_ref(), &vping_val, TEXT_PRIMARY);

                        let mode_val = if state.host.is_vr { "VR" } else { "Desktop" };
                        info_stat_row(ui, "Mode", mode_val, accent);

                        let world_val = if state.host.world_name.is_empty() {
                            "Local World"
                        } else {
                            &state.host.world_name
                        };
                        info_stat_row(ui, "World", world_val, TEXT_PRIMARY);

                        let flight_val = if !state.host.flight_allowed {
                            "Locked by World"
                        } else if state.host.is_flying {
                            "Active"
                        } else {
                            "Allowed"
                        };
                        info_stat_row(
                            ui,
                            "Flight",
                            flight_val,
                            if state.host.flight_allowed {
                                EMERALD
                            } else {
                                AMBER
                            },
                        );

                        let fbt_val = if !state.host.fbt_available {
                            "No Trackers"
                        } else if state.host.fbt_enabled {
                            "Active"
                        } else {
                            "Ready (Off)"
                        };
                        info_stat_row(ui, "Full Body Tracking", fbt_val, TEXT_PRIMARY);

                        if state.host.perf_logging {
                            let timing_val = format!(
                                "S {:.1} | R {:.1} | U {:.1} | B {:.1} ms",
                                state.host.qm_step_ms,
                                state.host.qm_readback_ms,
                                state.host.qm_upload_ms,
                                state.host.qm_blit_ms
                            );
                            info_stat_row(ui, "Frame Cost", &timing_val, EMERALD);
                        }
                    })
                    .w(380.0)
                    .p(16.0)
                    .gap(7.0)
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

fn is_folder_uilib_tab(tab: &crate::state::UiLibTab) -> bool {
    matches!(
        tab.kind.as_str(),
        "home" | "players" | "props" | "toolbox"
    )
}

fn is_lumenic_extensions_tab(tab: &crate::ext::ExtTabSnapshot) -> bool {
    tab.ext_id.eq_ignore_ascii_case("hub:lumenic.mods")
        || (tab.id.eq_ignore_ascii_case("index")
            && tab.label.eq_ignore_ascii_case("Extensions"))
}

fn render_quick_folder_ext_tab(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    tab: &crate::ext::ExtTabSnapshot,
    active_ext_page: Option<&crate::ext::ExtPageSnapshot>,
    accent: Color,
) {
    let tab_btn_id = format!("qm_ext_folder_{}_{}", tab.ext_id, tab.id);
    let is_active = active_ext_page
        .is_some_and(|page| page.ext_id == tab.ext_id && page.tab_id == tab.id);
    let (bg, hover_bg, bd) = if is_active {
        (card_bg(), tint_alpha(accent, 52), tint_alpha(accent, 175))
    } else {
        (tile_idle_bg(), tile_idle_hover(), border_subtle())
    };

    let resp = ui
        .btn_with(&tab_btn_id, |ui| {
            ui.row(|ui| {
                if !tab.icon_key.is_empty() {
                    if let Some(tex) = state.quick_textures.get(&tab.icon_key) {
                        ui.img(tex)
                            .w(18.0)
                            .h(18.0)
                            .fit(ImageFit::Contain)
                            .bevel_rounded(3.5, 1.2);
                    } else {
                        let icon = if tab.icon.is_empty() {
                            icons::PUZZLE
                        } else {
                            &tab.icon
                        };
                        icons::icon(ui, icon, 16.0)
                            .fg(if is_active { accent } else { TEXT_MUTED });
                    }
                } else {
                    let icon = if tab.icon.is_empty() {
                        icons::PUZZLE
                    } else {
                        &tab.icon
                    };
                    icons::icon(ui, icon, 16.0)
                        .fg(if is_active { accent } else { TEXT_MUTED });
                }

                ui.txt(if tab.label.is_empty() {
                    "Extensions"
                } else {
                    &tab.label
                })
                .sz(crate::theme::fs(12.0))
                .semibold()
                .fg(if is_active {
                    TEXT_PRIMARY
                } else {
                    TEXT_MUTED
                })
                .ellipsis()
                .grow(1.0);

                if !tab.badge.is_empty() {
                    ui.txt(&tab.badge)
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
            .gap(6.0)
            .grow(1.0);
        })
        .min_w(crate::theme::text_box(88.0))
        .max_w(crate::theme::text_box(132.0))
        .h(crate::theme::text_box(32.0))
        .px(10.0)
        .py(5.0)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if is_active { 1.5 } else { 1.0 }, bd)
        .bevel_corners_rounded(7.0, 7.0, 3.0, 3.0, 1.8)
        .clicked();

    if resp {
        state.quick.go_home_confirm = false;
        push_click(actions);
        actions.push(UiAction::ExtSelectTab {
            surface: String::from("quick"),
            tab_id: format!("{}:{}", tab.ext_id, tab.id),
        });
    }
}

fn render_quick_native_tab(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    tab: &crate::state::UiLibTab,
    suppress_active: bool,
    accent: Color,
) {
    let tab_btn_id = format!("qm_tab_{}", tab.id);
    let is_props = tab.kind == "props";
    let del_active = is_props && state.host.prop_delete_mode;
    let charging = is_props && state.quick_gestures.is_charging(&tab.id);
    let is_active = tab.active && !suppress_active;
    let is_highlighted = is_active || del_active;
    let tab_accent = if del_active { RED } else { accent };
    let (bg, hover_bg, bd) = if is_highlighted {
        (
            card_bg(),
            tint_alpha(tab_accent, 52),
            tint_alpha(tab_accent, 175),
        )
    } else {
        (tile_idle_bg(), tile_idle_hover(), border_subtle())
    };

    let tab_resp = ui
        .btn_with(&tab_btn_id, |ui| {
            ui.row(|ui| {
                let icon = match tab.kind.as_str() {
                    "home" => icons::HOME,
                    "players" => icons::PLAYERS,
                    "props" if del_active => icons::TRASH,
                    "props" => icons::CUBE,
                    "toolbox" => icons::TOOLBOX,
                    _ => icons::PUZZLE,
                };
                icons::icon(ui, icon, 16.0).fg(if is_highlighted {
                    tab_accent
                } else {
                    TEXT_MUTED
                });

                let tab_lbl = if is_props {
                    if charging {
                        if del_active {
                            crate::i18n::t("dock.exit_del_progress")
                        } else {
                            crate::i18n::t("dock.delete_progress")
                        }
                    } else if del_active {
                        crate::i18n::t("dock.del_mode")
                    } else {
                        std::borrow::Cow::Borrowed(tab.label.as_str())
                    }
                } else {
                    std::borrow::Cow::Borrowed(tab.label.as_str())
                };
                ui.txt(tab_lbl.as_ref())
                    .sz(crate::theme::fs(12.0))
                    .semibold()
                    .fg(if is_highlighted {
                        TEXT_PRIMARY
                    } else {
                        TEXT_MUTED
                    })
                    .ellipsis()
                    .grow(1.0);

                if !tab.status_dots.is_empty() {
                    ui.row(|ui| {
                        for hex in tab.status_dots.iter().take(4) {
                            let dot_col =
                                crate::uilib_view::parse_hex_rgb(hex).unwrap_or(accent);
                            ui.col(|_| {})
                                .w(5.0)
                                .h(5.0)
                                .r(2.5)
                                .bg(dot_col);
                        }
                    })
                    .align_center()
                    .gap(2.5);
                }
            })
            .align_center()
            .gap(6.0)
            .grow(1.0);
        })
        .min_w(crate::theme::text_box(88.0))
        .max_w(crate::theme::text_box(132.0))
        .h(crate::theme::text_box(32.0))
        .px(10.0)
        .py(5.0)
        .bg(bg)
        .hover_bg(hover_bg)
        .bd(if is_highlighted { 1.5 } else { 1.0 }, bd)
        .bevel_corners_rounded(7.0, 7.0, 3.0, 3.0, 1.8);

    if is_props && tab_resp.hovered() {
        let tip = if del_active {
            crate::i18n::t("dock.props_del_tip")
        } else {
            crate::i18n::t("dock.props_tip")
        };
        state.quick.hovered_tooltip = tip.into_owned();
    }

    let tab_rect = tab_resp.prev_rect();
    if is_props {
        if let Some(r) = tab_rect {
            state.quick.spotlight_rects.insert("qm_tab_props", r);
        }
    }
    let g = crate::widgets::eval_button_gestures(
        &mut state.quick_gestures,
        &tab.id,
        true,
        tab_resp.hovered(),
        tab_resp.clicked(),
        tab_resp.double_clicked(),
        is_props,
        is_props.then_some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
    );
    if g.hold_progress > 0.0 {
        crate::widgets::render_long_press_fill(ui, tab_rect, g.hold_progress, RED);
    }
    if g.long_pressed {
        state.quick.go_home_confirm = false;
        push_click(actions);
        actions.push(UiAction::TogglePropDeleteMode);
    } else if g.double_clicked {
        state.quick.go_home_confirm = false;
        push_click(actions);
        crate::main_menu::nav_reset_to_tab(state, "props", actions);
        actions.push(UiAction::OpenMainMenuPage {
            page: String::from("props"),
        });
    } else if g.clicked {
        state.quick.go_home_confirm = false;
        push_click(actions);
        actions.push(UiAction::UiLibSelectTab {
            tab_id: tab.id.clone(),
        });
    }
}

fn render_quick_native_tabs(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    tabs: &[crate::state::UiLibTab],
    ext_tabs: &[crate::ext::ExtTabSnapshot],
    active_ext_page: Option<&crate::ext::ExtPageSnapshot>,
    suppress_active: bool,
    accent: Color,
) {
    ui.row(|ui| {
        for tab in tabs.iter().filter(|tab| is_folder_uilib_tab(tab)) {
            render_quick_native_tab(ui, state, actions, tab, suppress_active, accent);
        }
        for etab in ext_tabs
            .iter()
            .filter(|tab| is_lumenic_extensions_tab(tab))
        {
            render_quick_folder_ext_tab(ui, state, actions, etab, active_ext_page, accent);
        }
    })
    .align_center()
    .w_frac(1.0)
    .px(12.0)
    .pb(0.0)
    .gap(4.0);
}

fn render_quick_addon_tabs(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    tabs: &[crate::state::UiLibTab],
    ext_tabs: &[crate::ext::ExtTabSnapshot],
    active_ext_page: Option<&crate::ext::ExtPageSnapshot>,
    accent: Color,
) {
    let has_mod_tabs = tabs.iter().any(|tab| !is_folder_uilib_tab(tab));
    let has_ext_tabs = ext_tabs
        .iter()
        .any(|tab| !is_lumenic_extensions_tab(tab));
    if !has_ext_tabs && !has_mod_tabs {
        return;
    }

    ui.row(|ui| {
        let tab_scroll_x = ui.scroll_offset_x("qm_uilib_tabs_hscroll");
        let tabs_scrolled = tab_scroll_x > 4.0;
        let hscroll_resp = ui
            .hscroll("qm_uilib_tabs_hscroll", |ui| {
                for etab in ext_tabs {
                    if is_lumenic_extensions_tab(etab) {
                        continue;
                    }
                    let tab_btn_id = format!("qm_ext_tab_{}_{}", etab.ext_id, etab.id);
                    let is_active = active_ext_page
                        .is_some_and(|page| page.ext_id == etab.ext_id && page.tab_id == etab.id);
                    let (bg, hover_bg, bd) = if is_active {
                        (
                            tint_alpha(accent, 52),
                            tint_alpha(accent, 75),
                            tint_alpha(accent, 210),
                        )
                    } else {
                        (tile_idle_bg(), tile_idle_hover(), border_subtle())
                    };

                    let icon_only = state.host.qm_mod_tabs_icon_only;
                    let mut ext_btn = ui.btn_with(&tab_btn_id, |ui| {
                        let row = ui.row(|ui| {
                            if !etab.icon_key.is_empty() {
                                if let Some(tex) = state.quick_textures.get(&etab.icon_key) {
                                    ui.img(tex)
                                        .w(18.0)
                                        .h(18.0)
                                        .fit(ImageFit::Contain)
                                        .bevel_rounded(3.5, 1.2);
                                } else {
                                    let icon = if etab.icon.is_empty() {
                                        icons::PUZZLE
                                    } else {
                                        &etab.icon
                                    };
                                    icons::icon(ui, icon, 16.0).fg(if is_active {
                                        accent
                                    } else {
                                        TEXT_MUTED
                                    });
                                }
                            } else {
                                let icon = if etab.icon.is_empty() {
                                    icons::PUZZLE
                                } else {
                                    &etab.icon
                                };
                                icons::icon(ui, icon, 16.0).fg(if is_active {
                                    accent
                                } else {
                                    TEXT_MUTED
                                });
                            }
                            if !icon_only {
                                ui.txt(&etab.label)
                                    .sz(crate::theme::fs(11.5))
                                    .semibold()
                                    .fg(if is_active {
                                        TEXT_PRIMARY
                                    } else {
                                        TEXT_MUTED
                                    })
                                    .ellipsis()
                                    .grow(1.0);
                            }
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
                        });
                        if icon_only && etab.badge.is_empty() {
                            let _ = row.center().grow(1.0);
                        } else {
                            let _ = row.align_center().gap(6.0).grow(1.0);
                        }
                    });
                    if icon_only && etab.badge.is_empty() {
                        ext_btn = ext_btn
                            .w(crate::theme::text_box(36.0))
                            .h(crate::theme::text_box(36.0))
                            .p(5.0);
                    } else if icon_only {
                        ext_btn = ext_btn
                            .min_w(crate::theme::text_box(50.0))
                            .h(crate::theme::text_box(36.0))
                            .px(7.0)
                            .py(5.0);
                    } else {
                        ext_btn = ext_btn
                            .min_w(crate::theme::text_box(82.0))
                            .max_w(crate::theme::text_box(142.0))
                            .h(crate::theme::text_box(36.0))
                            .px(9.0)
                            .py(5.0);
                    }
                    let ext_resp = ext_btn
                        .bg(bg)
                        .hover_bg(hover_bg)
                        .bd(if is_active { 1.5 } else { 1.0 }, bd)
                        .bevel_rounded(7.0, 1.3);
                    if icon_only && ext_resp.hovered() && !etab.label.is_empty() {
                        state.quick.hovered_tooltip = etab.label.clone();
                    }
                    if ext_resp.clicked() {
                        state.quick.go_home_confirm = false;
                        push_click(actions);
                        actions.push(UiAction::ExtSelectTab {
                            surface: String::from("quick"),
                            tab_id: format!("{}:{}", etab.ext_id, etab.id),
                        });
                    }
                }

                for tab in tabs.iter().filter(|tab| !is_folder_uilib_tab(tab)) {
                    let tab_btn_id = format!("qm_mod_tab_{}", tab.id);
                    let is_active = tab.active && active_ext_page.is_none();
                    let (bg, hover_bg, bd) = if is_active {
                        (
                            tint_alpha(accent, 52),
                            tint_alpha(accent, 75),
                            tint_alpha(accent, 210),
                        )
                    } else {
                        (tile_idle_bg(), tile_idle_hover(), border_subtle())
                    };
                    let icon_only = state.host.qm_mod_tabs_icon_only;
                    let mut tab_btn = ui.btn_with(&tab_btn_id, |ui| {
                        let row = ui.row(|ui| {
                            if tab.kind == "toolbox" {
                                icons::icon(ui, icons::TOOLBOX, 16.0).fg(if is_active {
                                    accent
                                } else {
                                    TEXT_MUTED
                                });
                            } else if !tab.icon_key.is_empty() {
                                if let Some(tex) = state.quick_textures.get(&tab.icon_key) {
                                    ui.img(tex)
                                        .w(20.0)
                                        .h(20.0)
                                        .fit(ImageFit::Contain)
                                        .bevel_rounded(3.5, 1.2);
                                } else {
                                    icons::icon(ui, icons::PUZZLE, 16.0).fg(if is_active {
                                        accent
                                    } else {
                                        TEXT_MUTED
                                    });
                                }
                            } else {
                                icons::icon(ui, icons::PUZZLE, 16.0).fg(if is_active {
                                    accent
                                } else {
                                    TEXT_MUTED
                                });
                            }
                            if !icon_only {
                                ui.txt(&tab.label)
                                    .sz(crate::theme::fs(11.5))
                                    .semibold()
                                    .fg(if is_active {
                                        TEXT_PRIMARY
                                    } else {
                                        TEXT_MUTED
                                    })
                                    .ellipsis()
                                    .grow(1.0);
                            }
                            if !tab.status_dots.is_empty() {
                                ui.row(|ui| {
                                    for hex in tab.status_dots.iter().take(4) {
                                        let dot_col =
                                            crate::uilib_view::parse_hex_rgb(hex).unwrap_or(accent);
                                        ui.col(|_| {})
                                            .w(5.0)
                                            .h(5.0)
                                            .r(2.5)
                                            .bg(dot_col);
                                    }
                                })
                                .align_center()
                                .gap(2.5);
                            }
                        });
                        if icon_only && tab.status_dots.is_empty() {
                            let _ = row.center().grow(1.0);
                        } else {
                            let _ = row.align_center().gap(6.0).grow(1.0);
                        }
                    });
                    if icon_only && tab.status_dots.is_empty() {
                        tab_btn = tab_btn
                            .w(crate::theme::text_box(36.0))
                            .h(crate::theme::text_box(36.0))
                            .p(5.0);
                    } else if icon_only {
                        tab_btn = tab_btn
                            .min_w(crate::theme::text_box(50.0))
                            .h(crate::theme::text_box(36.0))
                            .px(7.0)
                            .py(5.0);
                    } else {
                        tab_btn = tab_btn
                            .min_w(crate::theme::text_box(82.0))
                            .max_w(crate::theme::text_box(142.0))
                            .h(crate::theme::text_box(36.0))
                            .px(9.0)
                            .py(5.0);
                    }
                    let tab_resp = tab_btn
                        .bg(bg)
                        .hover_bg(hover_bg)
                        .bd(if is_active { 1.5 } else { 1.0 }, bd)
                        .bevel_rounded(7.0, 1.3);
                    if icon_only && tab_resp.hovered() {
                        let tip = if !tab.mod_name.is_empty() {
                            &tab.mod_name
                        } else {
                            &tab.label
                        };
                        if !tip.is_empty() {
                            state.quick.hovered_tooltip = tip.clone();
                        }
                    }
                    if tab_resp.clicked() {
                        state.quick.go_home_confirm = false;
                        push_click(actions);
                        actions.push(UiAction::UiLibSelectTab {
                            tab_id: tab.id.clone(),
                        });
                    }
                }
            })
            .min_w(0.0)
            .grow(1.0)
            .gap(6.0)
            .scrollbar_w(0.0)
            .no_scrollbar();

        if let Some(tr) = hscroll_resp.prev_rect() {
            state.quick.tab_strip_rect = Some([tr.x, tr.y, tr.w, tr.h]);
            if tabs_scrolled {
                ui.overlay(|ui| {
                    if ui
                        .btn_with("qm_uilib_tabs_scroll_home", |ui| {
                            icons::icon(ui, icons::BACK, 16.0).fg(accent);
                        })
                        .pos(tr.x, tr.y)
                        .w(crate::theme::text_box(28.0))
                        .h(tr.h)
                        .center()
                        .bg(tint_alpha(accent, 68))
                        .hover_bg(tint_alpha(accent, 105))
                        .bd(1.0, border_subtle())
                        .bevel_rounded(7.0, 1.3)
                        .shadow(8.0, Color::rgba(0, 0, 0, 140))
                        .clicked()
                    {
                        push_click(actions);
                        ui.scroll_to_x_smooth("qm_uilib_tabs_hscroll", 0.0);
                    }
                });
            }
        }
    })
    .align_center()
    .w_frac(1.0)
    .px(8.0)
    .py(5.0)
    .gap(6.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.1, 2.0)
    .shadow(12.0, SHADOW_CARD);
}

fn render_home_center(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    ui.row(|ui| {
        // =====================================================================
        // LEFT COLUMN: COMPACT NOTIFICATIONS (TOP) + COMPACT QUICK ACTIONS (BOTTOM)
        // =====================================================================
        ui.col(|ui| {
            // --- TOP LEFT: NOTIFICATIONS CARD (section: qm.home.notifications) ---
            crate::ext_view::render_section(ui, state, "quick", "qm.home.notifications", accent, actions, |ui, state, actions| {
            ui.col(|ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::BELL, 14.0).fg(accent);
                    let notif_lbl = crate::i18n::t("qm.notifications");
                    ui.txt(notif_lbl.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);

                    let count = state.host.notifications.len();
                    if count > 0 {
                        let badge = format!("{count}");
                        ui.txt(&badge)
                            .sz(crate::theme::fs(10.0))
                            .bold()
                            .fg(Color::rgb(12, 18, 28))
                            .bg(accent)
                            .px(5.5)
                            .py(1.5)
                            .bevel_rounded(3.9, 1.3);
                    } else {
                        let caught = crate::i18n::t("qm.all_caught_up");
                        ui.txt(caught.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_DIM)
                            .grow(1.0);
                    }
                })
                .align_center()
                .gap(6.0);

                if !state.host.notifications.is_empty() {
                    ui.scroll("qm_notifications_scroll", |ui| {
                        for notif in &state.host.notifications {
                            ui.row(|ui| {
                                ui.col(|ui| {
                                    ui.txt(&notif.title)
                                        .sz(crate::theme::fs(11.5))
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                    if !notif.body.is_empty() {
                                        ui.txt(&notif.body)
                                            .sz(crate::theme::fs(10.0))
                                            .fg(TEXT_MUTED)
                                            .ellipsis();
                                    }
                                })
                                .gap(1.5)
                                .grow(1.0);

                                if !notif.buttons.is_empty() {
                                    ui.row(|ui| {
                                        for btn in &notif.buttons {
                                            let btn_bg = if btn.is_accept {
                                                tint_alpha(EMERALD, 55)
                                            } else if btn.is_decline {
                                                tint_alpha(RED, 55)
                                            } else {
                                                tile_idle_bg()
                                            };
                                            let btn_bd = if btn.is_accept {
                                                EMERALD
                                            } else if btn.is_decline {
                                                RED
                                            } else {
                                                border_subtle()
                                            };
                                            let btn_id = format!("nbtn_{}", btn.id);
                                            if ui
                                                .btn_with(&btn_id, |ui| {
                                                    ui.txt(&btn.text)
                                                        .sz(crate::theme::fs(10.0))
                                                        .semibold()
                                                        .fg(TEXT_PRIMARY);
                                                })
                                                .px(7.0)
                                                .py(3.5)
                                                .bg(btn_bg)
                                                .hover_bg(tint_alpha(accent, 80))
                                                .bd(1.0, btn_bd)
                                                .bevel_rounded(3.9, 1.3)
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
                                    .gap(4.0);
                                }

                                let dismiss_id = format!("dismiss_{}", notif.id);
                                if ui
                                    .btn_with(&dismiss_id, |ui| {
                                        icons::icon(ui, icons::CLOSE, 11.0).fg(TEXT_MUTED);
                                    })
                                    .p(3.5)
                                    .bg(Color::TRANSPARENT)
                                    .hover_bg(Color::rgba(239, 68, 68, 70))
                                    .bevel_rounded(3.9, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    actions.push(UiAction::NotificationDismiss {
                                        message_id: notif.id.clone(),
                                    });
                                }
                            })
                            .align_center()
                            .px(8.0)
                            .py(5.5)
                            .gap(6.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.2, 1.3);
                        }
                    })
                    .h(crate::theme::text_box(88.0).min(100.0))
                    .gap(5.0)
                    .p(3.0)
                    .bg(Color::rgba(10, 14, 22, 115))
                    .bevel_rounded(7.0, 1.3)
                    .no_scrollbar();
                } else {
                    ui.col(|ui| {
                        let no_notifs = crate::i18n::t("qm.no_notifications");
                        ui.txt(no_notifs.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_DIM);
                    })
                    .center()
                    .h(crate::theme::text_box(88.0).min(100.0))
                    .w_frac(1.0)
                    .bg(Color::rgba(10, 14, 22, 90))
                    .bevel_rounded(7.0, 1.3);
                }
            })
            .px(10.0)
            .py(8.0)
            .gap(6.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.1, 2.0)
            .shadow(12.0, SHADOW_CARD);
            });

            // --- BOTTOM LEFT: COMPACT QUICK ACTIONS (section: qm.home.actions) ---
            crate::ext_view::render_section(ui, state, "quick", "qm.home.actions", accent, actions, |ui, state, actions| {
            ui.col(|ui| {
                const QM_DEFAULT_TILES: [&str; 9] = [
                    "mute", "flight", "seated", "camera", "mirror", "respawn", "home", "chat",
                    "fbt",
                ];
                let mut tile_order = crate::state::resolve_tile_order(
                    &state.host.qm_quick_actions_order,
                    &QM_DEFAULT_TILES,
                );
                let reorder_mode = state.quick.qm_reorder_mode;

                ui.row(|ui| {
                    icons::icon(ui, icons::BOLT, 14.0).fg(accent);
                    let qa_lbl = crate::i18n::t("qm.quick_actions");
                    ui.txt(qa_lbl.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);

                    if reorder_mode {
                        let hint = if state.quick.qm_reorder_selected.is_some() {
                            crate::i18n::t("common.tap_target")
                        } else {
                            crate::i18n::t("common.tap_to_swap")
                        };
                        ui.txt(hint.as_ref()).sz(crate::theme::fs(9.5)).fg(accent);

                        if ui
                            .btn_with("qm_act_reset_order", |ui| {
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
                            state.quick.qm_reorder_selected = None;
                            state.host.qm_quick_actions_order.clear();
                            actions.push(UiAction::SetTileOrder {
                                target: String::from("qm_quick_actions"),
                                order: Vec::new(),
                            });
                        }
                    }

                    if ui
                        .btn_with("qm_act_reorder_toggle", |ui| {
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
                        .bd(1.0, if reorder_mode { tint_alpha(accent, 175) } else { border_subtle() })
                        .bevel_rounded(4.5, 1.0)
                        .clicked()
                    {
                        push_click(actions);
                        state.quick.qm_reorder_mode = !reorder_mode;
                        state.quick.qm_reorder_selected = None;
                    }
                })
                .align_center()
                .gap(6.0);

                let mut swapped_pair: Option<(usize, usize)> = None;
                let cols = crate::theme::qm_action_cols();
                let visible_indices: Vec<usize> = (0..tile_order.len())
                    .filter(|&i| {
                        reorder_mode
                            || !state
                                .extensions
                                .hidden_tiles
                                .iter()
                                .any(|h| h == &tile_order[i])
                    })
                    .collect();
                for chunk in visible_indices.chunks(cols) {
                    ui.row(|ui| {
                        for &slot_idx in chunk {
                            let tile_key = tile_order[slot_idx].as_str();
                            let is_selected =
                                reorder_mode && state.quick.qm_reorder_selected == Some(slot_idx);

                            let (btn_id, icon, label_key, status_key, active, enabled, tile_accent) =
                                match tile_key {
                                    "mute" => {
                                        let (ic, st, col) = if state.host.is_muted {
                                            (icons::MIC_OFF, "qm.tile.mic_muted", RED)
                                        } else {
                                            (icons::MIC, "qm.tile.mic_live", EMERALD)
                                        };
                                        ("qm_tile_mute", ic, "qm.tile.mic", st, true, true, col)
                                    }
                                    "flight" => {
                                        let st = if !state.host.flight_allowed {
                                            "qm.tile.flight_locked"
                                        } else if state.host.is_flying {
                                            "qm.tile.active"
                                        } else {
                                            "qm.tile.off"
                                        };
                                        (
                                            "qm_tile_flight",
                                            icons::FLIGHT,
                                            "mm.tool.flight",
                                            st,
                                            state.host.is_flying,
                                            state.host.flight_allowed,
                                            accent,
                                        )
                                    }
                                    "seated" => {
                                        let use_recal =
                                            state.host.fbt_enabled && state.host.fbt_available;
                                        let (lbl, st, act) = if use_recal {
                                            ("qm.tile.calibrate", "qm.tile.fbt", false)
                                        } else if state.host.is_seated {
                                            ("mm.tool.seated", "qm.tile.active", true)
                                        } else {
                                            ("mm.tool.seated", "qm.tile.standing", false)
                                        };
                                        ("qm_tile_seated", icons::SEATED, lbl, st, act, true, accent)
                                    }
                                    "camera" => (
                                        "qm_tile_camera",
                                        icons::CAMERA,
                                        "mm.tool.camera",
                                        if state.host.camera_open {
                                            "qm.tile.open"
                                        } else {
                                            "qm.tile.off"
                                        },
                                        state.host.camera_open,
                                        true,
                                        accent,
                                    ),
                                    "mirror" => (
                                        "qm_tile_mirror",
                                        icons::MIRROR,
                                        "mm.tool.mirror",
                                        if state.host.quick_mirror_open {
                                            "qm.tile.active"
                                        } else {
                                            "qm.tile.off"
                                        },
                                        state.host.quick_mirror_open,
                                        true,
                                        accent,
                                    ),
                                    "respawn" => (
                                        "qm_tile_respawn",
                                        icons::RESPAWN,
                                        "mm.tool.respawn",
                                        "qm.tile.reset_pos",
                                        false,
                                        true,
                                        accent,
                                    ),
                                    "home" => {
                                        let holding = !reorder_mode
                                            && state.quick_gestures.is_charging("qm_tile_home");
                                        if holding {
                                            (
                                                "qm_tile_home",
                                                icons::HOME,
                                                "mm.tool.going_home",
                                                "qm.tile.keep_holding",
                                                true,
                                                true,
                                                AMBER,
                                            )
                                        } else {
                                            (
                                                "qm_tile_home",
                                                icons::HOME,
                                                "mm.tool.go_home",
                                                "qm.tile.hold_to_leave",
                                                false,
                                                true,
                                                accent,
                                            )
                                        }
                                    }
                                    "chat" => (
                                        "qm_tile_chat",
                                        icons::CHAT,
                                        "mm.tool.text_chat",
                                        "qm.tile.keyboard",
                                        false,
                                        true,
                                        accent,
                                    ),
                                    _ => {
                                        let st = if !state.host.fbt_available {
                                            "qm.tile.no_trackers"
                                        } else if state.host.fbt_enabled {
                                            "qm.tile.enabled"
                                        } else {
                                            "qm.tile.disabled"
                                        };
                                        (
                                            "qm_tile_fbt",
                                            icons::FBT,
                                            "mm.tool.full_body",
                                            st,
                                            state.host.fbt_enabled && state.host.fbt_available,
                                            state.host.fbt_available,
                                            accent,
                                        )
                                    }
                                };

                            let label_cow = crate::i18n::t(label_key);
                            let eff_status_cow = if is_selected {
                                crate::i18n::t("common.selected")
                            } else if reorder_mode {
                                crate::i18n::t("common.swap")
                            } else {
                                crate::i18n::t(status_key)
                            };
                            let label = label_cow.as_ref();
                            let eff_status = eff_status_cow.as_ref();
                            let eff_active = if reorder_mode { is_selected } else { active };
                            let eff_enabled = if reorder_mode { true } else { enabled };
                            let eff_accent = if is_selected { AMBER } else { tile_accent };
                            let hold_secs = if !reorder_mode && tile_key == "home" {
                                Some(crate::widgets::DEFAULT_LONG_PRESS_SECS)
                            } else {
                                None
                            };

                            let (tile_clicked, tile_held, tile_rect) = action_tile(
                                ui,
                                &mut state.quick_gestures,
                                btn_id,
                                icon,
                                label,
                                eff_status,
                                eff_active,
                                eff_enabled,
                                eff_accent,
                                hold_secs,
                                AMBER,
                            );
                            if let Some(r) = tile_rect {
                                if btn_id == "qm_tile_camera" {
                                    state.quick.spotlight_rects.insert("qm_tile_camera", r);
                                } else if btn_id == "qm_tile_mirror" {
                                    state.quick.spotlight_rects.insert("qm_tile_mirror", r);
                                }
                            }
                            if tile_held && tile_key == "home" && !reorder_mode {
                                push_click(actions);
                                actions.push(UiAction::GoHome);
                            } else if tile_clicked {
                                if reorder_mode {
                                    push_click(actions);
                                    if let Some(prev) = state.quick.qm_reorder_selected {
                                        if prev == slot_idx {
                                            state.quick.qm_reorder_selected = None;
                                        } else {
                                            swapped_pair = Some((prev, slot_idx));
                                            state.quick.qm_reorder_selected = None;
                                        }
                                    } else {
                                        state.quick.qm_reorder_selected = Some(slot_idx);
                                    }
                                } else {
                                    match tile_key {
                                        "mute" => {
                                            state.quick.go_home_confirm = false;
                                            actions.push(UiAction::ToggleMute);
                                        }
                                        "flight" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::ToggleFlight);
                                        }
                                        "seated" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::ToggleSeatedOrRecalibrate);
                                        }
                                        "camera" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::ToggleCamera);
                                        }
                                        "mirror" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::ToggleMirror {
                                                surface: String::from("quick"),
                                            });
                                        }
                                        "respawn" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::Respawn);
                                        }
                                        "home" => {}
                                        "chat" => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::OpenTextChat);
                                        }
                                        _ => {
                                            state.quick.go_home_confirm = false;
                                            push_click(actions);
                                            actions.push(UiAction::ToggleFullBody);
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
                    tile_order.swap(a, b);
                    state.host.qm_quick_actions_order = tile_order.clone();
                    actions.push(UiAction::SetTileOrder {
                        target: String::from("qm_quick_actions"),
                        order: tile_order,
                    });
                }
            })
            .grow(1.0)
            .p(10.0)
            .gap(7.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.1, 2.0)
            .shadow(14.0, SHADOW_CARD);
            });

            // --- SEPARATE BOTTOM LEFT CARD: MAIN MENU SHORTCUTS ---
            ui.col(|ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::HOME, 14.0).fg(accent);
                    let mm_lbl = crate::i18n::t("qm.main_menu");
                    ui.txt(mm_lbl.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                })
                .align_center()
                .gap(6.0);

                ui.row(|ui| {
                    for (id, icon, label_key, page) in [
                        ("qm_nav_home", icons::HOME, "dock.home", "home"),
                        ("qm_nav_worlds", icons::WORLD, "dock.worlds", "worlds"),
                        ("qm_nav_avatars", icons::AVATAR, "dock.avatars", "avatars"),
                    ] {
                        let label = crate::i18n::t(label_key);
                        if ui
                            .btn_with(id, |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icon, 15.0).fg(accent);
                                    ui.txt(label.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                })
                                .center()
                                .gap(5.0)
                                .grow(1.0);
                            })
                            .bg(tile_idle_bg())
                            .hover_bg(tint_alpha(accent, 64))
                            .bd(1.0, border_subtle())
                            .min_h(crate::theme::text_box(34.0))
                            .px(8.0)
                            .py(4.0)
                            .bevel_rounded(6.5, 1.3)
                            .grow(1.0)
                            .clicked()
                        {
                            state.quick.go_home_confirm = false;
                            push_click(actions);
                            crate::main_menu::nav_reset_to_tab(state, page, actions);
                            actions.push(UiAction::OpenMainMenuPage {
                                page: String::from(page),
                            });
                        }
                    }
                })
                .gap(6.0);

                ui.row(|ui| {
                    for (id, icon, label_key, page) in [
                        ("qm_nav_friends", icons::PLAYERS, "dock.friends", "friends"),
                        ("qm_nav_instance", icons::INSTANCE, "mm.instance", "currentInstance"),
                        ("qm_nav_settings", icons::SETTINGS, "dock.settings", "settings"),
                    ] {
                        let is_instance = page == "currentInstance";
                        let charging = is_instance && state.quick_gestures.is_charging(id);
                        let label = if charging {
                            crate::i18n::t("mm.reloading_instance")
                        } else {
                            crate::i18n::t(label_key)
                        };
                        let resp = ui
                            .btn_with(id, |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icon, 15.0)
                                        .fg(if charging { AMBER } else { accent });
                                    ui.txt(label.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                })
                                .center()
                                .gap(5.0)
                                .grow(1.0);
                            })
                            .bg(tile_idle_bg())
                            .hover_bg(tint_alpha(accent, 64))
                            .bd(1.0, border_subtle())
                            .min_h(crate::theme::text_box(34.0))
                            .px(8.0)
                            .py(4.0)
                            .bevel_rounded(6.5, 1.3)
                            .grow(1.0);

                        if is_instance {
                            let hovered = resp.hovered();
                            let clicked = resp.clicked();
                            let double_clicked = resp.double_clicked();
                            let rect = resp.prev_rect();
                            if hovered {
                                state.quick.hovered_tooltip =
                                    crate::i18n::t("mm.current_instance_tip").into_owned();
                            }
                            let g = crate::widgets::eval_button_gestures(
                                &mut state.quick_gestures,
                                id,
                                true,
                                hovered,
                                clicked,
                                double_clicked,
                                false,
                                Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                            );
                            if g.hold_progress > 0.0 {
                                crate::widgets::render_long_press_fill(
                                    ui,
                                    rect,
                                    g.hold_progress,
                                    AMBER,
                                );
                            }
                            if g.long_pressed {
                                state.quick.go_home_confirm = false;
                                push_click(actions);
                                actions.push(UiAction::ContentJoinInstance {
                                    instance_id: String::from("__current__"),
                                });
                            } else if g.clicked {
                                state.quick.go_home_confirm = false;
                                push_click(actions);
                                crate::main_menu::nav_reset_to_tab(state, page, actions);
                                actions.push(UiAction::OpenMainMenuPage {
                                    page: String::from(page),
                                });
                            }
                        } else if resp.clicked() {
                            state.quick.go_home_confirm = false;
                            push_click(actions);
                            crate::main_menu::nav_reset_to_tab(state, page, actions);
                            actions.push(UiAction::OpenMainMenuPage {
                                page: String::from(page),
                            });
                        }
                    }
                })
                .gap(6.0);
            })
            .p(10.0)
            .gap(6.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.1, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .grow(1.22)
        .gap(9.0);

        // =====================================================================
        // RIGHT COLUMN: GPU AVATAR TURNTABLE + AVATAR SETTINGS (TOP) + QUICK AUDIO (BOTTOM)
        // =====================================================================
        ui.col(|ui| {
            // Top Right Split: Thinner 3D Avatar Turntable (Left, ~55%) + Pinned Quick-Use List (Right, ~45%)
            ui.row(|ui| {
                // Top-Left of Right Column: GPU-composited AvatarSettingsPreview turntable + Avatar Settings shortcut
                ui.col(|ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::AVATAR, 14.0).fg(accent);
                        let av_lbl = crate::i18n::t("qm.avatar");
                        ui.txt(av_lbl.as_ref())
                            .sz(crate::theme::fs(12.0))
                            .semibold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                    })
                    .align_center()
                    .gap(6.0);

                    let qm_modal_open = state.quick.qm_world_modal.is_some()
                        || state.quick.qm_presets_open
                        || state.quick.show_info_modal
                        || state.host.content.group_mod_prompt.is_some()
                        || state.host.uilib.modal.is_some()
                        || state.host.show_whats_new
                        || state.host.update_status.show_modal
                        || state.host.system_alert.is_some();
                    crate::avatar_settings_view::render_avatar_turntable_stage(
                        ui,
                        state,
                        1,
                        "local",
                        "qm_avatar_turntable_drag",
                        if qm_modal_open { "Modal active" } else { "" },
                        accent,
                        actions,
                    );

                    let has_presets = !state.host.avatar_settings.profiles.is_empty();
                    let compact_btn = crate::theme::fs(10.0) > 12.0;
                    let btn_font = crate::theme::fs(10.5).min(12.0);
                    ui.row(|ui| {
                        let presets_resp = ui
                            .btn_with("qm_btn_outfit_presets", |ui| {
                                ui.row(|ui| {
                                    if !compact_btn {
                                        icons::icon(ui, icons::AVATAR, 12.5).fg(if has_presets {
                                            accent
                                        } else {
                                            TEXT_DIM
                                        });
                                    }
                                    let pr_lbl = crate::i18n::t("qm.presets");
                                    ui.txt(pr_lbl.as_ref())
                                        .sz(btn_font)
                                        .semibold()
                                        .fg(if has_presets { TEXT_PRIMARY } else { TEXT_DIM })
                                        .ellipsis();
                                })
                                .center()
                                .gap(4.0)
                                .grow(1.0);
                            })
                            .grow(1.0)
                            .py(6.5)
                            .bg(if has_presets {
                                tint_alpha(accent, 30)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(if has_presets {
                                tint_alpha(accent, 58)
                            } else {
                                tile_idle_bg()
                            })
                            .bd(1.0, if has_presets { tint_alpha(accent, 175) } else { border_subtle() })
                            .bevel_rounded(6.5, 1.3)
                            .opacity(if has_presets { 1.0 } else { 0.55 });
                        if has_presets && presets_resp.clicked() {
                            push_click(actions);
                            state.quick.qm_presets_open = true;
                        }

                        let av_set_resp = ui
                            .btn_with("qm_btn_avatar_settings", |ui| {
                                ui.row(|ui| {
                                    if !compact_btn {
                                        icons::icon(ui, icons::SLIDERS, 12.5).fg(accent);
                                    }
                                    let st_lbl = crate::i18n::t("dock.settings");
                                    ui.txt(st_lbl.as_ref())
                                        .sz(btn_font)
                                        .semibold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                })
                                .center()
                                .gap(4.0)
                                .grow(1.0);
                            })
                            .grow(1.0)
                            .py(6.5)
                            .bg(tint_alpha(accent, 38))
                            .hover_bg(tint_alpha(accent, 68))
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.5, 1.3);
                        if let Some(r) = av_set_resp.prev_rect() {
                            state.quick.spotlight_rects.insert("qm_avatar_settings", r);
                        }
                        if av_set_resp.clicked() {
                            state.quick.go_home_confirm = false;
                            state.main_menu.active_tab = String::from("avatarSettings");
                            push_click(actions);
                            actions.push(UiAction::OpenMainMenuPage {
                                page: String::from("avatarSettings"),
                            });
                        }
                    })
                    .w_frac(1.0)
                    .gap(5.0);
                })
                .grow(1.15)
                .h_frac(1.0)
                .p(9.0)
                .gap(6.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.9, 2.0)
                .shadow(14.0, SHADOW_CARD);

                // Top-Right: Pinned Avatars / Worlds / Props compact quick-use card
                ui.col(|ui| {
                    let edit_mode = state.quick.qm_pinned_edit;
                    ui.row(|ui| {
                        icons::icon(ui, icons::PIN, 13.5).fg(accent);
                        let pin_lbl = crate::i18n::t("qm.pinned");
                        ui.txt(pin_lbl.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .semibold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);

                        if ui
                            .btn_with("qm_pin_edit_toggle", |ui| {
                                let ed_lbl = if edit_mode {
                                    crate::i18n::t("common.done")
                                } else {
                                    crate::i18n::t("common.edit")
                                };
                                ui.txt(ed_lbl.as_ref())
                                    .sz(crate::theme::fs(9.5))
                                    .semibold()
                                    .fg(if edit_mode { TEXT_PRIMARY } else { TEXT_MUTED });
                            })
                            .px(7.0)
                            .py(3.0)
                            .bg(if edit_mode {
                                tint_alpha(accent, 50)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, if edit_mode { tint_alpha(accent, 175) } else { border_subtle() })
                            .bevel_rounded(4.5, 1.0)
                            .clicked()
                        {
                            push_click(actions);
                            state.quick.qm_pinned_edit = !edit_mode;
                        }
                    })
                    .align_center()
                    .gap(5.0);

                    // Compact icon-only filter tabs: All | Avatars | Worlds | Props
                    ui.row(|ui| {
                        for (idx, ic) in [
                            (0usize, icons::APPS),
                            (1usize, icons::AVATAR),
                            (2usize, icons::WORLD),
                            (3usize, icons::CUBE),
                        ] {
                            let active = state.quick.qm_pinned_filter == idx;
                            if ui
                                .btn_with(&format!("qm_pin_tab_{idx}"), |ui| {
                                    icons::icon(ui, ic, 13.0)
                                        .fg(if active { accent } else { TEXT_MUTED });
                                })
                                .grow(1.0)
                                .py(4.0)
                                .bg(if active {
                                    tint_alpha(accent, 44)
                                } else {
                                    card_inner_bg()
                                })
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                                .bevel_rounded(5.0, 1.2)
                                .clicked()
                            {
                                push_click(actions);
                                state.quick.qm_pinned_filter = idx;
                            }
                        }
                    })
                    .gap(4.0);

                    let filter_idx = state.quick.qm_pinned_filter;
                    let pinned: Vec<crate::state::PinnedContentItem> = state
                        .host
                        .content
                        .pinned_items
                        .iter()
                        .filter(|p| match filter_idx {
                            1 => p.kind == "avatar",
                            2 => p.kind == "world",
                            3 => p.kind == "prop",
                            _ => true,
                        })
                        .cloned()
                        .collect();

                    if pinned.is_empty() {
                        ui.col(|ui| {
                            icons::icon(ui, icons::PIN, 20.0).fg(TEXT_DIM);
                            let empty_pin = if state.host.content.pinned_items.is_empty() {
                                crate::i18n::t("qm.pinned_empty")
                            } else {
                                crate::i18n::t("qm.pinned_empty_filter")
                            };
                            ui.txt(empty_pin.as_ref())
                            .sz(crate::theme::fs(10.0))
                            .align(TextAlign::Center)
                            .fg(TEXT_DIM)
                            .wrap();
                        })
                        .center()
                        .grow(1.0)
                        .gap(4.0);
                    } else {
                        ui.scroll("qm_pinned_list", |ui| {
                            for p in &pinned {
                                let kind_ic = match p.kind.as_str() {
                                    "avatar" => icons::AVATAR,
                                    "world" => icons::WORLD,
                                    _ => icons::CUBE,
                                };
                                ui.row(|ui| {
                                    if ui
                                        .btn_with(&format!("qm_pin_item_{}_{}", p.kind, p.id), |ui| {
                                            ui.row(|ui| {
                                                let has_tex = if let Some(tex) =
                                                    state.quick_textures.get(&p.image_key)
                                                {
                                                    ui.img(tex)
                                                        .w(34.0)
                                                        .h(34.0)
                                                        .fit(ImageFit::Cover)
                                                        .bevel_rounded(5.0, 1.1);
                                                    true
                                                } else {
                                                    ui.col(|ui| {
                                                        icons::icon(ui, kind_ic, 16.0).fg(accent);
                                                    })
                                                    .center()
                                                    .w(34.0)
                                                    .h(34.0)
                                                    .bg(card_bg())
                                                    .bevel_rounded(5.0, 1.1);
                                                    false
                                                };

                                                if has_tex {
                                                    icons::icon(ui, kind_ic, 11.0).fg(TEXT_DIM);
                                                }
                                                ui.txt(&p.name)
                                                    .sz(crate::theme::fs(11.0))
                                                    .semibold()
                                                    .fg(TEXT_PRIMARY)
                                                    .ellipsis()
                                                    .grow(1.0);
                                            })
                                            .align_center()
                                            .gap(6.0)
                                            .grow(1.0);
                                        })
                                        .grow(1.0)
                                        .px(7.0)
                                        .py(5.5)
                                        .bg(card_inner_bg())
                                        .hover_bg(tile_idle_hover())
                                        .bd(1.0, border_subtle())
                                        .bevel_rounded(5.5, 1.2)
                                        .clicked()
                                        && !edit_mode
                                    {
                                        state.quick.go_home_confirm = false;
                                        push_click(actions);
                                        match p.kind.as_str() {
                                            "prop" => {
                                                actions.push(UiAction::ContentSpawnProp {
                                                    prop_id: p.id.clone(),
                                                });
                                            }
                                            "avatar" => {
                                                actions.push(UiAction::ContentWearAvatar {
                                                    avatar_id: p.id.clone(),
                                                });
                                            }
                                            _ => {
                                                state.quick.qm_world_modal =
                                                    Some((p.id.clone(), p.name.clone()));
                                            }
                                        }
                                    }

                                    if edit_mode
                                        && ui
                                            .btn_with(
                                                &format!("qm_unpin_{}_{}", p.kind, p.id),
                                                |ui| {
                                                    icons::icon(ui, icons::CLOSE, 12.0).fg(RED);
                                                },
                                            )
                                            .p(5.0)
                                            .bg(tint_alpha(RED, 28))
                                            .hover_bg(tint_alpha(RED, 60))
                                            .bd(1.0, tint_alpha(RED, 140))
                                            .bevel_rounded(5.0, 1.2)
                                            .clicked()
                                    {
                                        push_click(actions);
                                        actions.push(UiAction::ContentUnpin {
                                            kind: p.kind.clone(),
                                            id: p.id.clone(),
                                        });
                                    }
                                })
                                .align_center()
                                .gap(4.0);
                            }
                        })
                        .grow(1.0)
                        .gap(4.5)
                        .no_scrollbar();
                    }
                })
                .grow(0.95)
                .h_frac(1.0)
                .p(9.0)
                .gap(6.0)
                .bg(card_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(10.9, 2.0)
                .shadow(14.0, SHADOW_CARD);
            })
            .grow(1.0)
            .w_frac(1.0)
            .gap(8.0);

            // Bottom Right Card: Quick Audio Sliders (Master + Voice + Video Player)
            ui.col(|ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::VOLUME, 15.0).fg(accent);
                    let qa_lbl = crate::i18n::t("qm.quick_audio");
                    ui.txt(qa_lbl.as_ref())
                        .sz(crate::theme::fs(12.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);

                    if ui
                        .btn_with("qm_btn_audio_settings", |ui| {
                            ui.row(|ui| {
                                icons::icon(ui, icons::SETTINGS, 12.0).fg(accent);
                                let oim_lbl = crate::i18n::t("common.open_in_menu");
                                ui.txt(oim_lbl.as_ref())
                                    .sz(crate::theme::fs(10.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY);
                            })
                            .center()
                            .gap(4.0);
                        })
                        .px(7.5)
                        .py(3.5)
                        .bg(tile_idle_bg())
                        .hover_bg(tint_alpha(accent, 64))
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.0, 1.2)
                        .clicked()
                    {
                        state.quick.go_home_confirm = false;
                        state.main_menu.active_tab = String::from("settings");
                        state.main_menu.settings_tab = crate::settings_view::tab_index("audio");
                        push_click(actions);
                        actions.push(UiAction::OpenMainMenuPage {
                            page: String::from("settings"),
                        });
                    }
                })
                .align_center()
                .gap(6.0);

                let vol_max = state.host.audio_volume_max.max(100);
                let vols: [(&str, &str, &str, &mut f32, &mut i32, &mut i32, &mut i32); 3] = [
                    (
                        "qm_vol_master",
                        "qm.vol_master",
                        "AudioMaster",
                        &mut state.quick.master_slider,
                        &mut state.quick.last_host_master,
                        &mut state.host.audio_master,
                        &mut state.quick.saved_master_vol,
                    ),
                    (
                        "qm_vol_voice",
                        "qm.vol_voice",
                        "AudioPlayerVoice",
                        &mut state.quick.voice_slider,
                        &mut state.quick.last_host_voice,
                        &mut state.host.audio_voice,
                        &mut state.quick.saved_voice_vol,
                    ),
                    (
                        "qm_vol_video",
                        "qm.vol_video",
                        "AudioVideoPlayer",
                        &mut state.quick.video_slider,
                        &mut state.quick.last_host_video,
                        &mut state.host.audio_video_player,
                        &mut state.quick.saved_video_vol,
                    ),
                ];
                for (id, label_key, key, slider_val, last_host, host_val, saved_vol) in vols {
                    let label_cow = crate::i18n::t(label_key);
                    let label = label_cow.as_ref();
                    let before = (slider_val.round() as i32).clamp(0, vol_max);
                    let muted = before == 0;
                    let txt = if muted {
                        crate::i18n::t("qm.vol_muted").into_owned()
                    } else {
                        format!("{before}%")
                    };
                    ui.row(|ui| {
                        let mute_btn_id = format!("{id}_mute");
                        if ui
                            .btn_with(&mute_btn_id, |ui| {
                                icons::icon(
                                    ui,
                                    if muted {
                                        icons::VOLUME_OFF
                                    } else {
                                        icons::VOLUME
                                    },
                                    14.0,
                                )
                                .fg(if muted { RED } else { accent });
                            })
                            .w(24.0)
                            .h(24.0)
                            .p(0.0)
                            .center()
                            .bg(if muted {
                                tint_alpha(RED, 34)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(if muted {
                                tint_alpha(RED, 58)
                            } else {
                                tile_idle_hover()
                            })
                            .bd(
                                1.0,
                                if muted {
                                    tint_alpha(RED, 165)
                                } else {
                                    border_subtle()
                                },
                            )
                            .bevel_rounded(6.0, 1.2)
                            .clicked()
                        {
                            push_click(actions);
                            let next = if muted {
                                (*saved_vol).clamp(1, vol_max)
                            } else {
                                *saved_vol = before.clamp(1, vol_max);
                                0
                            };
                            *slider_val = next as f32;
                            *last_host = next;
                            *host_val = next;
                            actions.push(UiAction::SetAudioVolume {
                                key: String::from(key),
                                value: next,
                            });
                        }

                        ui.col(|ui| {
                            if crate::widgets::styled_slider(
                                ui,
                                id,
                                label,
                                &txt,
                                slider_val,
                                0.0..=(vol_max as f32),
                                if muted { RED } else { accent },
                                true,
                                true,
                            )
                            .changed
                            {
                                let next = (slider_val.round() as i32).clamp(0, vol_max);
                                if next > 0 {
                                    *saved_vol = next;
                                }
                                if next != before {
                                    *last_host = next;
                                    *host_val = next;
                                    actions.push(UiAction::SetAudioVolume {
                                        key: String::from(key),
                                        value: next,
                                    });
                                }
                            }
                        })
                        .grow(1.0);
                    })
                    .align_center()
                    .gap(7.0);
                }
            })
            .p(11.0)
            .gap(5.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.9, 2.0)
            .shadow(14.0, SHADOW_CARD);
        })
        .grow(1.0)
        .gap(9.0);
    })
    .grow(1.0)
    .gap(9.0);
}

fn render_qm_world_instance_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    world_id: &str,
    world_name: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> bool {
    let mut keep_open = true;
    ui.zstack(|ui| {
        if crate::theme::modal_scrim(ui, "qm_world_modal_scrim_fx", "qm_world_modal_scrim") {
            push_click(actions);
            keep_open = false;
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::WORLD, 16.0).fg(accent);
                            ui.txt(world_name)
                                .sz(crate::theme::fs(14.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .ellipsis()
                                .grow(1.0);
                            if ui
                                .btn_with("qm_world_modal_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .p(5.0)
                                .bg(Color::TRANSPARENT)
                                .hover_bg(Color::rgba(239, 68, 68, 80))
                                .bevel_rounded(4.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                keep_open = false;
                            }
                        })
                        .align_center()
                        .gap(8.0);

                        ui.txt("Privacy").sz(crate::theme::fs(10.5)).semibold().fg(TEXT_MUTED);
                        let my_groups = state.host.social.my_groups.clone();
                        let creating_inst = state.host.content.creating_instance;
                        let create_err = state.host.content.create_instance_error.clone();
                        crate::widgets::render_create_instance_form(
                            ui,
                            "qm_wm",
                            world_id,
                            &mut state.host.default_instance_privacy,
                            &mut state.host.default_instance_region,
                            &mut state.host.default_instance_group_id,
                            &my_groups,
                            creating_inst,
                            &create_err,
                            false,
                            accent,
                            actions,
                        );

                        ui.row(|ui| {
                            if ui
                                .btn_with("qm_wm_details", |ui| {
                                    ui.txt("World Details")
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .px(12.0)
                                .py(9.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                keep_open = false;
                                state.main_menu.nav_history.clear();
                                state.main_menu.active_tab = String::from("worlds");
                                actions.push(UiAction::QmOpenWorldDetails {
                                    world_id: String::from(world_id),
                                });
                            }
                        })
                        .gap(8.0);
                    })
                    .w(440.0)
                    .p(16.0)
                    .gap(8.0)
                    .bg(Color::rgba(15, 19, 28, 248))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 190));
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
    keep_open
}

pub fn render_qm_presets_drawer(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let confirm_mode = match state.host.qm_preset_confirm_mode.as_str() {
        "on" => true,
        "off" => false,
        _ => !state.host.avatar_settings.auto_apply,
    };
    let has_staged = state.host.avatar_settings.has_staged;
    let current_profile = state.host.avatar_settings.current_profile.clone();
    let staged_profile = state.host.avatar_settings.staged_profile.clone();
    let profiles = state.host.avatar_settings.profiles.clone();
    let load_mode = if confirm_mode { "preview" } else { "apply" };

    let close_discard = |state: &mut AppState, actions: &mut Vec<UiAction>| {
        if confirm_mode && has_staged {
            actions.push(UiAction::AvatarDiscardStaged);
        }
        state.quick.qm_presets_open = false;
    };

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(ui, "qm_presets_scrim_fx", "qm_presets_scrim") {
            push_click(actions);
            close_discard(state, actions);
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::AVATAR, 16.0).fg(accent);
                            ui.txt("Outfit Presets")
                                .sz(crate::theme::fs(14.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            if confirm_mode && has_staged {
                                let preview_lbl = if staged_profile.is_empty() {
                                    "Previewing"
                                } else {
                                    staged_profile.as_str()
                                };
                                ui.txt(&format!("Preview: {preview_lbl}"))
                                    .sz(crate::theme::fs(10.0))
                                    .semibold()
                                    .fg(AMBER)
                                    .px(6.0)
                                    .py(2.0)
                                    .bg(tint_alpha(AMBER, 32))
                                    .r(4.0);
                            }
                            if ui
                                .btn_with("qm_presets_close", |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .p(6.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .r(6.0)
                                .clicked()
                            {
                                push_click(actions);
                                close_discard(state, actions);
                            }
                        })
                        .align_center()
                        .gap(8.0);

                        ui.row(|ui| {
                            // Left: Preset list
                            ui.col(|ui| {
                                ui.scroll("qm_presets_list_scroll", |ui| {
                                    ui.col(|ui| {
                                        let default_active = current_profile.is_empty()
                                            || current_profile.eq_ignore_ascii_case("default");
                                        let default_staged = has_staged
                                            && staged_profile.eq_ignore_ascii_case("default");
                                        let mut render_preset_row =
                                            |id: &str,
                                             label: &str,
                                             prof_val: &str,
                                             is_active: bool,
                                             is_staged: bool| {
                                                let highlighted = is_staged || (!has_staged && is_active);
                                                if ui
                                                    .btn_with(id, |ui| {
                                                        ui.row(|ui| {
                                                            ui.txt(label)
                                                                .sz(crate::theme::fs(11.5))
                                                                .semibold()
                                                                .fg(if highlighted {
                                                                    TEXT_PRIMARY
                                                                } else {
                                                                    TEXT_MUTED
                                                                })
                                                                .ellipsis()
                                                                .grow(1.0);
                                                            if is_staged {
                                                                ui.txt("PREVIEW")
                                                                    .sz(crate::theme::fs(8.5))
                                                                    .bold()
                                                                    .fg(AMBER)
                                                                    .px(5.0)
                                                                    .py(2.0)
                                                                    .bg(tint_alpha(AMBER, 35))
                                                                    .r(4.0);
                                                            } else if is_active {
                                                                ui.txt("ACTIVE")
                                                                    .sz(crate::theme::fs(8.5))
                                                                    .bold()
                                                                    .fg(EMERALD)
                                                                    .px(5.0)
                                                                    .py(2.0)
                                                                    .bg(tint_alpha(EMERALD, 35))
                                                                    .r(4.0);
                                                            }
                                                        })
                                                        .align_center()
                                                        .gap(6.0)
                                                        .grow(1.0);
                                                    })
                                                    .w_frac(1.0)
                                                    .px(10.0)
                                                    .py(8.0)
                                                    .bg(if is_staged {
                                                        tint_alpha(AMBER, 38)
                                                    } else if is_active {
                                                        tint_alpha(accent, 42)
                                                    } else {
                                                        tile_idle_bg()
                                                    })
                                                    .hover_bg(tile_idle_hover())
                                                    .bd(1.0, if is_staged { tint_alpha(AMBER, 175) } else { border_subtle() })
                                                    .bevel_rounded(6.5, 1.3)
                                                    .clicked()
                                                {
                                                    push_click(actions);
                                                    actions.push(UiAction::AvatarLoadProfile {
                                                        profile: String::from(prof_val),
                                                        mode: String::from(load_mode),
                                                    });
                                                }
                                            };

                                        render_preset_row(
                                            "qm_preset_row_default",
                                            "Default",
                                            "default",
                                            default_active,
                                            default_staged,
                                        );

                                        for (idx, prof) in profiles.iter().enumerate() {
                                            let is_act = current_profile == *prof;
                                            let is_stg = has_staged && staged_profile == *prof;
                                            render_preset_row(
                                                &format!("qm_preset_row_{idx}"),
                                                prof,
                                                prof,
                                                is_act,
                                                is_stg,
                                            );
                                        }
                                    })
                                    .gap(5.0);
                                })
                                .grow(1.0);
                            })
                            .grow(1.0)
                            .h_frac(1.0)
                            .p(8.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(8.0, 1.4);

                            // Right: Live 3D Avatar Turntable showing the preset
                            ui.col(|ui| {
                                crate::avatar_settings_view::render_avatar_turntable_stage(
                                    ui,
                                    state,
                                    1,
                                    "local",
                                    "qm_presets_turntable_drag",
                                    "",
                                    accent,
                                    actions,
                                );
                            })
                            .grow(1.15)
                            .h_frac(1.0);
                        })
                        .grow(1.0)
                        .gap(10.0);

                        // Bottom action bar
                        ui.row(|ui| {
                            if confirm_mode {
                                if ui
                                    .btn_with("qm_presets_cancel", |ui| {
                                        ui.txt(crate::i18n::t("common.cancel").as_ref())
                                            .sz(crate::theme::fs(11.5))
                                            .semibold()
                                            .align(TextAlign::Center)
                                            .fg(TEXT_MUTED)
                                            .grow(1.0);
                                    })
                                    .grow(0.8)
                                    .py(8.0)
                                    .bg(tile_idle_bg())
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, border_subtle())
                                    .bevel_rounded(6.5, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    close_discard(state, actions);
                                }

                                let confirm_resp = ui
                                    .btn_with("qm_presets_confirm", |ui| {
                                        ui.txt(crate::i18n::t("common.confirm").as_ref())
                                            .sz(crate::theme::fs(11.5))
                                            .bold()
                                            .align(TextAlign::Center)
                                            .fg(if has_staged { TEXT_PRIMARY } else { TEXT_DIM })
                                            .grow(1.0);
                                    })
                                    .grow(1.2)
                                    .py(8.0)
                                    .bg(if has_staged {
                                        tint_alpha(accent, 68)
                                    } else {
                                        tile_idle_bg()
                                    })
                                    .hover_bg(if has_staged {
                                        tint_alpha(accent, 96)
                                    } else {
                                        tile_idle_bg()
                                    })
                                    .bd(1.2, border_subtle())
                                    .bevel_rounded(6.5, 1.3)
                                    .opacity(if has_staged { 1.0 } else { 0.55 });
                                if has_staged && confirm_resp.clicked() {
                                    push_click(actions);
                                    actions.push(UiAction::AvatarApplyStaged);
                                    state.quick.qm_presets_open = false;
                                }
                            } else if ui
                                .btn_with("qm_presets_done", |ui| {
                                    ui.txt("Done")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(8.0)
                                .bg(tint_alpha(accent, 52))
                                .hover_bg(tint_alpha(accent, 82))
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                state.quick.qm_presets_open = false;
                            }
                        })
                        .w_frac(1.0)
                        .gap(8.0);
                    })
                    .w(620.0)
                    .h(520.0)
                    .p(14.0)
                    .gap(10.0)
                    .bg(Color::rgba(15, 19, 28, 248))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 190));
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

pub fn render_group_mod_prompt_modal(
    ui: &mut UiContext,
    prompt: &GroupModPromptSnapshot,
    _accent: Color,
    actions: &mut Vec<UiAction>,
    id_prefix: &str,
) {
    let scrim_fx_id = format!("{}_group_mod_scrim_fx", id_prefix);
    let scrim_id = format!("{}_group_mod_scrim", id_prefix);
    let close_id = format!("{}_group_mod_close", id_prefix);
    let cancel_id = format!("{}_group_mod_cancel", id_prefix);
    let never_id = format!("{}_group_mod_never", id_prefix);
    let join_id = format!("{}_group_mod_join", id_prefix);

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(ui, &scrim_fx_id, &scrim_id) {
            push_click(actions);
            actions.push(UiAction::ContentResolveGroupModPrompt {
                accept: false,
                never_show: false,
            });
        }

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::PLAYERS, 16.0).fg(AMBER);
                            ui.txt("Group Moderated Instance")
                                .sz(crate::theme::fs(13.5))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            if ui
                                .btn_with(&close_id, |ui| {
                                    icons::icon(ui, icons::CLOSE, 13.0).fg(TEXT_MUTED);
                                })
                                .p(5.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .r(5.0)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::ContentResolveGroupModPrompt {
                                    accept: false,
                                    never_show: false,
                                });
                            }
                        })
                        .align_center()
                        .gap(8.0);

                        ui.col(|ui| {
                            if !prompt.group_name.is_empty() {
                                ui.row(|ui| {
                                    ui.txt(&prompt.group_name)
                                        .sz(crate::theme::fs(12.5))
                                        .bold()
                                        .fg(TEXT_PRIMARY);
                                    if prompt.is_verified {
                                        ui.txt("VERIFIED")
                                            .sz(crate::theme::fs(9.0))
                                            .bold()
                                            .fg(EMERALD)
                                            .px(5.0)
                                            .py(2.0)
                                            .bg(tint_alpha(EMERALD, 35))
                                            .r(4.0);
                                    }
                                })
                                .align_center()
                                .gap(6.0);
                            }
                            if !prompt.world_name.is_empty() || !prompt.instance_name.is_empty() {
                                let label = if !prompt.world_name.is_empty()
                                    && !prompt.instance_name.is_empty()
                                {
                                    format!("{} - {}", prompt.world_name, prompt.instance_name)
                                } else if !prompt.world_name.is_empty() {
                                    prompt.world_name.clone()
                                } else {
                                    prompt.instance_name.clone()
                                };
                                ui.txt(&label).sz(crate::theme::fs(10.5)).fg(TEXT_MUTED).wrap();
                            }
                            let privacy_label = if prompt.privacy.is_empty() {
                                "group"
                            } else {
                                prompt.privacy.as_str()
                            };
                            let mod_note = if prompt.moderator_count > 0 {
                                format!(
                                    "This {} instance is moderated by its group ({} moderator{}). Group moderators can kick or moderate within this instance.",
                                    privacy_label,
                                    prompt.moderator_count,
                                    if prompt.moderator_count == 1 { "" } else { "s" }
                                )
                            } else {
                                format!(
                                    "This {} instance is moderated by its group. Group moderators can kick or moderate within this instance.",
                                    privacy_label
                                )
                            };
                            ui.txt(&mod_note).sz(crate::theme::fs(10.5)).fg(TEXT_DIM).wrap();
                        })
                        .p(10.0)
                        .gap(5.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .r(8.0);

                        ui.row(|ui| {
                            if ui
                                .btn_with(&cancel_id, |ui| {
                                    ui.txt(crate::i18n::t("common.cancel").as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .px(12.0)
                                .py(8.5)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::ContentResolveGroupModPrompt {
                                    accept: false,
                                    never_show: false,
                                });
                            }

                            if ui
                                .btn_with(&never_id, |ui| {
                                    ui.txt("Don't Ask Again")
                                        .sz(crate::theme::fs(10.5))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_MUTED)
                                        .grow(1.0);
                                })
                                .px(10.0)
                                .py(8.5)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::ContentResolveGroupModPrompt {
                                    accept: true,
                                    never_show: true,
                                });
                            }

                            if ui
                                .btn_with(&join_id, |ui| {
                                    ui.txt("Join Instance")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(8.5)
                                .bg(tint_alpha(EMERALD, 52))
                                .hover_bg(tint_alpha(EMERALD, 85))
                                .bd(1.5, tint_alpha(EMERALD, 195))
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::ContentResolveGroupModPrompt {
                                    accept: true,
                                    never_show: false,
                                });
                            }
                        })
                        .gap(8.0);
                    })
                    .w(430.0)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(15, 19, 28, 248))
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.0)
                    .shadow(22.0, Color::rgba(0, 0, 0, 190));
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
