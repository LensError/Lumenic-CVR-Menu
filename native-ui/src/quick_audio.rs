//! Quick Menu audio: the Home "Quick Audio" card and the full Audio tab (mixer + focus mode).

use crate::widgets::TapExt;
use lumenic::{Color, UiContext};

use crate::icons;
use crate::quick_menu::qm_header_icon_btn;
use crate::state::{
    AppState, UiAction, AUDIO_AVATAR, AUDIO_CHANNELS, AUDIO_DEFAULT_LEVELS, AUDIO_MASTER,
    AUDIO_PROP, AUDIO_VIDEO, AUDIO_VOICE, AUDIO_WORLD,
};
use crate::theme::{
    border_subtle, card_bg, card_inner_bg, push_click, tile_idle_bg, tile_idle_hover, tint_alpha,
    AMBER, EMERALD, RED, SHADOW_CARD, TEXT_MUTED, TEXT_PRIMARY,
};

/// UILib element id of CVR's built-in Audio root page.
pub const AUDIO_TAB_ID: &str = "CVRUI-QMUI-Audio-Audio";

struct Channel {
    idx: usize,
    id: &'static str,
    label_key: &'static str,
    setting: &'static str,
    icon: &'static str,
}

const CHANNELS: [Channel; AUDIO_CHANNELS] = [
    Channel {
        idx: AUDIO_MASTER,
        id: "qm_vol_master",
        label_key: "qm.vol_master",
        setting: "AudioMasterLevel",
        icon: icons::VOLUME,
    },
    Channel {
        idx: AUDIO_VOICE,
        id: "qm_vol_voice",
        label_key: "qm.vol_voice",
        setting: "AudioPlayerVoiceLevel",
        icon: icons::VOICE,
    },
    Channel {
        idx: AUDIO_AVATAR,
        id: "qm_vol_avatar",
        label_key: "qm.vol_avatar",
        setting: "AudioAvatarLevel",
        icon: icons::AVATAR,
    },
    Channel {
        idx: AUDIO_PROP,
        id: "qm_vol_prop",
        label_key: "qm.vol_prop",
        setting: "AudioPropLevel",
        icon: icons::CUBE,
    },
    Channel {
        idx: AUDIO_WORLD,
        id: "qm_vol_world",
        label_key: "qm.vol_world",
        setting: "AudioWorldSFXLevel",
        icon: icons::WORLD,
    },
    Channel {
        idx: AUDIO_VIDEO,
        id: "qm_vol_video",
        label_key: "qm.vol_video",
        setting: "AudioVideoPlayerLevel",
        icon: icons::VIDEO,
    },
];

/// Channels shown on the Home card, in order. Master and voices are the constant needs;
/// world covers music and ambience, video players cover shared screens.
const HOME_CHANNELS: [usize; 4] = [AUDIO_MASTER, AUDIO_VOICE, AUDIO_WORLD, AUDIO_VIDEO];
const PAGE_SOURCES: [usize; 5] = [AUDIO_VOICE, AUDIO_AVATAR, AUDIO_PROP, AUDIO_WORLD, AUDIO_VIDEO];

/// Pulls externally changed host values into the local slider shadows.
pub fn sync_sliders(state: &mut AppState) {
    let max = state.host.audio.max.max(100);
    for i in 0..AUDIO_CHANNELS {
        let host = state.host.audio.levels[i];
        if host != state.quick.audio_last_host[i] {
            state.quick.audio_last_host[i] = host;
            state.quick.audio_sliders[i] = host.clamp(0, max) as f32;
        }
    }
    let focus = (state.host.audio.focus_distance_dm, state.host.audio.focus_outside);
    if focus != state.quick.focus_last_host {
        state.quick.focus_last_host = focus;
        state.quick.focus_distance_slider = focus.0 as f32 / 10.0;
        state.quick.focus_outside_slider = focus.1 as f32;
    }
}

fn set_level(state: &mut AppState, actions: &mut Vec<UiAction>, ch: &Channel, next: i32) {
    state.quick.audio_sliders[ch.idx] = next as f32;
    state.quick.audio_last_host[ch.idx] = next;
    state.host.audio.levels[ch.idx] = next;
    actions.push(UiAction::SetAudioVolume {
        key: String::from(ch.setting),
        value: next,
    });
}

fn channel_row(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    ch: &Channel,
    accent: Color,
    roomy: bool,
) {
    let max = state.host.audio.max.max(100);
    let idx = ch.idx;
    let before = (state.quick.audio_sliders[idx].round() as i32).clamp(0, max);
    let muted = before == 0;
    // Above 100% is a boost: tint it so it never goes unnoticed.
    let bar = if muted {
        RED
    } else if before > 100 {
        AMBER
    } else {
        accent
    };
    let label = crate::i18n::t(ch.label_key);
    let value_text = if muted {
        crate::i18n::t("qm.vol_muted").into_owned()
    } else {
        format!("{before}%")
    };
    let btn = if roomy { 38.0 } else { 32.0 };
    let icon_sz = if roomy { 19.0 } else { 16.0 };

    ui.row(|ui| {
        let mute_btn = ui
            .tap_btn_with(&format!("{}_mute", ch.id), |ui| {
                icons::icon(ui, if muted { icons::VOLUME_OFF } else { ch.icon }, icon_sz)
                    .fg(if muted { RED } else { accent });
            })
            .w(btn)
            .h(btn)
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
            .bevel_rounded(6.0, 1.2);
        if mute_btn.clicked() {
            push_click(actions);
            let next = if muted {
                state.quick.audio_saved[idx].clamp(1, max)
            } else {
                state.quick.audio_saved[idx] = before.clamp(1, max);
                0
            };
            set_level(state, actions, ch, next);
        }

        ui.col(|ui| {
            if crate::widgets::styled_slider(
                ui,
                ch.id,
                label.as_ref(),
                &value_text,
                &mut state.quick.audio_sliders[idx],
                0.0..=(max as f32),
                bar,
                true,
                true,
            )
            .changed
            {
                let next = (state.quick.audio_sliders[idx].round() as i32).clamp(0, max);
                if next > 0 {
                    state.quick.audio_saved[idx] = next;
                }
                if next != before {
                    set_level(state, actions, ch, next);
                }
            }
        })
        .grow(1.0);
    })
    .align_center()
    .gap(if roomy { 10.0 } else { 7.0 });
}

/// Home tab card: the four channels people reach for most, plus focus and "all settings" shortcuts.
pub fn render_home_card(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    accent: Color,
) {
    ui.col(|ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::VOLUME, 15.0).fg(accent);
            ui.txt(crate::i18n::t("qm.quick_audio").as_ref())
                .sz(crate::theme::fs(12.5))
                .semibold()
                .fg(TEXT_PRIMARY)
                .grow(1.0);

            let focus_on = state.host.audio.focus_mode;
            let focus_tip = crate::i18n::t("qm.audio.focus");
            if qm_header_icon_btn(
                ui,
                state,
                "qm_audio_focus_quick",
                icons::FOCUS,
                focus_tip.as_ref(),
                focus_on,
                accent,
            ) {
                push_click(actions);
                toggle_bool(state, actions, "AudioFocusMode", !focus_on);
            }

            let open_tip = crate::i18n::t("qm.audio.open_page");
            if qm_header_icon_btn(
                ui,
                state,
                "qm_btn_audio_settings",
                icons::SLIDERS,
                open_tip.as_ref(),
                false,
                accent,
            ) {
                push_click(actions);
                state.quick.go_home_confirm = false;
                if state.quick.audio_tab_id.is_empty() {
                    state.main_menu.active_tab = String::from("settings");
                    state.main_menu.settings_tab = crate::settings_view::tab_index("audio");
                    actions.push(UiAction::OpenMainMenuPage {
                        page: String::from("settings"),
                    });
                } else {
                    actions.push(UiAction::UiLibSelectTab {
                        tab_id: state.quick.audio_tab_id.clone(),
                    });
                }
            }
        })
        .align_center()
        .gap(6.0);

        for idx in HOME_CHANNELS {
            channel_row(ui, state, actions, &CHANNELS[idx], accent, false);
        }
    })
    .p(11.0)
    .gap(5.0)
    .bg(card_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(10.9, 2.0)
    .shadow(14.0, SHADOW_CARD);
}

fn toggle_bool(state: &mut AppState, actions: &mut Vec<UiAction>, key: &str, value: bool) {
    match key {
        "AudioFocusMode" => state.host.audio.focus_mode = value,
        "AudioFocusContent" => state.host.audio.focus_content = value,
        "AudioPlayerVoiceAttenuationNormalization" => state.host.audio.voice_leveling = value,
        "AudioExperimentalDucking" => state.host.audio.ducking = value,
        _ => {}
    }
    actions.push(UiAction::CvrSetBool {
        key: String::from(key),
        value,
    });
}

fn toggle_row(
    ui: &mut UiContext,
    id: &str,
    icon: &str,
    label: &str,
    desc: &str,
    active: bool,
    accent: Color,
) -> bool {
    let chip = if active {
        crate::i18n::t("common.on")
    } else {
        crate::i18n::t("common.off")
    };
    ui.tap_btn_with(id, |ui| {
        ui.row(|ui| {
            icons::icon(ui, icon, 18.0).fg(if active { accent } else { TEXT_MUTED });
            ui.col(|ui| {
                ui.txt(label)
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis();
                ui.txt(desc)
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
            })
            .gap(1.5)
            .grow(1.0);
            ui.txt(chip.as_ref())
                .sz(crate::theme::fs(11.0))
                .bold()
                .fg(if active { EMERALD } else { TEXT_MUTED })
                .px(9.0)
                .py(4.0)
                .bg(if active {
                    tint_alpha(EMERALD, 42)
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
        .gap(10.0)
        .grow(1.0);
    })
    .w_frac(1.0)
    .px(11.0)
    .py(9.0)
    .bg(if active {
        tint_alpha(accent, 22)
    } else {
        card_inner_bg()
    })
    .hover_bg(tile_idle_hover())
    .bd(
        1.0,
        if active {
            tint_alpha(accent, 120)
        } else {
            border_subtle()
        },
    )
    .bevel_rounded(7.0, 1.4)
    .clicked()
}

fn card_header(ui: &mut UiContext, icon: &str, title: &str, accent: Color) {
    ui.row(|ui| {
        icons::icon(ui, icon, 16.0).fg(accent);
        ui.txt(title)
            .sz(crate::theme::fs(12.5))
            .semibold()
            .fg(TEXT_PRIMARY)
            .grow(1.0);
    })
    .align_center()
    .gap(7.0);
}

#[derive(Clone, Copy, PartialEq)]
enum CardFit {
    /// Full-width card at natural height.
    Wide,
    /// Equal-width card in a row, stretched to the row height.
    HalfTall,
    /// Equal-width card in a row at natural height.
    Half,
}

fn card_shell(ui: &mut UiContext, fit: CardFit, body: impl FnOnce(&mut UiContext)) {
    let card = ui
        .col(body)
        .p(12.0)
        .gap(8.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(10.0, 2.0);
    match fit {
        CardFit::Wide => card.w_frac(1.0),
        CardFit::HalfTall => card.grow(1.0).h_frac(1.0),
        CardFit::Half => card.grow(1.0),
    };
}

/// The Audio tab: one mixer with everything on screen, and focus mode with its two sliders.
pub fn render_audio_page(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    accent: Color,
) {
    // Large text no longer fits one screen: fall back to a scrolling column with natural heights.
    if state.host.font_scale > 1.2 {
        ui.scroll("qm_audio_scroll", |ui| {
            audio_body(ui, state, actions, accent, false);
        })
        .grow(1.0)
        .w_frac(1.0)
        .p(6.0)
        .gap(10.0)
        .no_scrollbar();
    } else {
        ui.col(|ui| {
            audio_body(ui, state, actions, accent, true);
        })
        .grow(1.0)
        .w_frac(1.0)
        .p(6.0)
        .gap(10.0);
    }
}

fn audio_body(
    ui: &mut UiContext,
    state: &mut AppState,
    actions: &mut Vec<UiAction>,
    accent: Color,
    fill: bool,
) {
    let half = if fill { CardFit::HalfTall } else { CardFit::Half };
    {
        ui.row(|ui| {
            icons::icon(ui, icons::VOLUME, 20.0).fg(accent);
            ui.txt(crate::i18n::t("qm.audio.title").as_ref())
                .sz(crate::theme::fs(15.0))
                .bold()
                .fg(TEXT_PRIMARY)
                .grow(1.0);

            let reset_tip = crate::i18n::t("qm.audio.reset");
            if qm_header_icon_btn(
                ui,
                state,
                "qm_audio_reset",
                icons::RESET,
                reset_tip.as_ref(),
                false,
                accent,
            ) {
                push_click(actions);
                let max = state.host.audio.max.max(100);
                for ch in &CHANNELS {
                    let next = AUDIO_DEFAULT_LEVELS[ch.idx].clamp(0, max);
                    state.quick.audio_saved[ch.idx] = next.max(1);
                    set_level(state, actions, ch, next);
                }
            }
        })
        .align_center()
        .gap(8.0)
        .px(4.0);

        // Mixer: every channel on one card, master first.
        card_shell(ui, CardFit::Wide, |ui| {
            channel_row(ui, state, actions, &CHANNELS[AUDIO_MASTER], accent, true);
            ui.col(|_| {}).w_frac(1.0).h(1.0).bg(border_subtle());
            for idx in PAGE_SOURCES {
                channel_row(ui, state, actions, &CHANNELS[idx], accent, true);
            }
        });

        let bottom = ui.row(|ui| {
            card_shell(ui, half, |ui| {
                card_header(
                    ui,
                    icons::FOCUS,
                    crate::i18n::t("qm.audio.focus").as_ref(),
                    accent,
                );
                let focus_on = state.host.audio.focus_mode;
                if toggle_row(
                    ui,
                    "qm_audio_focus_toggle",
                    icons::FOCUS,
                    crate::i18n::t("qm.audio.focus").as_ref(),
                    crate::i18n::t("qm.audio.focus_desc").as_ref(),
                    focus_on,
                    accent,
                ) {
                    push_click(actions);
                    toggle_bool(state, actions, "AudioFocusMode", !focus_on);
                }

                let dist_text = format!("{:.1} m", state.quick.focus_distance_slider);
                if crate::widgets::styled_slider(
                    ui,
                    "qm_audio_focus_distance",
                    crate::i18n::t("qm.audio.focus_distance").as_ref(),
                    &dist_text,
                    &mut state.quick.focus_distance_slider,
                    0.5..=10.0,
                    accent,
                    focus_on,
                    true,
                )
                .changed
                {
                    let dm = (state.quick.focus_distance_slider * 10.0).round() as i32;
                    if dm != state.host.audio.focus_distance_dm {
                        state.host.audio.focus_distance_dm = dm;
                        state.quick.focus_last_host.0 = dm;
                        actions.push(UiAction::CvrSetFloat {
                            key: String::from("AudioFocusDistance"),
                            value: dm as f32 / 10.0,
                        });
                    }
                }

                let out_text = format!("{}%", state.quick.focus_outside_slider.round() as i32);
                if crate::widgets::styled_slider(
                    ui,
                    "qm_audio_focus_outside",
                    crate::i18n::t("qm.audio.focus_outside").as_ref(),
                    &out_text,
                    &mut state.quick.focus_outside_slider,
                    0.0..=100.0,
                    accent,
                    focus_on,
                    true,
                )
                .changed
                {
                    let v = state.quick.focus_outside_slider.round() as i32;
                    if v != state.host.audio.focus_outside {
                        state.host.audio.focus_outside = v;
                        state.quick.focus_last_host.1 = v;
                        actions.push(UiAction::CvrSetInt {
                            key: String::from("AudioFocusOutsideVolume"),
                            value: v,
                        });
                    }
                }

                let content_on = state.host.audio.focus_content;
                if toggle_row(
                    ui,
                    "qm_audio_focus_content",
                    icons::AVATAR,
                    crate::i18n::t("qm.audio.focus_content").as_ref(),
                    crate::i18n::t("qm.audio.focus_content_desc").as_ref(),
                    content_on,
                    accent,
                ) {
                    push_click(actions);
                    toggle_bool(state, actions, "AudioFocusContent", !content_on);
                }
            });

            card_shell(ui, half, |ui| {
                card_header(
                    ui,
                    icons::VOICE,
                    crate::i18n::t("qm.audio.voices").as_ref(),
                    accent,
                );
                let live = !state.host.is_muted;
                if toggle_row(
                    ui,
                    "qm_audio_mic_toggle",
                    if live { icons::MIC } else { icons::MIC_OFF },
                    crate::i18n::t("qm.audio.mic").as_ref(),
                    crate::i18n::t(if live {
                        "qm.audio.mic_live"
                    } else {
                        "qm.audio.mic_muted"
                    })
                    .as_ref(),
                    live,
                    accent,
                ) {
                    push_click(actions);
                    actions.push(UiAction::ToggleMute);
                }
                let leveling = state.host.audio.voice_leveling;
                if toggle_row(
                    ui,
                    "qm_audio_voice_leveling",
                    icons::LEVELING,
                    crate::i18n::t("qm.audio.voice_leveling").as_ref(),
                    crate::i18n::t("qm.audio.voice_leveling_desc").as_ref(),
                    leveling,
                    accent,
                ) {
                    push_click(actions);
                    toggle_bool(
                        state,
                        actions,
                        "AudioPlayerVoiceAttenuationNormalization",
                        !leveling,
                    );
                }
                let ducking = state.host.audio.ducking;
                if toggle_row(
                    ui,
                    "qm_audio_ducking",
                    icons::DUCKING,
                    crate::i18n::t("qm.audio.ducking").as_ref(),
                    crate::i18n::t("qm.audio.ducking_desc").as_ref(),
                    ducking,
                    accent,
                ) {
                    push_click(actions);
                    toggle_bool(state, actions, "AudioExperimentalDucking", !ducking);
                }
            });
        })
        .w_frac(1.0)
        .gap(10.0);
        if fill {
            bottom.grow(1.0);
        }
    }
}
