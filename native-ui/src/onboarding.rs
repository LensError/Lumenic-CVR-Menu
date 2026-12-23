use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, Rect, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, LocaleInfoDto, OnboardingStage, UiAction};
use crate::theme::{
    border_subtle, card_bg, card_inner_bg, push_click, tint_alpha, AMBER, EMERALD, SHADOW_CARD,
    TEXT_DIM, TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TourSurface {
    Main,
    Quick,
}

struct TourStepDef {
    surface: TourSurface,
    target_tab: &'static str,
    target_rect_key: Option<&'static str>,
    block_target_clicks: bool,
    gesture_key: Option<&'static str>,
    title_key: &'static str,
    body_key: &'static str,
}

const TOUR_STEPS: &[TourStepDef] = &[
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "home",
        target_rect_key: Some("mm_dock"),
        block_target_clicks: false,
        gesture_key: None,
        title_key: "onboarding.tour.s1.title",
        body_key: "onboarding.tour.s1.body",
    },
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "home",
        target_rect_key: Some("mm_dock_exit"),
        block_target_clicks: false,
        gesture_key: None,
        title_key: "onboarding.tour.s2.title",
        body_key: "onboarding.tour.s2.body",
    },
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "home",
        target_rect_key: Some("mm_dock_props"),
        block_target_clicks: true,
        gesture_key: Some("onboarding.tour.gesture_hold"),
        title_key: "onboarding.tour.s3.title",
        body_key: "onboarding.tour.s3.body",
    },
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "home",
        target_rect_key: Some("mm_tools_reorder"),
        block_target_clicks: false,
        gesture_key: None,
        title_key: "onboarding.tour.s4.title",
        body_key: "onboarding.tour.s4.body",
    },
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "home",
        target_rect_key: Some("mm_search_bar"),
        block_target_clicks: false,
        gesture_key: None,
        title_key: "onboarding.tour.s5.title",
        body_key: "onboarding.tour.s5.body",
    },
    TourStepDef {
        surface: TourSurface::Main,
        target_tab: "worlds",
        target_rect_key: Some("cb_worlds_grid"),
        block_target_clicks: false,
        gesture_key: None,
        title_key: "onboarding.tour.s6.title",
        body_key: "onboarding.tour.s6.body",
    },
    TourStepDef {
        surface: TourSurface::Quick,
        target_tab: "home",
        target_rect_key: Some("qm_tab_audio"),
        block_target_clicks: true,
        gesture_key: None,
        title_key: "onboarding.tour.s7.title",
        body_key: "onboarding.tour.s7.body",
    },
    TourStepDef {
        surface: TourSurface::Quick,
        target_tab: "home",
        target_rect_key: Some("qm_tab_props"),
        block_target_clicks: true,
        gesture_key: Some("onboarding.tour.gesture_double_tap"),
        title_key: "onboarding.tour.s8.title",
        body_key: "onboarding.tour.s8.body",
    },
    TourStepDef {
        surface: TourSurface::Quick,
        target_tab: "home",
        target_rect_key: Some("qm_top_bar"),
        block_target_clicks: true,
        gesture_key: None,
        title_key: "onboarding.tour.s9.title",
        body_key: "onboarding.tour.s9.body",
    },
    TourStepDef {
        surface: TourSurface::Quick,
        target_tab: "home",
        target_rect_key: Some("qm_avatar_settings"),
        block_target_clicks: true,
        gesture_key: None,
        title_key: "onboarding.tour.s10.title",
        body_key: "onboarding.tour.s10.body",
    },
];

pub fn tour_step_count() -> usize {
    TOUR_STEPS.len()
}

pub fn is_quick_tour_active(state: &AppState) -> bool {
    if let OnboardingStage::SpotlightTour(step_idx) = state.main_menu.onboarding_stage {
        let clamped = step_idx.min(TOUR_STEPS.len().saturating_sub(1));
        TOUR_STEPS[clamped].surface == TourSurface::Quick
    } else {
        false
    }
}

pub fn prepare_frame(state: &mut AppState, actions: &mut Vec<UiAction>) {
    if let OnboardingStage::SpotlightTour(step_idx) = state.main_menu.onboarding_stage {
        let clamped = step_idx.min(TOUR_STEPS.len().saturating_sub(1));
        if clamped != step_idx {
            state.main_menu.onboarding_stage = OnboardingStage::SpotlightTour(clamped);
        }
        let step = &TOUR_STEPS[clamped];
        if step.surface == TourSurface::Main && state.main_menu.active_tab != step.target_tab {
            state.main_menu.active_tab = String::from(step.target_tab);
            state.main_menu.spotlight_rects.clear();
            crate::main_menu::close_all_detail_overlays(actions);
        }
    }
}

pub fn is_active(state: &AppState) -> bool {
    !matches!(state.main_menu.onboarding_stage, OnboardingStage::Inactive)
}

pub fn maybe_auto_start(state: &mut AppState) {
    if !state.host.onboarding_completed
        && !state.main_menu.onboarding_auto_started
        && matches!(state.main_menu.onboarding_stage, OnboardingStage::Inactive)
    {
        state.main_menu.onboarding_auto_started = true;
        state.main_menu.onboarding_quick_page = 0;
        state.main_menu.onboarding_stage = OnboardingStage::Language;
    }
}

pub fn start_onboarding(state: &mut AppState) {
    state.main_menu.onboarding_auto_started = true;
    state.main_menu.onboarding_quick_page = 0;
    state.main_menu.onboarding_stage = OnboardingStage::Language;
}

pub fn start_guided_tour(state: &mut AppState) {
    state.main_menu.onboarding_auto_started = true;
    state.main_menu.onboarding_stage = OnboardingStage::SpotlightTour(0);
}

fn finish_onboarding(state: &mut AppState, actions: &mut Vec<UiAction>) {
    state.main_menu.onboarding_stage = OnboardingStage::Inactive;
    state.main_menu.onboarding_quick_page = 0;
    state.host.onboarding_completed = true;
    actions.push(UiAction::SetOnboardingCompleted { completed: true });
    if state.host.show_whats_new {
        state.host.show_whats_new = false;
        actions.push(UiAction::DismissWhatsNew);
    }
}

pub fn render_onboarding_overlay(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let stage = state.main_menu.onboarding_stage;
    if matches!(stage, OnboardingStage::Inactive) {
        return;
    }

    if !state.main_menu.locale_picker_fonts_requested {
        state.main_menu.locale_picker_fonts_requested = true;
        actions.push(UiAction::EnsureLocalePickerFonts);
    }

    match stage {
        OnboardingStage::Inactive => {}
        OnboardingStage::Language => render_language_stage(ui, state, accent, actions),
        OnboardingStage::WelcomeDisclaimer => render_disclaimer_stage(ui, state, accent, actions),
        OnboardingStage::QuickSettings => render_quick_settings_stage(ui, state, accent, actions),
        OnboardingStage::TourOffer => render_tour_offer_stage(ui, state, accent, actions),
        OnboardingStage::SpotlightTour(step_idx) => {
            render_spotlight_tour(ui, state, step_idx, TourSurface::Main, accent, actions)
        }
    }
}

pub fn render_quick_tour_overlay(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    if let OnboardingStage::SpotlightTour(step_idx) = state.main_menu.onboarding_stage {
        render_spotlight_tour(ui, state, step_idx, TourSurface::Quick, accent, actions);
    }
}

fn centered_modal_shell(
    ui: &mut UiContext,
    id_prefix: &str,
    width: f32,
    scrim_alpha: u8,
    _accent: Color,
    body: impl FnOnce(&mut UiContext),
) {
    ui.zstack(|ui| {
        ui.push_id(&format!("{id_prefix}_scrim"));
        ui.col(|_| {})
            .w_frac(1.0)
            .h_frac(1.0)
            .bg(Color::rgba(4, 7, 14, scrim_alpha));
        ui.pop_id();

        ui.push_id(&format!("{id_prefix}_hit"));
        let _ = ui
            .tap_btn_with(&format!("{id_prefix}_hit_btn"), |_| {})
            .w_frac(1.0)
            .h_frac(1.0)
            .bg(Color::TRANSPARENT)
            .hover_bg(Color::TRANSPARENT)
            .clicked();
        ui.pop_id();

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                ui.col(body)
                    .w(width)
                    .p(20.0)
                    .gap(12.0)
                    .bg(card_bg())
                    .bd(1.5, border_subtle())
                    .bevel_rounded(12.0, 2.2)
                    .shadow(24.0, SHADOW_CARD).card_glow();
                ui.col(|_| {}).grow(1.0);
            })
            .align_center();
            ui.col(|_| {}).grow(1.0);
        })
        .w_frac(1.0)
        .h_frac(1.0);
    })
    .w_frac(1.0)
    .h_frac(1.0);
}

fn render_language_stage(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let active_code = crate::i18n::normalize_locale_code(&state.host.ui_language).to_owned();
    let locales: Vec<LocaleInfoDto> = if !state.host.available_locales.is_empty() {
        state.host.available_locales.clone()
    } else {
        crate::i18n::BUILTIN_LOCALES
            .iter()
            .map(|m| LocaleInfoDto {
                code: m.code.to_owned(),
                native_name: m.native_name.to_owned(),
                english_name: m.english_name.to_owned(),
                native_validated: m.native_validated,
                is_custom: false,
            })
            .collect()
    };

    let mut selected_code: Option<String> = None;
    let mut continue_clicked = false;

    centered_modal_shell(ui, "mm_ob_lang", 620.0, 195, accent, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::WORLD, 20.0).fg(accent);
            ui.col(|ui| {
                let title = crate::i18n::t("lang.choose_title");
                ui.txt(title.as_ref())
                    .sz(crate::theme::fs(16.0))
                    .bold()
                    .fg(TEXT_PRIMARY);
                let sub = crate::i18n::t("lang.subtitle");
                ui.txt(sub.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED);
            })
            .gap(2.0)
            .grow(1.0);
        })
        .align_center()
        .gap(10.0);

        for pair in locales.chunks(2) {
            ui.row(|ui| {
                for loc in pair {
                    let is_active = active_code.eq_ignore_ascii_case(&loc.code);
                    let btn_id = format!("mm_ob_lang_{}", loc.code);
                    if ui
                        .tap_btn_with(&btn_id, |ui| {
                            ui.row(|ui| {
                                ui.col(|ui| {
                                    ui.txt(&loc.native_name)
                                        .sz(crate::theme::fs(13.0))
                                        .bold()
                                        .fg(TEXT_PRIMARY)
                                        .ellipsis();
                                    if loc.english_name != loc.native_name {
                                        ui.txt(&loc.english_name)
                                            .sz(crate::theme::fs(11.0))
                                            .fg(TEXT_MUTED)
                                            .ellipsis();
                                    }
                                })
                                .gap(1.5)
                                .grow(1.0);

                                if loc.is_custom {
                                    let b = crate::i18n::t("lang.custom_badge");
                                    ui.txt(b.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(accent)
                                        .px(6.0)
                                        .py(2.0)
                                        .bg(crate::theme::tint_bg(accent, 34))
                                        .bd(1.0, border_subtle())
                                        .r(4.0);
                                } else if !loc.native_validated {
                                    let b = crate::i18n::t("lang.draft_short");
                                    ui.txt(b.as_ref())
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .fg(AMBER)
                                        .px(6.0)
                                        .py(2.0)
                                        .bg(crate::theme::tint_bg(AMBER, 34))
                                        .bd(1.0, tint_alpha(AMBER, 110))
                                        .r(4.0);
                                }
                            })
                            .align_center()
                            .gap(6.0)
                            .grow(1.0);
                        })
                        .grow(1.0)
                        .px(12.0)
                        .py(9.0)
                        .bg(if is_active {
                            crate::theme::tint_bg(accent, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(
                            if is_active { 1.5 } else { 1.0 },
                            if is_active {
                                tint_alpha(accent, 195)
                            } else {
                                border_subtle()
                            },
                        )
                        .bevel_rounded(7.5, 1.3)
                        .clicked()
                        && !is_active
                    {
                        selected_code = Some(loc.code.clone());
                    }
                }
                if pair.len() == 1 {
                    ui.txt("").grow(1.0);
                }
            })
            .gap(8.0);
        }

        let partial = crate::i18n::t("lang.partial_note");
        ui.row(|ui| {
            icons::icon(ui, icons::INFO, 13.5).fg(AMBER);
            ui.txt(partial.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .wrap()
                .grow(1.0);
        })
        .align_center()
        .px(10.0)
        .py(6.0)
        .gap(7.0)
        .bg(crate::theme::tint_bg(AMBER, 22))
        .bd(1.0, tint_alpha(AMBER, 95))
        .bevel_rounded(6.5, 1.2);

        let hint = crate::i18n::tf("lang.custom_hint", &[("code", &active_code)]);
        ui.txt(&hint)
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_DIM)
            .ellipsis();

        ui.row(|ui| {
            if !active_code.eq_ignore_ascii_case("en")
                && ui
                    .tap_btn_with("mm_ob_lang_reset_en", |ui| {
                        ui.txt("Reset to English")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_MUTED);
                    })
                    .px(12.0)
                    .py(8.5)
                    .bg(card_inner_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(6.5, 1.3)
                    .clicked()
            {
                selected_code = Some(String::from("en"));
            }

            ui.txt("").grow(1.0);

            if ui
                .tap_btn_with("mm_ob_lang_continue", |ui| {
                    let cont = crate::i18n::t("common.continue");
                    ui.txt(cont.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY);
                })
                .px(22.0)
                .py(9.0)
                .bg(crate::theme::tint_bg(accent, 65))
                .hover_bg(crate::theme::tint_bg(accent, 98))
                .bd(1.5, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                continue_clicked = true;
            }
        })
        .align_center()
        .gap(8.0);
    });

    if let Some(code) = selected_code {
        push_click(actions);
        state.host.ui_language = code.clone();
        crate::i18n::set_active_locale(&code);
        actions.push(UiAction::SetUiLanguage { code });
    }
    if continue_clicked {
        push_click(actions);
        state.main_menu.onboarding_quick_page = 0;
        if state.host.disclaimer_accepted {
            state.main_menu.onboarding_stage = OnboardingStage::QuickSettings;
        } else {
            state.main_menu.onboarding_stage = OnboardingStage::WelcomeDisclaimer;
        }
    }
}

fn render_disclaimer_stage(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let mut back_clicked = false;
    let mut accept_clicked = false;

    centered_modal_shell(ui, "mm_ob_disc", 630.0, 195, accent, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::BOLT, 18.0).fg(accent);
            let welcome = crate::i18n::t("settings.modal.welcome_title");
            ui.txt(welcome.as_ref())
                .sz(crate::theme::fs(16.0))
                .bold()
                .fg(TEXT_PRIMARY)
                .grow(1.0);
        })
        .align_center()
        .gap(8.0);

        ui.col(|ui| {
            ui.row(|ui| {
                icons::icon(ui, icons::BELL, 15.0).fg(AMBER);
                let warn_title = crate::i18n::t("onboarding.disc.warn_title");
                ui.txt(warn_title.as_ref())
                    .sz(crate::theme::fs(12.0))
                    .bold()
                    .fg(AMBER)
                    .wrap()
                    .grow(1.0);
            })
            .align_center()
            .gap(6.0);

            let warn_body = crate::i18n::t("onboarding.disc.warn_body");
            ui.txt(warn_body.as_ref())
                .sz(crate::theme::fs(11.5))
                .fg(TEXT_PRIMARY)
                .wrap();
        })
        .p(11.0)
        .gap(6.0)
        .bg(crate::theme::tint_bg(AMBER, 30))
        .bd(1.5, tint_alpha(AMBER, 190))
        .bevel_rounded(8.0, 1.5);

        ui.col(|ui| {
            let sup_title = crate::i18n::t("onboarding.disc.support_title");
            ui.txt(sup_title.as_ref())
                .sz(crate::theme::fs(12.0))
                .bold()
                .fg(TEXT_PRIMARY);
            let sup_body1 = crate::i18n::t("onboarding.disc.support_body1");
            ui.txt(sup_body1.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .wrap();
            let sup_body2 = crate::i18n::t("onboarding.disc.support_body2");
            ui.txt(sup_body2.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .wrap();
        })
        .p(10.0)
        .gap(5.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(8.0, 1.4);

        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_ob_disc_back", |ui| {
                    let b = crate::i18n::t("common.back");
                    ui.txt(b.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_MUTED);
                })
                .px(14.0)
                .py(9.0)
                .bg(card_inner_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                back_clicked = true;
            }

            if ui
                .tap_btn_with("mm_ob_disc_gh", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::WORLD, 13.0).fg(accent);
                        let gh = crate::i18n::t("settings.modal.open_github");
                        ui.txt(gh.as_ref())
                            .sz(crate::theme::fs(11.5))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(5.0);
                })
                .px(14.0)
                .py(9.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenExternalUrl {
                    url: String::from("https://github.com/LensError/Lumenic-CVR-Menu"),
                });
            }

            if ui
                .tap_btn_with("mm_ob_disc_ok", |ui| {
                    let ok = crate::i18n::t("onboarding.disc.accept_continue");
                    ui.txt(ok.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                })
                .grow(1.0)
                .py(9.0)
                .bg(crate::theme::tint_bg(accent, 65))
                .hover_bg(crate::theme::tint_bg(accent, 98))
                .bd(1.5, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                accept_clicked = true;
            }
        })
        .align_center()
        .gap(8.0);
    });

    if back_clicked {
        push_click(actions);
        state.main_menu.onboarding_stage = OnboardingStage::Language;
    } else if accept_clicked {
        push_click(actions);
        state.host.disclaimer_accepted = true;
        actions.push(UiAction::AcceptDisclaimer);
        state.main_menu.onboarding_quick_page = 0;
        state.main_menu.onboarding_stage = OnboardingStage::QuickSettings;
    }
}

fn quick_toggle_row(
    ui: &mut UiContext,
    id: &str,
    label: &str,
    desc: &str,
    active: bool,
    _accent: Color,
) -> bool {
    let on_off = if active {
        crate::i18n::t("common.on")
    } else {
        crate::i18n::t("common.off")
    };
    ui.tap_btn_with(id, |ui| {
        ui.row(|ui| {
            ui.col(|ui| {
                ui.txt(label)
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis();
                if !desc.is_empty() {
                    ui.txt(desc)
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .wrap();
                }
            })
            .gap(1.5)
            .grow(1.0);
            ui.txt(on_off.as_ref())
                .sz(crate::theme::fs(11.0))
                .bold()
                .fg(if active { EMERALD } else { TEXT_MUTED })
                .px(8.0)
                .py(3.0)
                .bg(if active {
                    crate::theme::tint_bg(EMERALD, 42)
                } else {
                    tile_idle_bg()
                })
                .bd(
                    1.0,
                    if active {
                        tint_alpha(EMERALD, 185)
                    } else {
                        border_subtle()
                    },
                )
                .bevel_rounded(5.0, 1.2);
        })
        .align_center()
        .gap(8.0)
        .grow(1.0);
    })
    .w_frac(1.0)
    .px(10.0)
    .py(7.0)
    .bg(card_inner_bg())
    .hover_bg(tile_idle_hover())
    .bd(1.0, border_subtle())
    .bevel_rounded(6.5, 1.3)
    .clicked()
}

fn render_quick_settings_stage(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let page = state.main_menu.onboarding_quick_page.min(1);
    let mut back_clicked = false;
    let mut next_clicked = false;

    // Lighter scrim (alpha 95) so the user can see live font/opacity/color changes behind the wizard.
    centered_modal_shell(ui, "mm_ob_qs", 580.0, 95, accent, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::SLIDERS, 18.0).fg(accent);
            ui.col(|ui| {
                let title = if page == 0 {
                    crate::i18n::t("onboarding.qs.look_title")
                } else {
                    crate::i18n::t("onboarding.qs.audio_title")
                };
                ui.txt(title.as_ref())
                    .sz(crate::theme::fs(15.5))
                    .bold()
                    .fg(TEXT_PRIMARY);
                let sub = crate::i18n::t("onboarding.qs.subtitle");
                ui.txt(sub.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED);
            })
            .gap(1.5)
            .grow(1.0);

            let step_txt = crate::i18n::tf(
                "onboarding.qs.page_badge",
                &[("cur", if page == 0 { "1" } else { "2" }), ("total", "2")],
            );
            ui.txt(&step_txt)
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(accent)
                .px(8.0)
                .py(3.5)
                .bg(crate::theme::tint_bg(accent, 34))
                .bd(1.0, border_subtle())
                .bevel_rounded(5.0, 1.2);
        })
        .align_center()
        .gap(9.0);

        if page == 0 {
            // Sub-step 2A: Look & Readability
            let cur_pct = (state.host.font_scale.clamp(0.5, 2.5) * 100.0).round() as i32;
            ui.col(|ui| {
                ui.row(|ui| {
                    let ts_lbl = crate::i18n::t("settings.lumenic.text_size");
                    ui.txt(ts_lbl.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .min_w(120.0);
                    for (pct, lbl) in [(80, "80%"), (100, "100%"), (120, "120%"), (140, "140%")] {
                        let active = (cur_pct - pct).abs() <= 2;
                        if ui
                            .tap_btn_with(&format!("mm_ob_ts_{pct}"), |ui| {
                                ui.txt(lbl)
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
                            .bevel_rounded(5.5, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            let next_s = pct as f32 / 100.0;
                            state.host.font_scale = next_s;
                            actions.push(UiAction::SetFontScale { scale: next_s });
                        }
                    }
                })
                .align_center()
                .gap(6.0);
                let ts_desc = crate::i18n::t("onboarding.qs.desc.text_size");
                ui.txt(ts_desc.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
            })
            .px(10.0)
            .py(7.0)
            .gap(4.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3);

            let op_pct = (state.host.panel_opacity.clamp(0.5, 1.0) * 100.0).round() as i32;
            let slot = state
                .main_menu
                .settings_sliders
                .entry(String::from("_ob_panel_opacity"))
                .or_insert((op_pct as f32, op_pct));
            if slot.1 != op_pct {
                slot.0 = op_pct as f32;
                slot.1 = op_pct;
            }
            let (cur_f, last_i) = (&mut slot.0, &mut slot.1);
            let mut emit_op: Option<f32> = None;
            ui.col(|ui| {
                let po_lbl = crate::i18n::t("settings.lumenic.panel_opacity");
                let sl = crate::widgets::styled_slider(
                    ui,
                    "mm_ob_opacity",
                    po_lbl.as_ref(),
                    &format!("{op_pct}%"),
                    cur_f,
                    50.0..=100.0,
                    accent,
                    true,
                    false,
                );
                if sl.changed {
                    let next_pct = (*cur_f).round().clamp(50.0, 100.0) as i32;
                    *cur_f = next_pct as f32;
                    if next_pct != *last_i {
                        *last_i = next_pct;
                        emit_op = Some(next_pct as f32 / 100.0);
                    }
                }
                let op_desc = crate::i18n::t("onboarding.qs.desc.opacity");
                ui.txt(op_desc.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
            })
            .px(10.0)
            .py(7.0)
            .gap(3.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3);
            if let Some(op) = emit_op {
                state.host.panel_opacity = op;
                actions.push(UiAction::SetPanelOpacity { opacity: op });
            }

            let col_lbl = crate::i18n::t("settings.colors.colorize_menu");
            let col_desc = crate::i18n::t("onboarding.qs.desc.colorize");
            if quick_toggle_row(
                ui,
                "mm_ob_colorize",
                col_lbl.as_ref(),
                col_desc.as_ref(),
                state.host.colorize_menu,
                accent,
            ) {
                push_click(actions);
                let next = !state.host.colorize_menu;
                state.host.colorize_menu = next;
                actions.push(UiAction::SetColorizeMenu { enabled: next });
            }

            let glow_lbl = crate::i18n::t("settings.lumenic.cursor_glow");
            let glow_desc = crate::i18n::t("onboarding.qs.desc.glow");
            if quick_toggle_row(
                ui,
                "mm_ob_glow",
                glow_lbl.as_ref(),
                glow_desc.as_ref(),
                state.host.cursor_glow,
                accent,
            ) {
                push_click(actions);
                let next = !state.host.cursor_glow;
                state.host.cursor_glow = next;
                actions.push(UiAction::SetCursorGlow { enabled: next });
            }
        } else {
            // Sub-step 2B: Audio & Comfort
            let snd_lbl = crate::i18n::t("settings.lumenic.click_sounds");
            let snd_desc = crate::i18n::t("onboarding.qs.desc.click_sounds");
            if quick_toggle_row(
                ui,
                "mm_ob_snd_toggle",
                snd_lbl.as_ref(),
                snd_desc.as_ref(),
                state.host.ui_click_sounds,
                accent,
            ) {
                let next = !state.host.ui_click_sounds;
                state.host.ui_click_sounds = next;
                actions.push(UiAction::ToggleUiClickSounds);
                if next {
                    actions.push(UiAction::PlayUiSound {
                        sound: String::from("Click"),
                    });
                }
            }

            ui.col(|ui| {
                ui.row(|ui| {
                    let sp_lbl = crate::i18n::t("settings.lumenic.sound_pack");
                    ui.txt(sp_lbl.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .min_w(120.0);
                    for (pack_id, lbl) in [("Glass", "Glass"), ("SoftSub", "SoftSub"), ("Vanilla", "Vanilla")] {
                        let active = state.host.ui_sound_pack.eq_ignore_ascii_case(pack_id);
                        if ui
                            .tap_btn_with(&format!("mm_ob_sp_{pack_id}"), |ui| {
                                ui.txt(lbl)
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
                            .bevel_rounded(5.5, 1.3)
                            .clicked()
                        {
                            state.host.ui_sound_pack = String::from(pack_id);
                            if !state.host.ui_click_sounds {
                                state.host.ui_click_sounds = true;
                                actions.push(UiAction::ToggleUiClickSounds);
                            }
                            actions.push(UiAction::SetUiSoundPack {
                                pack: String::from(pack_id),
                            });
                            actions.push(UiAction::PlayUiSound {
                                sound: String::from("Click"),
                            });
                        }
                    }
                })
                .align_center()
                .gap(6.0);
                let sp_desc = crate::i18n::t("onboarding.qs.desc.sound_pack");
                ui.txt(sp_desc.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
            })
            .px(10.0)
            .py(7.0)
            .gap(4.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3);

            let vol_pct = (state.host.ui_click_volume.clamp(0.0, 1.0) * 100.0).round() as i32;
            let vol_slot = state
                .main_menu
                .settings_sliders
                .entry(String::from("_ob_click_vol"))
                .or_insert((vol_pct as f32, vol_pct));
            if vol_slot.1 != vol_pct {
                vol_slot.0 = vol_pct as f32;
                vol_slot.1 = vol_pct;
            }
            let (cur_f, last_i) = (&mut vol_slot.0, &mut vol_slot.1);
            let mut emit_vol: Option<f32> = None;
            ui.col(|ui| {
                let cv_lbl = crate::i18n::t("settings.lumenic.click_volume");
                let sl = crate::widgets::styled_slider(
                    ui,
                    "mm_ob_click_vol",
                    cv_lbl.as_ref(),
                    &format!("{vol_pct}%"),
                    cur_f,
                    0.0..=100.0,
                    accent,
                    true,
                    false,
                );
                if sl.changed {
                    let next_pct = (*cur_f).round().clamp(0.0, 100.0) as i32;
                    *cur_f = next_pct as f32;
                    if next_pct != *last_i {
                        *last_i = next_pct;
                        emit_vol = Some(next_pct as f32 / 100.0);
                    }
                }
                let cv_desc = crate::i18n::t("onboarding.qs.desc.click_volume");
                ui.txt(cv_desc.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
            })
            .px(10.0)
            .py(7.0)
            .gap(3.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3);
            if let Some(vol) = emit_vol {
                state.host.ui_click_volume = vol;
                actions.push(UiAction::SetUiClickVolume { volume: vol });
                if state.host.ui_click_sounds && vol > 0.01 {
                    actions.push(UiAction::PlayUiSound {
                        sound: String::from("Click"),
                    });
                }
            }

            if state.host.is_vr {
                let scale_pct = (state.host.vr_main_menu_scale.clamp(0.7, 1.5) * 100.0).round() as i32;
                let slot = state
                    .main_menu
                    .settings_sliders
                    .entry(String::from("_ob_vr_scale"))
                    .or_insert((scale_pct as f32, scale_pct));
                if slot.1 != scale_pct {
                    slot.0 = scale_pct as f32;
                    slot.1 = scale_pct;
                }
                let (cur_f, last_i) = (&mut slot.0, &mut slot.1);
                let mut emit_scale: Option<f32> = None;
                ui.col(|ui| {
                    let lbl = crate::i18n::t("onboarding.qs.vr_scale");
                    let sl = crate::widgets::styled_slider(
                        ui,
                        "mm_ob_vr_scale",
                        lbl.as_ref(),
                        &format!("{scale_pct}%"),
                        cur_f,
                        70.0..=150.0,
                        accent,
                        true,
                        false,
                    );
                    if sl.changed {
                        let next_pct = ((*cur_f / 5.0).round() * 5.0).clamp(70.0, 150.0) as i32;
                        *cur_f = next_pct as f32;
                        if next_pct != *last_i {
                            *last_i = next_pct;
                            emit_scale = Some(next_pct as f32 / 100.0);
                        }
                    }
                    let vr_desc = crate::i18n::t("onboarding.qs.desc.vr_scale");
                    ui.txt(vr_desc.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .wrap();
                })
                .px(10.0)
                .py(7.0)
                .gap(3.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3);
                if let Some(v) = emit_scale {
                    state.host.vr_main_menu_scale = v;
                    actions.push(UiAction::SetVrMainMenuScale { value: v });
                }
            }

            let rh_lbl = crate::i18n::t("onboarding.qs.recent_history");
            let rh_desc = crate::i18n::t("onboarding.qs.desc.recent_history");
            if quick_toggle_row(
                ui,
                "mm_ob_recent_hist",
                rh_lbl.as_ref(),
                rh_desc.as_ref(),
                state.host.enable_recent_history,
                accent,
            ) {
                push_click(actions);
                let next = !state.host.enable_recent_history;
                state.host.enable_recent_history = next;
                actions.push(UiAction::SetEnableRecentHistory { enabled: next });
            }
        }

        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_ob_qs_back", |ui| {
                    let b = crate::i18n::t("common.back");
                    ui.txt(b.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_MUTED);
                })
                .px(16.0)
                .py(8.5)
                .bg(card_inner_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                back_clicked = true;
            }

            ui.txt("").grow(1.0);

            if ui
                .tap_btn_with("mm_ob_qs_next", |ui| {
                    let nxt = crate::i18n::t("common.next");
                    ui.txt(nxt.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY);
                })
                .px(24.0)
                .py(8.5)
                .bg(crate::theme::tint_bg(accent, 65))
                .hover_bg(crate::theme::tint_bg(accent, 98))
                .bd(1.5, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                next_clicked = true;
            }
        })
        .align_center()
        .gap(8.0);
    });

    if back_clicked {
        push_click(actions);
        if page > 0 {
            state.main_menu.onboarding_quick_page = 0;
        } else if state.host.disclaimer_accepted {
            state.main_menu.onboarding_stage = OnboardingStage::Language;
        } else {
            state.main_menu.onboarding_stage = OnboardingStage::WelcomeDisclaimer;
        }
    } else if next_clicked {
        push_click(actions);
        if page == 0 {
            state.main_menu.onboarding_quick_page = 1;
        } else {
            state.main_menu.onboarding_stage = OnboardingStage::TourOffer;
        }
    }
}

fn render_tour_offer_stage(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let mut start_tour = false;
    let mut skip_tour = false;

    centered_modal_shell(ui, "mm_ob_offer", 560.0, 195, accent, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::COMPASS, 20.0).fg(accent);
            let title = crate::i18n::t("onboarding.offer.title");
            ui.txt(title.as_ref())
                .sz(crate::theme::fs(16.0))
                .bold()
                .fg(TEXT_PRIMARY)
                .grow(1.0);
        })
        .align_center()
        .gap(8.0);

        let body = crate::i18n::t("onboarding.offer.body");
        ui.txt(body.as_ref())
            .sz(crate::theme::fs(12.0))
            .fg(TEXT_PRIMARY)
            .wrap();

        ui.col(|ui| {
            for bullet_key in [
                "onboarding.offer.b1",
                "onboarding.offer.b2",
                "onboarding.offer.b3",
            ] {
                ui.row(|ui| {
                    icons::icon(ui, icons::CHECK, 13.0).fg(EMERALD);
                    let txt = crate::i18n::t(bullet_key);
                    ui.txt(txt.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .wrap()
                        .grow(1.0);
                })
                .align_center()
                .gap(7.0);
            }
        })
        .p(11.0)
        .gap(6.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(8.0, 1.4);

        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_ob_offer_skip", |ui| {
                    let sk = crate::i18n::t("onboarding.offer.skip");
                    ui.txt(sk.as_ref())
                        .sz(crate::theme::fs(11.5))
                        .semibold()
                        .fg(TEXT_MUTED);
                })
                .px(16.0)
                .py(9.0)
                .bg(card_inner_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                skip_tour = true;
            }

            if ui
                .tap_btn_with("mm_ob_offer_start", |ui| {
                    let st = crate::i18n::t("onboarding.offer.start");
                    ui.txt(st.as_ref())
                        .sz(crate::theme::fs(12.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                })
                .grow(1.0)
                .py(9.0)
                .bg(crate::theme::tint_bg(accent, 65))
                .hover_bg(crate::theme::tint_bg(accent, 98))
                .bd(1.5, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                start_tour = true;
            }
        })
        .align_center()
        .gap(8.0);

        let note = crate::i18n::t("onboarding.offer.replay_note");
        ui.txt(note.as_ref())
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_DIM)
            .align(TextAlign::Center);
    });

    if skip_tour {
        push_click(actions);
        finish_onboarding(state, actions);
    } else if start_tour {
        push_click(actions);
        state.main_menu.onboarding_stage = OnboardingStage::SpotlightTour(0);
    }
}

fn render_spotlight_tour(
    ui: &mut UiContext,
    state: &mut AppState,
    step_idx: usize,
    current_surface: TourSurface,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let clamped = step_idx.min(TOUR_STEPS.len().saturating_sub(1));
    let step = &TOUR_STEPS[clamped];
    if step.surface != current_surface {
        return;
    }
    let total = TOUR_STEPS.len();
    let is_last = clamped + 1 >= total;

    let [vp_w, vp_h] = ui.viewport_size();
    let root_rect = match current_surface {
        TourSurface::Main => state.main_menu.mm_root_rect,
        TourSurface::Quick => state.quick.qm_root_rect,
    };
    let (vw, vh) = if let Some([_, _, rw, rh]) = root_rect {
        (rw.max(vp_w), rh.max(vp_h))
    } else {
        (vp_w.max(320.0), vp_h.max(240.0))
    };

    let rects_map = match current_surface {
        TourSurface::Main => &state.main_menu.spotlight_rects,
        TourSurface::Quick => &state.quick.spotlight_rects,
    };
    let target_rect: Option<Rect> = step.target_rect_key.and_then(|key| {
        let raw = *rects_map.get(key)?;
        let pad = 6.0_f32;
        let x0 = (raw.x - pad).clamp(0.0, vw);
        let y0 = (raw.y - pad).clamp(0.0, vh);
        let x1 = (raw.x + raw.w + pad).clamp(x0, vw);
        let y1 = (raw.y + raw.h + pad).clamp(y0, vh);
        let w = x1 - x0;
        let h = y1 - y0;
        if w > 2.0 && h > 2.0 {
            Some(Rect::new(x0, y0, w, h))
        } else {
            None
        }
    });

    let mut skip_clicked = false;
    let mut back_clicked = false;
    let mut next_clicked = false;

    let scrim_col = Color::rgba(4, 7, 14, 178);
    let step_badge = crate::i18n::tf(
        "onboarding.tour.step_badge",
        &[("cur", &(clamped + 1).to_string()), ("total", &total.to_string())],
    );
    let title = crate::i18n::t(step.title_key);
    let body = crate::i18n::t(step.body_key);
    let gesture = step.gesture_key.map(crate::i18n::t);

    if let Some(tr) = target_rect {
        let card_w = (380.0 * crate::theme::font_scale() / crate::theme::BASE_UI_SCALE)
            .max(380.0)
            .min((vw - 32.0).max(260.0));
        let est_h = 215.0_f32;
        let gap = 14.0_f32;
        let margin = 16.0_f32;

        let space_below = vh - (tr.y + tr.h + gap) - margin;
        let space_above = tr.y - gap - margin;
        let space_right = vw - (tr.x + tr.w + gap) - margin;
        let space_left = tr.x - gap - margin;

        let (cx, cy) = if space_below >= est_h {
            (
                (tr.x + tr.w * 0.5 - card_w * 0.5).clamp(margin, (vw - card_w - margin).max(margin)),
                tr.y + tr.h + gap,
            )
        } else if space_above >= est_h {
            (
                (tr.x + tr.w * 0.5 - card_w * 0.5).clamp(margin, (vw - card_w - margin).max(margin)),
                (tr.y - gap - est_h).max(margin),
            )
        } else if space_right >= card_w {
            (
                tr.x + tr.w + gap,
                (tr.y + tr.h * 0.5 - est_h * 0.5).clamp(margin, (vh - est_h - margin).max(margin)),
            )
        } else if space_left >= card_w {
            (
                (tr.x - gap - card_w).max(margin),
                (tr.y + tr.h * 0.5 - est_h * 0.5).clamp(margin, (vh - est_h - margin).max(margin)),
            )
        } else {
            (
                ((vw - card_w) * 0.5).clamp(margin, (vw - card_w - margin).max(margin)),
                ((vh - est_h) * 0.5).clamp(margin, (vh - est_h - margin).max(margin)),
            )
        };

        ui.overlay(|ui| {
            // 4-rect cutout scrim absorbing clicks outside the spotlighted target.
            let strips = [
                ("mm_tour_scrim_top", 0.0, 0.0, vw, tr.y),
                ("mm_tour_scrim_bot", 0.0, tr.y + tr.h, vw, (vh - (tr.y + tr.h)).max(0.0)),
                ("mm_tour_scrim_left", 0.0, tr.y, tr.x, tr.h),
                (
                    "mm_tour_scrim_right",
                    tr.x + tr.w,
                    tr.y,
                    (vw - (tr.x + tr.w)).max(0.0),
                    tr.h,
                ),
            ];
            for (sid, sx, sy, sw, sh) in strips {
                if sw > 0.5 && sh > 0.5 {
                    let _ = ui
                        .tap_btn_with(sid, |_| {})
                        .pos(sx, sy)
                        .w(sw)
                        .h(sh)
                        .bg(scrim_col)
                        .hover_bg(scrim_col)
                        .clicked();
                }
            }

            // Block accidental clicks on destructive targets (e.g. Exit button).
            if step.block_target_clicks {
                let _ = ui
                    .tap_btn_with("mm_tour_target_guard", |_| {})
                    .pos(tr.x, tr.y)
                    .w(tr.w)
                    .h(tr.h)
                    .bg(Color::TRANSPARENT)
                    .hover_bg(Color::TRANSPARENT)
                    .clicked();
            }

            // Glowing accent ring around spotlight target (passthrough).
            ui.col(|_| {})
                .pos((tr.x - 2.0).max(0.0), (tr.y - 2.0).max(0.0))
                .w(tr.w + 4.0)
                .h(tr.h + 4.0)
                .bg(Color::TRANSPARENT)
                .bd(3.0, tint_alpha(accent, 95))
                .r(10.0)
                .passthrough();
            ui.col(|_| {})
                .pos(tr.x, tr.y)
                .w(tr.w)
                .h(tr.h)
                .bg(Color::TRANSPARENT)
                .bd(2.0, accent)
                .r(8.5)
                .passthrough();

            // Floating callout card.
            ui.col(|ui| {
                render_tour_callout_contents(
                    ui,
                    &step_badge,
                    gesture.as_deref(),
                    title.as_ref(),
                    body.as_ref(),
                    clamped > 0,
                    is_last,
                    accent,
                    &mut skip_clicked,
                    &mut back_clicked,
                    &mut next_clicked,
                );
            })
            .pos(cx, cy)
            .w(card_w)
            .p(16.0)
            .gap(10.0)
            .bg(card_bg())
            .bd(1.5, border_subtle())
            .bevel_rounded(11.0, 2.0)
            .shadow(22.0, SHADOW_CARD).card_glow();
        });
    } else {
        centered_modal_shell(ui, "mm_tour_center", 480.0, 178, accent, |ui| {
            render_tour_callout_contents(
                ui,
                &step_badge,
                gesture.as_deref(),
                title.as_ref(),
                body.as_ref(),
                clamped > 0,
                is_last,
                accent,
                &mut skip_clicked,
                &mut back_clicked,
                &mut next_clicked,
            );
        });
    }

    if skip_clicked {
        push_click(actions);
        finish_onboarding(state, actions);
    } else if back_clicked {
        push_click(actions);
        if clamped > 0 {
            let prev_idx = clamped - 1;
            let prev_surf = TOUR_STEPS[prev_idx].surface;
            state.main_menu.onboarding_stage = OnboardingStage::SpotlightTour(prev_idx);
            if prev_surf != current_surface {
                actions.push(UiAction::SwitchTourSurface {
                    surface: String::from(if prev_surf == TourSurface::Quick {
                        "quick"
                    } else {
                        "main"
                    }),
                });
            }
        } else {
            state.main_menu.onboarding_stage = OnboardingStage::TourOffer;
        }
    } else if next_clicked {
        push_click(actions);
        if is_last {
            finish_onboarding(state, actions);
        } else {
            let next_idx = clamped + 1;
            let next_surf = TOUR_STEPS[next_idx].surface;
            state.main_menu.onboarding_stage = OnboardingStage::SpotlightTour(next_idx);
            if next_surf != current_surface {
                actions.push(UiAction::SwitchTourSurface {
                    surface: String::from(if next_surf == TourSurface::Quick {
                        "quick"
                    } else {
                        "main"
                    }),
                });
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_tour_callout_contents(
    ui: &mut UiContext,
    step_badge: &str,
    gesture: Option<&str>,
    title: &str,
    body: &str,
    can_back: bool,
    is_last: bool,
    accent: Color,
    skip_clicked: &mut bool,
    back_clicked: &mut bool,
    next_clicked: &mut bool,
) {
    ui.row(|ui| {
        ui.txt(step_badge)
            .sz(crate::theme::fs(11.0))
            .bold()
            .fg(accent)
            .px(7.0)
            .py(2.5)
            .bg(crate::theme::tint_bg(accent, 34))
            .bd(1.0, border_subtle())
            .bevel_rounded(4.5, 1.1);

        if let Some(g) = gesture {
            ui.txt(g)
                .sz(crate::theme::fs(11.0))
                .bold()
                .fg(AMBER)
                .px(7.0)
                .py(2.5)
                .bg(crate::theme::tint_bg(AMBER, 34))
                .bd(1.0, tint_alpha(AMBER, 120))
                .bevel_rounded(4.5, 1.1);
        }
        ui.txt("").grow(1.0);
    })
    .align_center()
    .gap(6.0);

    ui.txt(title)
        .sz(crate::theme::fs(14.5))
        .bold()
        .fg(TEXT_PRIMARY)
        .wrap();

    ui.txt(body)
        .sz(crate::theme::fs(11.5))
        .fg(TEXT_MUTED)
        .wrap();

    if is_last {
        let note = crate::i18n::t("onboarding.offer.replay_note");
        ui.txt(note.as_ref())
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_DIM)
            .wrap();
    }

    ui.row(|ui| {
        if ui
            .tap_btn_with("mm_tour_skip", |ui| {
                let sk = crate::i18n::t("onboarding.offer.skip");
                ui.txt(sk.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_DIM);
            })
            .px(10.0)
            .py(7.0)
            .bg(Color::TRANSPARENT)
            .hover_bg(tile_idle_hover())
            .bevel_rounded(5.5, 1.2)
            .clicked()
        {
            *skip_clicked = true;
        }

        ui.txt("").grow(1.0);

        if can_back
            && ui
                .tap_btn_with("mm_tour_back", |ui| {
                    let b = crate::i18n::t("common.back");
                    ui.txt(b.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_MUTED);
                })
                .px(12.0)
                .py(7.0)
                .bg(card_inner_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
        {
            *back_clicked = true;
        }

        if ui
            .tap_btn_with("mm_tour_next", |ui| {
                let lbl = if is_last {
                    crate::i18n::t("common.finish")
                } else {
                    crate::i18n::t("common.next")
                };
                ui.txt(lbl.as_ref())
                    .sz(crate::theme::fs(11.5))
                    .bold()
                    .fg(TEXT_PRIMARY);
            })
            .px(18.0)
            .py(7.0)
            .bg(crate::theme::tint_bg(accent, 65))
            .hover_bg(crate::theme::tint_bg(accent, 98))
            .bd(1.5, border_subtle())
            .bevel_rounded(6.0, 1.3)
            .clicked()
        {
            *next_clicked = true;
        }
    })
    .align_center()
    .gap(6.0);
}
