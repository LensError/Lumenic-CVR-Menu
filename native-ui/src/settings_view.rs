use crate::theme::CardGlow;
use crate::widgets::TapExt;
use lumenic::{Color, TextAlign, UiContext};

use crate::icons;
use crate::state::{AppState, CvrSettingItem, UiAction};
use crate::theme::{
    push_click, tint_alpha, border_subtle, card_bg, card_inner_bg, EMERALD, SHADOW_CARD, TEXT_DIM,
    TEXT_MUTED, TEXT_PRIMARY, tile_idle_bg, tile_idle_hover,
};


/// (id, icon, label key, group header key). Order is the sidebar order; headers are drawn
/// whenever the group key changes. `settings_tab` indexes this flat list.
const SETTINGS_TABS: [(&str, &str, &str, &str); 13] = [
    ("lumenic", icons::BOLT, "settings.tab.lumenic", "settingsux.group.menu"),
    ("audio", icons::VOLUME, "settings.tab.audio", "settingsux.group.av"),
    ("graphics", icons::CAMERA, "settings.tab.graphics", "settingsux.group.av"),
    ("hud", icons::BELL, "settings.tab.hud", "settingsux.group.av"),
    ("general", icons::HOME, "settings.tab.general", "settingsux.group.game"),
    ("controls", icons::VR_HEADSET, "settings.tab.controls", "settingsux.group.game"),
    ("ik", icons::FBT, "settings.tab.ik", "settingsux.group.game"),
    ("interactions", icons::CURSOR, "settings.tab.interactions", "settingsux.group.game"),
    ("safety", icons::CHECK, "settings.tab.safety", "settingsux.group.content"),
    ("cache", icons::TRASH, "settings.tab.cache", "settingsux.group.content"),
    ("implementation", icons::PUZZLE, "settings.tab.implementation", "settingsux.group.advanced"),
    ("experimental", icons::TOOLBOX, "settings.tab.experimental", "settingsux.group.advanced"),
    ("about", icons::INFO, "settingsux.tab.about", "settingsux.group.about"),
];

const LM_GENERAL: usize = 0;
const LM_COLORS: usize = 1;
const LM_HUD: usize = 2;
const LM_QUICK: usize = 3;
const LM_UPDATES: usize = 4;

pub fn tab_index(cat_id: &str) -> usize {
    find_tab(cat_id).unwrap_or(0)
}

/// Sidebar entry ids in display order (used by the layout audit).
pub fn tab_ids() -> Vec<&'static str> {
    SETTINGS_TABS.iter().map(|t| t.0).collect()
}

fn find_tab(cat_id: &str) -> Option<usize> {
    SETTINGS_TABS
        .iter()
        .position(|(id, _, _, _)| id.eq_ignore_ascii_case(cat_id))
}

/// Opens a LumenicMenu section ("general", "colors", "hud", "quick", "updates") in Settings.
pub fn open_lumenic_section(state: &mut AppState, section: &str) {
    state.main_menu.settings_tab = tab_index("lumenic");
    state.main_menu.lumenic_sub_tab = match section {
        "colors" => LM_COLORS,
        "hud" => LM_HUD,
        "quick" => LM_QUICK,
        "updates" => LM_UPDATES,
        _ => LM_GENERAL,
    };
    clear_settings_query(state);
}

/// Search-result jump target. `sub` is the sub-tab of the destination page (LumenicMenu section,
/// safety filter kind, or About page).
struct Jump {
    tab: usize,
    sub: usize,
}

/// The header search field doubles as the Settings filter while the Settings tab is shown.
fn clear_settings_query(state: &mut AppState) {
    if state.main_menu.active_tab == "settings" {
        state.main_menu.search_input.set_text("");
    }
}

fn apply_jump(state: &mut AppState, j: Jump) {
    state.main_menu.settings_tab = j.tab;
    match SETTINGS_TABS[j.tab].0 {
        "lumenic" => state.main_menu.lumenic_sub_tab = j.sub,
        "safety" => state.main_menu.safety_sub_tab = j.sub,
        "about" => state.main_menu.legal_sub_tab = j.sub,
        _ => {}
    }
    clear_settings_query(state);
}

fn goto_btn(ui: &mut UiContext, id: &str, accent: Color) -> bool {
    let lbl = crate::i18n::t("settingsux.open");
    ui.tap_btn_with(id, |ui| {
        ui.row(|ui| {
            ui.txt(lbl.as_ref())
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(accent);
            icons::icon(ui, icons::CHEVRON_RIGHT, 13.0).fg(accent);
        })
        .align_center()
        .gap(3.0);
    })
    .px(10.0)
    .py(5.0)
    .min_h(crate::theme::hit())
    .bg(crate::theme::tint_bg(accent, 34))
    .hover_bg(crate::theme::tint_bg(accent, 64))
    .bd(1.0, border_subtle())
    .bevel_rounded(6.0, 1.3)
    .clicked()
}

fn search_crumb_row(ui: &mut UiContext, id: &str, crumb: &str, accent: Color) -> bool {
    let mut go = false;
    ui.row(|ui| {
        ui.txt(crumb)
            .sz(crate::theme::fs(12.5))
            .bold()
            .fg(accent)
            .ellipsis()
            .grow(1.0);
        go = goto_btn(ui, id, accent);
    })
    .align_center()
    .gap(8.0)
    .px(3.0);
    go
}

/// Section sub-tab row shared by LumenicMenu, Safety and About. Returns the clicked index.
fn section_tab_row(
    ui: &mut UiContext,
    id_prefix: &str,
    tabs: &[(&str, &str, Option<usize>)],
    active: usize,
    accent: Color,
) -> Option<usize> {
    let mut picked = None;
    let scrolls = crate::theme::font_scale() > 1.25;
    let row_body = |ui: &mut UiContext| {
        for (idx, (icon_p, lbl, cnt)) in tabs.iter().enumerate() {
            let is_active = active == idx;
            let btn_id = format!("{id_prefix}{idx}");
            if ui
                .tap_btn_with(&btn_id, |ui| {
                    ui.row(|ui| {
                        if !icon_p.is_empty() {
                            icons::icon(ui, icon_p, 14.0)
                                .fg(if is_active { accent } else { TEXT_MUTED });
                        }
                        ui.txt(lbl)
                            .sz(crate::theme::fs(12.0))
                            .semibold()
                            .fg(if is_active { TEXT_PRIMARY } else { TEXT_MUTED });
                        if let Some(c) = cnt {
                            ui.txt(&format!("{c}"))
                                .sz(crate::theme::fs(11.0))
                                .fg(if is_active { accent } else { TEXT_DIM });
                        }
                    })
                    .center()
                    .gap(7.0)
                    .grow(1.0);
                })
                .grow(if scrolls { 0.0 } else { 1.0 })
                .px(10.0)
                .py(8.0)
                .min_h(crate::theme::hit())
                .bg(if is_active {
                    crate::theme::tint_bg(accent, 48)
                } else {
                    card_inner_bg()
                })
                .hover_bg(tile_idle_hover())
                .bd(1.0, if is_active { tint_alpha(accent, 175) } else { border_subtle() })
                .bevel_rounded(7.0, 1.4)
                .clicked()
            {
                picked = Some(idx);
            }
        }
    };
    if scrolls {
        ui.hscroll(&format!("{id_prefix}scroll"), row_body)
            .align_center()
            .gap(8.0)
            .pb(2.0);
    } else {
        ui.row(row_body).align_center().gap(8.0).pb(2.0);
    }
    picked
}

/// LumenicMenu card: in search mode the title becomes a breadcrumb and an Open button jumps
/// to the owning LumenicMenu section.
#[allow(clippy::too_many_arguments)]
fn lm_card(
    ui: &mut UiContext,
    search: bool,
    jump: &mut Option<Jump>,
    page: usize,
    key: &str,
    title: &str,
    accent: Color,
    extra: impl FnOnce(&mut UiContext),
    body: impl FnOnce(&mut UiContext),
) {
    let shown = if search {
        format!("{} > {}", crate::i18n::t("settings.tab.lumenic"), title)
    } else {
        title.to_owned()
    };
    render_subcat_card(
        ui,
        &shown,
        None,
        accent,
        |ui| {
            extra(ui);
            if search && goto_btn(ui, &format!("mm_set_go_lm_{key}"), accent) {
                *jump = Some(Jump { tab: 0, sub: page });
            }
        },
        body,
    );
}

fn render_subcat_card(
    ui: &mut UiContext,
    title: &str,
    count: Option<usize>,
    accent: Color,
    header_extra: impl FnOnce(&mut UiContext),
    body: impl FnOnce(&mut UiContext),
) {
    ui.col(|ui| {
        if !title.is_empty() {
            ui.row(|ui| {
                ui.txt("")
                    .w(3.5)
                    .h(crate::theme::text_box(16.0))
                    .bg(accent)
                    .r(2.0);
                ui.txt(title)
                    .sz(crate::theme::fs(13.5))
                    .bold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis()
                    .grow(1.0);
                if let Some(c) = count {
                    ui.txt(&format!("{c}"))
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_DIM)
                        .px(6.0)
                        .py(2.0)
                        .bg(Color::rgba(10, 14, 22, 130))
                        .r(4.0);
                }
                header_extra(ui);
            })
            .align_center()
            .gap(8.0)
            .pb(2.0);
        }
        body(ui);
    })
    .w_frac(1.0)
    .p(10.0)
    .gap(7.0)
    .bg(Color::rgba(18, 22, 32, 145))
    .bd(1.0, border_subtle())
    .bevel_rounded(9.0, 1.5);
}

fn compact_toggle_cell(
    ui: &mut UiContext,
    id: &str,
    label: &str,
    active: bool,
) -> (bool, bool) {
    let resp = ui
        .tap_btn_with(id, |ui| {
            ui.row(|ui| {
                ui.txt(label)
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .ellipsis()
                    .grow(1.0);
                let toggle_lbl = if active {
                    crate::i18n::t("common.on")
                } else {
                    crate::i18n::t("common.off")
                };
                ui.txt(toggle_lbl.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .bold()
                    .align(TextAlign::Center)
                    .fg(if active { EMERALD } else { TEXT_MUTED })
                    .w(crate::theme::text_box(46.0))
                    .py(3.0)
                    .bg(if active {
                        crate::theme::tint_bg(EMERALD, 45)
                    } else {
                        tile_idle_bg()
                    })
                    .bd(
                        1.0,
                        if active {
                            tint_alpha(EMERALD, 190)
                        } else {
                            border_subtle()
                        },
                    )
                    .r(5.0);
            })
            .align_center()
            .gap(6.0)
            .grow(1.0);
        })
        .grow(1.0)
        .px(8.0)
        .py(5.0)
        .min_h(crate::theme::hit())
        .bg(card_inner_bg())
        .hover_bg(tile_idle_hover())
        .bd(1.0, border_subtle())
        .bevel_rounded(6.0, 1.3);
    (resp.clicked(), resp.hovered())
}

fn render_cvr_item(
    ui: &mut UiContext,
    state: &mut AppState,
    item: &CvrSettingItem,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let is_hovered;
    match item.kind.as_str() {
        "bool" => {
            let (clicked, hov) = compact_toggle_cell(
                ui,
                &format!("mm_sb_{}", item.key),
                &item.label,
                item.bool_val,
            );
            is_hovered = hov;
            if clicked {
                push_click(actions);
                actions.push(UiAction::CvrSetBool {
                    key: item.key.clone(),
                    value: !item.bool_val,
                });
            }
        }
        "int_slider" => {
            let min_v = item.min_val;
            let max_v = item.max_val.max(min_v + 1);
            let host_val = item.int_val.clamp(min_v, max_v);
            let (cur_f, last_host) = state
                .main_menu
                .settings_sliders
                .entry(item.key.clone())
                .or_insert((host_val as f32, host_val));
            if *last_host != host_val {
                *cur_f = host_val as f32;
                *last_host = host_val;
            }
            let mut v = *cur_f;
            let val_txt = if item.unit.is_empty() {
                format!("{}", v.round() as i32)
            } else {
                format!("{} {}", v.round() as i32, item.unit)
            };
            let res = crate::widgets::styled_slider(
                ui,
                &item.key,
                &item.label,
                &val_txt,
                &mut v,
                (min_v as f32)..=(max_v as f32),
                accent,
                true,
                false,
            );
            if res.changed {
                let next_i = (v.round() as i32).clamp(min_v, max_v);
                *cur_f = next_i as f32;
                if next_i != *last_host {
                    *last_host = next_i;
                    actions.push(UiAction::CvrSetInt {
                        key: item.key.clone(),
                        value: next_i,
                    });
                }
            }
            is_hovered = res.hovered;
        }
        "float_slider" => {
            let min_v = item.float_min;
            let max_v = if item.float_max > min_v {
                item.float_max
            } else {
                min_v + 1.0
            };
            let span = max_v - min_v;
            let host_val = item.float_val.clamp(min_v, max_v);
            let (cur_f, last_host) = state
                .main_menu
                .settings_float_sliders
                .entry(item.key.clone())
                .or_insert((host_val, host_val));
            if (*last_host - host_val).abs() > 0.0005 {
                *cur_f = host_val;
                *last_host = host_val;
            }
            let mut v = *cur_f;
            let num_txt = if span >= 20.0 {
                format!("{}", v.round() as i32)
            } else if span >= 4.0 {
                format!("{v:.1}")
            } else {
                format!("{v:.2}")
            };
            let val_txt = if item.unit.is_empty() {
                num_txt
            } else {
                format!("{num_txt} {}", item.unit)
            };
            let res = crate::widgets::styled_slider(
                ui,
                &item.key,
                &item.label,
                &val_txt,
                &mut v,
                min_v..=max_v,
                accent,
                true,
                false,
            );
            if res.changed {
                let snapped = if span >= 20.0 {
                    v.round()
                } else if span >= 4.0 {
                    (v * 10.0).round() / 10.0
                } else {
                    (v * 100.0).round() / 100.0
                }
                .clamp(min_v, max_v);
                *cur_f = snapped;
                if (snapped - *last_host).abs() > 0.0005 {
                    *last_host = snapped;
                    actions.push(UiAction::CvrSetFloat {
                        key: item.key.clone(),
                        value: snapped,
                    });
                }
            }
            is_hovered = res.hovered;
        }
        "int_choice" | "str_choice" => {
            let is_int = item.kind == "int_choice";
            let total_label_chars: usize = item.choice_labels.iter().map(|s| s.len()).sum();
            let use_dropdown = item.choice_vals.len() <= 1
                || item.choice_vals.len() > 3
                || total_label_chars > 30;
            let mut resp = ui
                .col(|ui| {
                    ui.txt(&item.label)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis();
                    if use_dropdown {
                        let cur_label = item
                            .choice_vals
                            .iter()
                            .zip(item.choice_labels.iter())
                            .find(|(v, _)| *v == &item.str_val)
                            .map(|(_, l)| l.as_str())
                            .or_else(|| item.choice_labels.first().map(|s| s.as_str()))
                            .unwrap_or("Select...");
                        if ui
                            .tap_btn_with(&format!("mm_dd_{}", item.key), |ui| {
                                ui.row(|ui| {
                                    ui.txt(cur_label)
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
                            }).min_h(crate::theme::hit())
                            .w_frac(1.0)
                            .px(9.0)
                            .py(5.0)
                            .bg(tile_idle_bg())
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(5.0, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            let mut options = Vec::with_capacity(item.choice_vals.len());
                            for (val, lbl) in item.choice_vals.iter().zip(item.choice_labels.iter()) {
                                let act = if is_int {
                                    if let Ok(parsed) = val.parse::<i32>() {
                                        UiAction::CvrSetInt {
                                            key: item.key.clone(),
                                            value: parsed,
                                        }
                                    } else {
                                        UiAction::CvrSetString {
                                            key: item.key.clone(),
                                            value: val.clone(),
                                        }
                                    }
                                } else {
                                    UiAction::CvrSetString {
                                        key: item.key.clone(),
                                        value: val.clone(),
                                    }
                                };
                                options.push(crate::state::DropdownOption {
                                    label: lbl.clone(),
                                    action: act,
                                    selected: item.str_val == *val,
                                });
                            }
                            state.main_menu.active_dropdown = Some(crate::state::ActiveDropdown {
                                title: item.label.clone(),
                                options,
                            });
                        }
                    } else {
                        ui.row(|ui| {
                            for (idx, (val, lbl)) in item
                                .choice_vals
                                .iter()
                                .zip(item.choice_labels.iter())
                                .enumerate()
                            {
                                let active = item.str_val == *val;
                                if ui
                                    .tap_btn_with(&format!("mm_sc_{}_{idx}", item.key), |ui| {
                                        ui.txt(lbl)
                                            .sz(crate::theme::fs(11.0))
                                            .semibold()
                                            .align(TextAlign::Center)
                                            .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                            .grow(1.0);
                                    }).min_h(crate::theme::hit())
                                    .grow(1.0)
                                    .py(3.5)
                                    .bg(if active {
                                        crate::theme::tint_bg(accent, 52)
                                    } else {
                                        tile_idle_bg()
                                    })
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                                    .bevel_rounded(4.5, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    if is_int {
                                        if let Ok(parsed) = val.parse::<i32>() {
                                            actions.push(UiAction::CvrSetInt {
                                                key: item.key.clone(),
                                                value: parsed,
                                            });
                                        }
                                    } else {
                                        actions.push(UiAction::CvrSetString {
                                            key: item.key.clone(),
                                            value: val.clone(),
                                        });
                                    }
                                }
                            }
                        })
                        .gap(4.0);
                    }
                })
                .grow(1.0)
                .px(8.0)
                .py(5.0)
                .gap(4.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            is_hovered = resp.hovered();
        }
        "int_step" => {
            let step = if item.int_val.abs() >= 1000 {
                100
            } else if item.int_val.abs() >= 100 {
                10
            } else {
                1
            };
            let mut resp = ui
                .row(|ui| {
                    ui.txt(&item.label)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis()
                        .grow(1.0);
                    if ui
                        .tap_btn_with(&format!("mm_sm_{}", item.key), |ui| {
                            ui.txt("-").sz(crate::theme::fs(11.0)).bold().fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .w(24.0)
                        .py(3.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(4.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::CvrSetInt {
                            key: item.key.clone(),
                            value: item.int_val - step,
                        });
                    }
                    ui.txt(&format!("{}", item.int_val))
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(accent)
                        .min_w(38.0);
                    if ui
                        .tap_btn_with(&format!("mm_sp_{}", item.key), |ui| {
                            ui.txt("+").sz(crate::theme::fs(11.0)).bold().fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .w(24.0)
                        .py(3.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(4.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::CvrSetInt {
                            key: item.key.clone(),
                            value: item.int_val + step,
                        });
                    }
                })
                .align_center()
                .grow(1.0)
                .px(8.0)
                .py(5.0)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            is_hovered = resp.hovered();
        }
        "float_step" => {
            let step = if item.float_val.abs() <= 2.0 {
                0.05
            } else if item.float_val.abs() <= 10.0 {
                0.1
            } else {
                1.0
            };
            let mut resp = ui
                .row(|ui| {
                    ui.txt(&item.label)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .ellipsis()
                        .grow(1.0);
                    if ui
                        .tap_btn_with(&format!("mm_fm_{}", item.key), |ui| {
                            ui.txt("-").sz(crate::theme::fs(11.0)).bold().fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .w(24.0)
                        .py(3.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(4.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        let next = ((item.float_val - step) * 100.0).round() / 100.0;
                        actions.push(UiAction::CvrSetFloat {
                            key: item.key.clone(),
                            value: next,
                        });
                    }
                    ui.txt(&format!("{:.2}", item.float_val))
                        .sz(crate::theme::fs(11.0))
                        .bold()
                        .align(TextAlign::Center)
                        .fg(accent)
                        .min_w(42.0);
                    if ui
                        .tap_btn_with(&format!("mm_fp_{}", item.key), |ui| {
                            ui.txt("+").sz(crate::theme::fs(11.0)).bold().fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .w(24.0)
                        .py(3.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(4.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        let next = ((item.float_val + step) * 100.0).round() / 100.0;
                        actions.push(UiAction::CvrSetFloat {
                            key: item.key.clone(),
                            value: next,
                        });
                    }
                })
                .align_center()
                .grow(1.0)
                .px(8.0)
                .py(5.0)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            is_hovered = resp.hovered();
        }
        _ => {
            let mut resp = ui
                .row(|ui| {
                    ui.txt(&item.label)
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY)
                        .wrap();
                    let val_txt = if item.str_val.is_empty() {
                        "-"
                    } else {
                        &item.str_val
                    };
                    ui.txt(val_txt)
                        .sz(crate::theme::fs(11.0))
                        .fg(TEXT_MUTED)
                        .align(TextAlign::Right)
                        .wrap()
                        .grow(1.0);
                })
                .align_center()
                .grow(1.0)
                .px(8.0)
                .py(5.0)
                .gap(6.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            is_hovered = resp.hovered();
        }
    }

    if is_hovered && !item.tooltip.is_empty() {
        state.main_menu.hovered_tooltip = item.tooltip.clone();
    }
}

fn render_cvr_bucket(
    ui: &mut UiContext,
    state: &mut AppState,
    bucket: &[usize],
    title: &str,
    crumb_jump: Option<(String, Jump)>,
    jump_out: &mut Option<Jump>,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let (go_id, go_target) = match crumb_jump {
        Some((id, j)) => (Some(id), Some(j)),
        None => (None, None),
    };
    render_subcat_card(
        ui,
        title,
        Some(bucket.len()),
        accent,
        |ui| {
            if let (Some(id), Some(j)) = (go_id.as_deref(), go_target) {
                if goto_btn(ui, id, accent) {
                    *jump_out = Some(j);
                }
            }
        },
        |ui| {
            for pair in bucket.chunks(2) {
                ui.row(|ui| {
                    let first = state.host.cvr_settings.items[pair[0]].clone();
                    render_cvr_item(ui, state, &first, accent, actions);
                    if pair.len() > 1 {
                        let second = state.host.cvr_settings.items[pair[1]].clone();
                        render_cvr_item(ui, state, &second, accent, actions);
                    } else {
                        ui.col(|_| {}).grow(1.0);
                    }
                })
                .align_center()
                .gap(7.0);
            }
        },
    );
}

fn search_matches_static(q: &str, words: &str, extra: &[&str]) -> bool {
    words.contains(q) || extra.iter().any(|w| q.contains(w))
}

/// Renders the Settings page: grouped sidebar, section tabs, and cross-category results for the
/// header search filter, each with a breadcrumb and an Open button that jumps to the owning page.
pub fn render_settings_page(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let q = crate::main_menu::page_filter_query(state);
    let nav_before = (
        state.main_menu.settings_tab,
        state.main_menu.lumenic_sub_tab,
        state.main_menu.safety_sub_tab,
        state.main_menu.legal_sub_tab,
    );

    ui.col(|ui| {
        ui.row(|ui| {
            ui.col(|ui| {
                let mut counts = [0usize; SETTINGS_TABS.len()];
                for it in &state.host.cvr_settings.items {
                    if let Some(i) = find_tab(&it.category) {
                        counts[i] += 1;
                    }
                }
                let mut picked: Option<usize> = None;
                ui.scroll("mm_set_tabs_scroll", |ui| {
                    let mut prev_group = "";
                    for (idx, (_, icon_p, lbl, group)) in SETTINGS_TABS.iter().enumerate() {
                        if *group != prev_group {
                            prev_group = group;
                            let g_lbl = crate::i18n::t(group);
                            ui.txt(g_lbl.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_MUTED)
                                .ellipsis()
                                .px(6.0)
                                .pt(if idx == 0 { 0.0 } else { 5.0 });
                        }
                        let active = q.is_empty() && state.main_menu.settings_tab == idx;
                        let count = counts[idx];
                        if ui
                            .tap_btn_with(&format!("mm_set_tab_{idx}"), |ui| {
                                ui.row(|ui| {
                                    icons::icon(ui, icon_p, 14.0)
                                        .fg(if active { accent } else { TEXT_MUTED });
                                    let tab_lbl = crate::i18n::t(lbl);
                                    ui.txt(tab_lbl.as_ref())
                                        .sz(crate::theme::fs(12.0))
                                        .semibold()
                                        .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                        .ellipsis()
                                        .grow(1.0);
                                    if count > 0 {
                                        ui.txt(&format!("{count}"))
                                            .sz(crate::theme::fs(11.0))
                                            .fg(if active { accent } else { TEXT_DIM });
                                    }
                                })
                                .align_center()
                                .gap(7.0)
                                .grow(1.0);
                            })
                            .px(9.0)
                            .py(4.0)
                            .min_h(crate::theme::hit())
                            .bg(if active {
                                crate::theme::tint_bg(accent, 48)
                            } else {
                                card_inner_bg()
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                            .bevel_rounded(6.0, 1.3)
                            .clicked()
                        {
                            picked = Some(idx);
                        }
                    }
                })
                .grow(1.0)
                .pr(10.0)
                .gap(3.0);
                if let Some(idx) = picked {
                    push_click(actions);
                    state.main_menu.settings_tab = idx;
                    clear_settings_query(state);
                }
            })
            .w(crate::theme::text_box(214.0).min(290.0))
            .h_frac(1.0)
            .p(8.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();

            let tab_now = state
                .main_menu
                .settings_tab
                .min(SETTINGS_TABS.len() - 1);
            let active_cat = SETTINGS_TABS[tab_now].0;

            ui.col(|ui| {
                let mut jump: Option<Jump> = None;
                if q.is_empty() && active_cat == "lumenic" {
                    let l_gen = crate::i18n::t("settings.lumenic.subtab.general");
                    let l_col = crate::i18n::t("settingsux.lm.colors");
                    let l_hud = crate::i18n::t("settings.lumenic.subtab.hud");
                    let l_qm = crate::i18n::t("settingsux.lm.quick");
                    let l_upd = crate::i18n::t("settingsux.lm.updates");
                    let tabs = [
                        (icons::SETTINGS, l_gen.as_ref(), None),
                        (icons::STAR, l_col.as_ref(), None),
                        (icons::BELL, l_hud.as_ref(), None),
                        (icons::APPS, l_qm.as_ref(), None),
                        (icons::RELOAD, l_upd.as_ref(), None),
                    ];
                    if let Some(i) = section_tab_row(
                        ui,
                        "mm_set_lumenic_sub_",
                        &tabs,
                        state.main_menu.lumenic_sub_tab,
                        accent,
                    ) {
                        push_click(actions);
                        state.main_menu.lumenic_sub_tab = i;
                    }
                } else if q.is_empty() && active_cat == "safety" {
                    let (mut av_count, mut prop_count) = (0usize, 0usize);
                    for it in &state.host.cvr_settings.items {
                        if it.category.eq_ignore_ascii_case("safety") {
                            if it.sub_tab == "props" {
                                prop_count += 1;
                            } else {
                                av_count += 1;
                            }
                        }
                    }
                    let l_av = crate::i18n::t("settingsux.safety.avatar");
                    let l_pr = crate::i18n::t("settingsux.safety.props");
                    let tabs = [
                        (icons::AVATAR, l_av.as_ref(), Some(av_count)),
                        (icons::CUBE, l_pr.as_ref(), Some(prop_count)),
                    ];
                    if let Some(i) = section_tab_row(
                        ui,
                        "mm_set_safety_sub_",
                        &tabs,
                        state.main_menu.safety_sub_tab,
                        accent,
                    ) {
                        push_click(actions);
                        state.main_menu.safety_sub_tab = i;
                    }
                } else if q.is_empty() && active_cat == "about" {
                    render_about_tabs(ui, state, accent, actions);
                }

                let body_scroll_rect = ui.scroll("mm_set_body_scroll", |ui| {
                    if q.is_empty() {
                        match active_cat {
                            "lumenic" => match state.main_menu.lumenic_sub_tab {
                                LM_COLORS => render_player_colors_section(ui, state, accent, actions),
                                LM_UPDATES => render_updates_section(ui, state, accent, actions),
                                sub => {
                                    render_lumenic_settings(
                                        ui, state, "", Some(sub), accent, actions, &mut jump,
                                    );
                                }
                            },
                            "about" => {
                                if state.main_menu.legal_sub_tab == 0 {
                                    render_support_section(ui, state, accent, actions);
                                } else {
                                    render_legal_section(ui, state, accent, actions);
                                }
                            }
                            cat => {
                                let want_props = state.main_menu.safety_sub_tab == 1;
                                let mut bucket: Vec<usize> = Vec::new();
                                let mut cur_group: Option<usize> = None;
                                for i in 0..state.host.cvr_settings.items.len() {
                                    let it = &state.host.cvr_settings.items[i];
                                    if !it.category.eq_ignore_ascii_case(cat) {
                                        continue;
                                    }
                                    if cat == "safety" && (it.sub_tab == "props") != want_props {
                                        continue;
                                    }
                                    let new_group = match cur_group {
                                        Some(prev) => {
                                            state.host.cvr_settings.items[prev].group != it.group
                                        }
                                        None => false,
                                    };
                                    if new_group {
                                        let title = bucket_title(state, &bucket);
                                        render_cvr_bucket(
                                            ui, state, &bucket, &title, None, &mut jump, accent,
                                            actions,
                                        );
                                        bucket.clear();
                                    }
                                    cur_group = Some(i);
                                    bucket.push(i);
                                }
                                if bucket.is_empty() {
                                    render_settings_empty(ui, state, false, accent, actions);
                                } else {
                                    let title = bucket_title(state, &bucket);
                                    render_cvr_bucket(
                                        ui, state, &bucket, &title, None, &mut jump, accent,
                                        actions,
                                    );
                                }
                            }
                        }
                    } else {
                        render_search_results(ui, state, &q, accent, actions, &mut jump);
                    }
                })
                .grow(1.0)
                .gap(9.0)
                .prev_rect();

                crate::widgets::scroll_to_top_overlay(
                    ui,
                    "mm_set_body_scroll",
                    "mm_set_body_top",
                    body_scroll_rect,
                    accent,
                    actions,
                );

                if let Some(j) = jump {
                    push_click(actions);
                    apply_jump(state, j);
                }
            })
            .grow(1.0)
            .h_frac(1.0)
            .p(9.0)
            .bg(card_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(10.5, 2.0)
            .shadow(14.0, SHADOW_CARD).card_glow();
        })
        .w_frac(1.0)
        .grow(1.0)
        .gap(9.0);

        let nav_after = (
            state.main_menu.settings_tab,
            state.main_menu.lumenic_sub_tab,
            state.main_menu.safety_sub_tab,
            state.main_menu.legal_sub_tab,
        );
        if nav_after != nav_before {
            ui.scroll_to("mm_set_body_scroll", 0.0);
        }
    })
    .w_frac(1.0)
    .grow(1.0)
    .gap(9.0);
}

fn bucket_title(state: &AppState, bucket: &[usize]) -> String {
    let group = bucket
        .first()
        .map(|&i| state.host.cvr_settings.items[i].group.as_str())
        .unwrap_or("");
    if group.is_empty() {
        crate::i18n::t("settings.tab.general").into_owned()
    } else {
        group.to_owned()
    }
}

fn render_settings_empty(
    ui: &mut UiContext,
    state: &mut AppState,
    searching: bool,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let (title, body) = if searching {
        (
            crate::i18n::t("settingsux.empty.title"),
            crate::i18n::t("settingsux.empty.search"),
        )
    } else {
        (
            crate::i18n::t("settingsux.empty.category"),
            std::borrow::Cow::Borrowed(""),
        )
    };
    let clear = crate::i18n::t("settingsux.empty.clear");
    if crate::widgets::empty_state(
        ui,
        icons::SEARCH,
        title.as_ref(),
        body.as_ref(),
        if searching {
            Some(("mm_set_empty_clr", clear.as_ref()))
        } else {
            None
        },
        accent,
        actions,
    ) {
        clear_settings_query(state);
    }
}

fn render_about_tabs(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let l_sup = crate::i18n::t("settingsux.about.support");
    let mut tabs: [(&str, &str, Option<usize>); 5] = [(icons::MAIL, l_sup.as_ref(), None); 5];
    for (i, (_, lbl, _)) in LEGAL_TABS.iter().enumerate() {
        tabs[i + 1] = (if i == 0 { icons::SHIELD } else { "" }, lbl, None);
    }
    let cur = state.main_menu.legal_sub_tab.min(LEGAL_TABS.len());
    if let Some(i) = section_tab_row(ui, "mm_set_legal_sub_", &tabs, cur, accent) {
        push_click(actions);
        state.main_menu.legal_sub_tab = i;
    }
    if cur > 0 {
        let (active_id, _, active_url) = LEGAL_TABS[cur - 1];
        ui.row(|ui| {
            ui.txt("docs.chilloutvr.net")
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_DIM)
                .grow(1.0);
            if ui
                .tap_btn_with("mm_set_legal_refresh", |ui| {
                    icons::icon(ui, icons::RELOAD, 13.5).fg(TEXT_PRIMARY);
                })
                .min_w(crate::theme::hit())
                .center()
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::FetchLegalDoc {
                    doc_id: String::from(active_id),
                    force: true,
                });
            }
            if ui
                .tap_btn_with("mm_set_legal_browser", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::WORLD, 13.0).fg(accent);
                        ui.txt("Browser")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(5.0);
                })
                .px(10.0)
                .py(7.5)
                .min_h(crate::theme::hit())
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenExternalUrl {
                    url: String::from(active_url),
                });
            }
        })
        .align_center()
        .gap(6.0);
    }
}

fn render_search_results(
    ui: &mut UiContext,
    state: &mut AppState,
    q: &str,
    accent: Color,
    actions: &mut Vec<UiAction>,
    jump: &mut Option<Jump>,
) {
    let mut hits = render_lumenic_settings(ui, state, q, None, accent, actions, jump);
    let lm_root = crate::i18n::t("settings.tab.lumenic");

    if search_matches_static(
        q,
        "player colors colorize menu primary secondary emission preset swatch",
        &["color", "colour", "theme"],
    ) {
        hits += 1;
        let crumb = format!("{lm_root} > {}", crate::i18n::t("settingsux.lm.colors"));
        if search_crumb_row(ui, "mm_set_go_colors", &crumb, accent) {
            *jump = Some(Jump { tab: 0, sub: LM_COLORS });
        }
        render_player_colors_section(ui, state, accent, actions);
    }
    if search_matches_static(
        q,
        "about lumenicmenu update version github issues discord whats new changelog",
        &["update", "about", "lumenic", "changelog", "version"],
    ) {
        hits += 1;
        let crumb = format!("{lm_root} > {}", crate::i18n::t("settingsux.lm.updates"));
        if search_crumb_row(ui, "mm_set_go_updates", &crumb, accent) {
            *jump = Some(Jump { tab: 0, sub: LM_UPDATES });
        }
        render_updates_section(ui, state, accent, actions);
    }
    let about_tab = find_tab("about").unwrap_or(0);
    let about_root = crate::i18n::t("settingsux.tab.about");
    if search_matches_static(
        q,
        "support help discord github patreon twitter logs bread bug issue",
        &["support", "bread", "logs", "help"],
    ) {
        hits += 1;
        let crumb = format!("{about_root} > {}", crate::i18n::t("settingsux.about.support"));
        if search_crumb_row(ui, "mm_set_go_support", &crumb, accent) {
            *jump = Some(Jump { tab: about_tab, sub: 0 });
        }
        render_support_section(ui, state, accent, actions);
    }
    if search_matches_static(
        q,
        "legal terms of service tos privacy policy behaviour content guidelines",
        &["legal", "privacy", "terms", "tos", "guideline"],
    ) {
        hits += 1;
        let crumb = format!("{about_root} > Legal");
        if search_crumb_row(ui, "mm_set_go_legal", &crumb, accent) {
            *jump = Some(Jump { tab: about_tab, sub: 1 });
        }
    }

    // Game settings: walk the sidebar order so each category's cards stay together.
    let mut bucket: Vec<usize> = Vec::new();
    for (tab_idx, (cat, _, lbl_key, _)) in SETTINGS_TABS.iter().enumerate() {
        let cat_lbl = crate::i18n::t(lbl_key);
        let cat_match = contains_ci(cat, q) || contains_ci(cat_lbl.as_ref(), q);
        for i in 0..state.host.cvr_settings.items.len() {
            let it = &state.host.cvr_settings.items[i];
            if !it.category.eq_ignore_ascii_case(cat) {
                continue;
            }
            if !(cat_match
                || contains_ci(&it.label, q)
                || contains_ci(&it.key, q)
                || contains_ci(&it.group, q))
            {
                continue;
            }
            if let Some(&prev) = bucket.last() {
                let p = &state.host.cvr_settings.items[prev];
                if p.group != it.group || p.sub_tab != it.sub_tab {
                    hits += flush_search_bucket(
                        ui, state, &mut bucket, tab_idx, cat_lbl.as_ref(), jump, accent, actions,
                    );
                }
            }
            bucket.push(i);
        }
        hits += flush_search_bucket(
            ui, state, &mut bucket, tab_idx, cat_lbl.as_ref(), jump, accent, actions,
        );
    }

    if hits == 0 {
        render_settings_empty(ui, state, true, accent, actions);
    }
}

/// ASCII case-insensitive substring test; `needle_lc` must already be lowercase.
fn contains_ci(hay: &str, needle_lc: &str) -> bool {
    let n = needle_lc.as_bytes();
    n.is_empty()
        || hay
            .as_bytes()
            .windows(n.len())
            .any(|w| w.eq_ignore_ascii_case(n))
}

#[allow(clippy::too_many_arguments)]
fn flush_search_bucket(
    ui: &mut UiContext,
    state: &mut AppState,
    bucket: &mut Vec<usize>,
    tab_idx: usize,
    cat_lbl: &str,
    jump: &mut Option<Jump>,
    accent: Color,
    actions: &mut Vec<UiAction>,
) -> usize {
    let Some(&first_idx) = bucket.first() else {
        return 0;
    };
    let first = &state.host.cvr_settings.items[first_idx];
    let title = if first.group.is_empty() {
        cat_lbl.to_owned()
    } else {
        format!("{cat_lbl} > {}", first.group)
    };
    let sub = usize::from(SETTINGS_TABS[tab_idx].0 == "safety" && first.sub_tab == "props");
    let count = bucket.len();
    render_cvr_bucket(
        ui,
        state,
        bucket,
        &title,
        Some((format!("mm_set_go_cvr_{first_idx}"), Jump { tab: tab_idx, sub })),
        jump,
        accent,
        actions,
    );
    bucket.clear();
    count
}

fn render_lumenic_settings(
    ui: &mut UiContext,
    state: &mut AppState,
    q: &str,
    sub_tab: Option<usize>,
    accent: Color,
    actions: &mut Vec<UiAction>,
    jump: &mut Option<Jump>,
) -> usize {
    let mut hits = 0usize;
    let search = sub_tab.is_none();
    let in_general = search || sub_tab == Some(LM_GENERAL);
    let in_hud = search || sub_tab == Some(LM_HUD);
    let in_quick = search || sub_tab == Some(LM_QUICK);
    let m = |lbl: &str, extra: &str| {
        q.is_empty()
            || lbl.to_ascii_lowercase().contains(q)
            || extra.to_ascii_lowercase().contains(q)
            || "lumenicmenu".contains(q)
    };

    // --- APPEARANCE & TYPOGRAPHY ---
    let show_text_size = in_general && m("Text Size", "font text size typography scale readability");
    let show_panel_opacity = in_general && m("Panel Opacity", "panel opacity transparency glass alpha");
    let show_cursor_glow = in_general && m("Cursor Glow", "cursor glow background shader hex");
    if show_text_size || show_panel_opacity || show_cursor_glow {
        let app_title = crate::i18n::t("settings.lumenic.appearance");
        lm_card(ui, search, jump, LM_GENERAL, "appearance", app_title.as_ref(), accent, |_| {}, |ui| {
        if show_text_size {
        hits += 1;
        let cur_pct = (state.host.font_scale.clamp(0.5, 2.5) * 100.0).round() as i32;
        ui.row(|ui| {
            let ts_lbl = crate::i18n::t("settings.lumenic.text_size");
            ui.txt(ts_lbl.as_ref())
                .sz(crate::theme::fs(11.0))
                .semibold()
                .fg(crate::theme::text_primary())
                .min_w(130.0);
            for (pct, lbl) in [(80, "80%"), (100, "100%"), (120, "120%"), (140, "140%")] {
                let active = (cur_pct - pct).abs() <= 2;
                if ui
                    .tap_btn_with(&format!("mm_set_ts_{pct}"), |ui| {
                        ui.txt(lbl)
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                            .grow(1.0);
                    }).min_h(crate::theme::hit())
                    .grow(1.0)
                    .py(5.0)
                    .bg(if active {
                        crate::theme::tint_bg(accent, 52)
                    } else {
                        tile_idle_bg()
                    })
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                    .bevel_rounded(5.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    actions.push(UiAction::SetFontScale {
                        scale: pct as f32 / 100.0,
                    });
                }
            }
        })
        .align_center()
        .px(8.0)
        .py(6.0)
        .gap(6.0)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(6.0, 1.3);
        }

        if show_panel_opacity {
            hits += 1;
            let op_pct = (state.host.panel_opacity.clamp(0.5, 1.0) * 100.0).round() as i32;
            let slot = state
                .main_menu
                .settings_sliders
                .entry(String::from("lm_panel_opacity"))
                .or_insert((op_pct as f32, op_pct));
            if slot.1 != op_pct {
                slot.0 = op_pct as f32;
                slot.1 = op_pct;
            }
            let (cur_f, last_i) = (&mut slot.0, &mut slot.1);
            let mut emit_opacity: Option<f32> = None;
            let mut row_resp = ui
                .col(|ui| {
                    let po_lbl = crate::i18n::t("settings.lumenic.panel_opacity");
                    let sl = crate::widgets::styled_slider(
                        ui,
                        "mm_set_lm_opacity",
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
                            emit_opacity = Some(next_pct as f32 / 100.0);
                        }
                    }
                })
                .px(8.0)
                .py(6.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            if row_resp.hovered() {
                state.main_menu.hovered_tooltip = String::from(
                    "Adjust card and HUD background opacity (50% - 100%).",
                );
            }
            if let Some(next_op) = emit_opacity {
                actions.push(UiAction::SetPanelOpacity { opacity: next_op });
            }
        }

        if show_cursor_glow {
            hits += 1;
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_cursor_glow",
                "Cursor Glow Shader",
                state.host.cursor_glow,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Render the cursor-follow background glow shader behind menu cards. Disable for lower GPU usage.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::SetCursorGlow {
                    enabled: !state.host.cursor_glow,
                });
            }
        }
        });
    }

    let show_vr_menu_layout = in_general
        && m(
            "VR Menu Scale & Distance",
            "vr menu scale distance size main quick keyboard layout hand anchor position move reposition",
        );
    if show_vr_menu_layout {
        hits += 1;
        let vr_title = crate::i18n::t("settings.lumenic.vr_scale_dist");
        lm_card(ui, search, jump, LM_GENERAL, "vr", vr_title.as_ref(), accent, |_| {}, |ui| {
            let vr_hint = crate::i18n::t("settings.lumenic.vr_scale_hint");
            ui.txt(vr_hint.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .wrap();

            let (mm_scale, mm_dist, qm_scale) = (
                state.host.vr_main_menu_scale,
                state.host.vr_main_menu_distance,
                state.host.vr_quick_menu_scale,
            );
            let mut render_vr_slider = |ui: &mut UiContext,
                                        key: &str,
                                        widget_id: &str,
                                        label: &str,
                                        tooltip: &str,
                                        current: f32,
                                        min_pct: f32,
                                        max_pct: f32|
             -> Option<f32> {
                let pct = (current * 100.0).round().clamp(min_pct, max_pct) as i32;
                let slot = state
                    .main_menu
                    .settings_sliders
                    .entry(String::from(key))
                    .or_insert((pct as f32, pct));
                if slot.1 != pct {
                    slot.0 = pct as f32;
                    slot.1 = pct;
                }
                let (cur_f, last_i) = (&mut slot.0, &mut slot.1);
                let mut emitted: Option<f32> = None;
                let mut row_resp = ui
                    .col(|ui| {
                        let sl = crate::widgets::styled_slider(
                            ui,
                            widget_id,
                            label,
                            &format!("{:.2}x", pct as f32 / 100.0),
                            cur_f,
                            min_pct..=max_pct,
                            accent,
                            true,
                            false,
                        );
                        if sl.changed {
                            let snapped = (((*cur_f) / 5.0).round() * 5.0).clamp(min_pct, max_pct) as i32;
                            *cur_f = snapped as f32;
                            if snapped != *last_i {
                                *last_i = snapped;
                                emitted = Some(snapped as f32 / 100.0);
                            }
                        }
                    })
                    .grow(1.0);
                if row_resp.hovered() {
                    state.main_menu.hovered_tooltip = String::from(tooltip);
                }
                emitted
            };

            let mut emit: [Option<UiAction>; 3] = [None, None, None];
            ui.row(|ui| {
                if let Some(v) = render_vr_slider(
                    ui,
                    "lm_vr_mm_scale",
                    "mm_set_lm_vr_mm_scale",
                    "VR Main Menu Scale",
                    "Scale multiplier for Main Menu and its Virtual Keyboard in VR (0.70x - 1.50x).",
                    mm_scale,
                    70.0,
                    150.0,
                ) {
                    emit[0] = Some(UiAction::SetVrMainMenuScale { value: v });
                }
                if let Some(v) = render_vr_slider(
                    ui,
                    "lm_vr_mm_dist",
                    "mm_set_lm_vr_mm_dist",
                    "VR Main Menu Distance",
                    "Distance multiplier for Main Menu and its Virtual Keyboard in VR (0.70x - 1.60x).",
                    mm_dist,
                    70.0,
                    160.0,
                ) {
                    emit[1] = Some(UiAction::SetVrMainMenuDistance { value: v });
                }
            })
            .gap(6.0);
            ui.row(|ui| {
                if let Some(v) = render_vr_slider(
                    ui,
                    "lm_vr_qm_scale",
                    "mm_set_lm_vr_qm_scale",
                    "VR Quick Menu Scale",
                    "Scale multiplier for Quick Menu and its Virtual Keyboard in VR (0.70x - 1.50x).",
                    qm_scale,
                    70.0,
                    150.0,
                ) {
                    emit[2] = Some(UiAction::SetVrQuickMenuScale { value: v });
                }
                ui.row(|ui| {
                    if ui
                        .tap_btn_with("mm_set_lm_vr_layout_reset", |ui| {
                            ui.txt("Reset VR Menu Layout")
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                        })
                        .grow(1.0)
                        .px(10.0)
                        .py(5.0)
                        .min_h(crate::theme::hit())
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::ResetVrMenuLayout);
                    }
                })
                .align_center()
                .grow(1.0);
            })
            .gap(6.0);
            actions.extend(emit.into_iter().flatten());

            if state.host.is_vr {
                let anchor = state.host.qm_anchor_to_hand;
                let anchor_lbl = crate::i18n::t("settings.lumenic.qm_anchor");
                let (clicked, hov) =
                    compact_toggle_cell(ui, "mm_set_lm_qm_anchor", anchor_lbl.as_ref(), anchor);
                if hov {
                    state.main_menu.hovered_tooltip = String::from(
                        "Attach the Quick Menu to your hand. When off, it opens in front of you like the Main Menu.",
                    );
                }
                if clicked {
                    push_click(actions);
                    actions.push(UiAction::SetQmAnchorToHand { value: !anchor });
                }
                ui.row(|ui| {
                    for (id, key, action) in [
                        ("mm_set_lm_qm_adjust", "settings.lumenic.qm_adjust", UiAction::QmEnterMoveMode),
                        ("mm_set_lm_qm_reset", "settings.lumenic.qm_reset", UiAction::QmResetPosition),
                    ] {
                        let lbl = crate::i18n::t(key);
                        if ui
                            .tap_btn_with(id, |ui| {
                                ui.txt(lbl.as_ref())
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .align(TextAlign::Center)
                                    .fg(if anchor { TEXT_PRIMARY } else { TEXT_DIM })
                                    .grow(1.0);
                            })
                            .grow(1.0)
                            .px(10.0)
                            .py(5.0)
                            .min_h(crate::theme::hit())
                            .bg(tile_idle_bg())
                            .hover_bg(if anchor { tile_idle_hover() } else { tile_idle_bg() })
                            .bd(1.0, border_subtle())
                            .bevel_rounded(6.0, 1.3)
                            .opacity(if anchor { 1.0 } else { 0.55 })
                            .clicked()
                            && anchor
                        {
                            push_click(actions);
                            actions.push(action);
                        }
                    }
                })
                .gap(6.0);
            }
        });
    }

    // --- AUDIO ---
    let show_sound_pack = in_general && m("UI Sound Pack", "softsub glass vanilla audio");
    let show_click_sounds = in_general && m("UI Click & Hover Sounds", "sound audio feedback click hover volume");
    if show_sound_pack || show_click_sounds {
        let snd_title = crate::i18n::t("settings.lumenic.audio_feedback");
        lm_card(ui, search, jump, LM_GENERAL, "sounds", snd_title.as_ref(), accent, |_| {}, |ui| {
        if show_sound_pack {
            hits += 1;
            ui.row(|ui| {
                ui.txt("UI Sound Pack")
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_PRIMARY)
                    .min_w(130.0);
                for (pack, lbl) in [
                    ("SoftSub", "SoftSub"),
                    ("Glass", "Glass"),
                    ("Vanilla", "Vanilla"),
                ] {
                    let active = state.host.ui_sound_pack.eq_ignore_ascii_case(pack);
                    if ui
                        .tap_btn_with(&format!("mm_set_sp_{pack}"), |ui| {
                            ui.txt(lbl)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                .grow(1.0);
                        }).min_h(crate::theme::hit())
                        .grow(1.0)
                        .py(5.0)
                        .bg(if active {
                            crate::theme::tint_bg(accent, 52)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                        .bevel_rounded(5.0, 1.3)
                        .clicked()
                    {
                        actions.push(UiAction::SetUiSoundPack {
                            pack: String::from(pack),
                        });
                        push_click(actions);
                    }
                }
            })
            .align_center()
            .px(8.0)
            .py(6.0)
            .gap(6.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.0, 1.3);
        }

        if show_click_sounds {
            hits += 1;
            let cs_lbl = crate::i18n::t("settings.lumenic.click_sounds");
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_snd",
                cs_lbl.as_ref(),
                state.host.ui_click_sounds,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Enable procedural hover and click audio feedback across Lumenic menus.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::ToggleUiClickSounds);
            }

            let vol_pct = (state.host.ui_click_volume.clamp(0.0, 1.0) * 100.0).round() as i32;
            let slot = state
                .main_menu
                .settings_sliders
                .entry(String::from("_lumenic_click_vol"))
                .or_insert((vol_pct as f32, vol_pct));
            if slot.1 != vol_pct {
                slot.0 = vol_pct as f32;
                slot.1 = vol_pct;
            }
            let (cur_f, last_i) = (&mut slot.0, &mut slot.1);
            let mut emit_vol: Option<f32> = None;
            ui.col(|ui| {
                let cv_lbl = crate::i18n::t("settings.lumenic.click_volume");
                let sl = crate::widgets::styled_slider(
                    ui,
                    "mm_set_lm_click_vol",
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
            })
            .px(8.0)
            .py(6.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.0, 1.3);
            if let Some(vol) = emit_vol {
                state.host.ui_click_volume = vol;
                actions.push(UiAction::SetUiClickVolume { volume: vol });
            }
        }
        });
    }

    // --- PERFORMANCE & INPUT ---
    let show_hz = in_general && m("Max Redraw Refresh Rate", "hz fps performance");
    let show_desk_scroll = in_general && m("Desktop Scroll Speed", "mouse wheel scroll multiplier");
    let show_vr_scroll = in_general && m("VR Scroll Speed", "thumbstick stick scroll multiplier");
    if show_hz || show_desk_scroll || show_vr_scroll {
        let pi_lbl = crate::i18n::t("settings.lumenic.perf_input");
        lm_card(ui, search, jump, LM_GENERAL, "perf", pi_lbl.as_ref(), accent, |_| {}, |ui| {

        if show_hz {
            hits += 1;
            let hz_host = state.host.max_refresh_hz.clamp(15, 144) as i32;
            let (hz_f, last_hz) = state
                .main_menu
                .settings_sliders
                .entry(String::from("_lumenic_hz"))
                .or_insert((hz_host as f32, hz_host));
            if *last_hz != hz_host {
                *hz_f = hz_host as f32;
                *last_hz = hz_host;
            }
            let mut hz_v = *hz_f;
            let hz_txt = format!("{} Hz", hz_v.round() as i32);
            let hz_lbl = crate::i18n::t("settings.lumenic.max_refresh");
            if crate::widgets::styled_slider(
                ui,
                "mm_set_lm_hz",
                hz_lbl.as_ref(),
                &hz_txt,
                &mut hz_v,
                15.0..=144.0,
                accent,
                true,
                false,
            )
            .changed
            {
                let next = (hz_v.round() as i32).clamp(15, 144);
                *hz_f = next as f32;
                if next != *last_hz {
                    *last_hz = next;
                    actions.push(UiAction::SetMaxRefreshHz { hz: next });
                }
            }
        }

        if show_desk_scroll || show_vr_scroll {
            ui.row(|ui| {
                if show_desk_scroll {
                    hits += 1;
                    let host_v = (state.host.desktop_scroll_multiplier.clamp(4.0, 64.0) * 10.0)
                        .round() as i32;
                    let (cur_f, last_i) = state
                        .main_menu
                        .settings_sliders
                        .entry(String::from("_lumenic_desk_scroll"))
                        .or_insert((host_v as f32 / 10.0, host_v));
                    if *last_i != host_v {
                        *cur_f = host_v as f32 / 10.0;
                        *last_i = host_v;
                    }
                    let mut v = *cur_f;
                    let val_txt = format!("{:.0}", v.round());
                    let ds_lbl = crate::i18n::t("settings.lumenic.desktop_scroll");
                    if crate::widgets::styled_slider(
                        ui,
                        "mm_set_lm_dscroll",
                        ds_lbl.as_ref(),
                        &val_txt,
                        &mut v,
                        4.0..=64.0,
                        accent,
                        true,
                        false,
                    )
                    .changed
                    {
                        let next_i = (v.round() as i32 * 10).clamp(40, 640);
                        *cur_f = next_i as f32 / 10.0;
                        if next_i != *last_i {
                            *last_i = next_i;
                            actions.push(UiAction::SetDesktopScrollMultiplier { value: *cur_f });
                        }
                    }
                }

                if show_vr_scroll {
                    hits += 1;
                    let host_v = (state.host.vr_scroll_multiplier.clamp(0.5, 12.0) * 10.0)
                        .round() as i32;
                    let (cur_f, last_i) = state
                        .main_menu
                        .settings_sliders
                        .entry(String::from("_lumenic_vr_scroll"))
                        .or_insert((host_v as f32 / 10.0, host_v));
                    if *last_i != host_v {
                        *cur_f = host_v as f32 / 10.0;
                        *last_i = host_v;
                    }
                    let mut v = *cur_f;
                    let val_txt = format!("{v:.1}");
                    let vs_lbl = crate::i18n::t("settings.lumenic.vr_scroll");
                    if crate::widgets::styled_slider(
                        ui,
                        "mm_set_lm_vscroll",
                        vs_lbl.as_ref(),
                        &val_txt,
                        &mut v,
                        0.5..=12.0,
                        accent,
                        true,
                        false,
                    )
                    .changed
                    {
                        let next_i = (v * 10.0).round().clamp(5.0, 120.0) as i32;
                        *cur_f = next_i as f32 / 10.0;
                        if next_i != *last_i {
                            *last_i = next_i;
                            actions.push(UiAction::SetVrScrollMultiplier { value: *cur_f });
                        }
                    }
                }
            })
            .gap(6.0);
        }
        });
    }

    // --- LANGUAGE ---
    let show_language = in_general
        && m(
            "Language",
            "language locale translation kieli suomi english japanese chinese",
        );
    if show_language {
        hits += 1;
        if !state.main_menu.locale_picker_fonts_requested {
            state.main_menu.locale_picker_fonts_requested = true;
            actions.push(UiAction::EnsureLocalePickerFonts);
        }
        let active_code = crate::i18n::normalize_locale_code(&state.host.ui_language).to_owned();
        let locales: Vec<crate::state::LocaleInfoDto> = if !state.host.available_locales.is_empty()
        {
            state.host.available_locales.clone()
        } else {
            crate::i18n::BUILTIN_LOCALES
                .iter()
                .map(|m| crate::state::LocaleInfoDto {
                    code: m.code.to_owned(),
                    native_name: m.native_name.to_owned(),
                    english_name: m.english_name.to_owned(),
                    native_validated: m.native_validated,
                    is_custom: false,
                })
                .collect()
        };
        let lang_title = crate::i18n::t("settings.lumenic.language");
        let mut reset_en_clicked = false;
        let mut selected_code: Option<String> = None;
        let mut hovered_draft_tip = false;
        lm_card(
            ui,
            search,
            jump,
            LM_GENERAL,
            "language",
            lang_title.as_ref(),
            accent,
            |ui| {
                if !active_code.eq_ignore_ascii_case("en") {
                    ui.push_id("mm_set_lm_lang_reset_en");
                    if ui
                        .tap_btn("Reset to English").min_h(crate::theme::hit())
                        .sz(crate::theme::fs(11.0))
                        .px(8.0)
                        .py(3.0)
                        .bg(card_inner_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.0, 1.2)
                        .clicked()
                    {
                        reset_en_clicked = true;
                    }
                    ui.pop_id();
                }
            },
            |ui| {
                for pair in locales.chunks(2) {
                    ui.row(|ui| {
                        for loc in pair {
                            let is_active = active_code.eq_ignore_ascii_case(&loc.code);
                            let btn_id = format!("mm_set_lm_lang_{}", loc.code);
                            let resp = ui
                                .tap_btn_with(&btn_id, |ui| {
                                    ui.row(|ui| {
                                        ui.col(|ui| {
                                            ui.txt(&loc.native_name)
                                                .sz(crate::theme::fs(11.5))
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
                                        .gap(1.0)
                                        .grow(1.0);

                                        if loc.is_custom {
                                            let badge = crate::i18n::t("lang.custom_badge");
                                            ui.txt(badge.as_ref())
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(accent)
                                                .px(6.0)
                                                .py(2.0)
                                                .bg(crate::theme::tint_bg(accent, 34))
                                                .bd(1.0, border_subtle())
                                                .r(4.0);
                                        } else if !loc.native_validated {
                                            let badge = crate::i18n::t("lang.draft_short");
                                            ui.txt(badge.as_ref())
                                                .sz(crate::theme::fs(11.0))
                                                .semibold()
                                                .fg(crate::theme::AMBER)
                                                .px(6.0)
                                                .py(2.0)
                                                .bg(crate::theme::tint_bg(crate::theme::AMBER, 34))
                                                .bd(1.0, tint_alpha(crate::theme::AMBER, 110))
                                                .r(4.0);
                                        }
                                    })
                                    .align_center()
                                    .gap(6.0)
                                    .grow(1.0);
                                }).min_h(crate::theme::hit())
                                .grow(1.0)
                                .px(10.0)
                                .py(7.0)
                                .bg(if is_active {
                                    crate::theme::tint_bg(accent, 52)
                                } else {
                                    tile_idle_bg()
                                })
                                .hover_bg(tile_idle_hover())
                                .bd(if is_active { 1.5 } else { 1.0 }, border_subtle())
                                .bevel_rounded(6.0, 1.3);
                            if resp.hovered() && !loc.native_validated {
                                hovered_draft_tip = true;
                            }
                            if resp.clicked() && !is_active {
                                selected_code = Some(loc.code.clone());
                            }
                        }
                        if pair.len() == 1 {
                            ui.txt("").grow(1.0);
                        }
                    })
                    .gap(6.0);
                }

                let hint = crate::i18n::tf("lang.custom_hint", &[("code", &active_code)]);
                ui.txt(&hint)
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_DIM)
                    .ellipsis();
            },
        );
        if hovered_draft_tip {
            state.main_menu.hovered_tooltip = crate::i18n::t("lang.draft_badge").into_owned();
        }
        if reset_en_clicked {
            selected_code = Some(String::from("en"));
        }
        if let Some(code) = selected_code {
            push_click(actions);
            state.host.ui_language = code.clone();
            crate::i18n::set_active_locale(&code);
            actions.push(UiAction::SetUiLanguage { code });
        }
    }

    // --- HUD LAYOUT (DESKTOP / VR AWARE) ---
    let is_vr = state.host.is_vr;
    let show_hud_spread = in_hud && m("HUD Horizontal Spread", "hud horizontal spread width inward outward vr desktop");
    let show_hud_spread_y = in_hud && m("HUD Vertical Spread", "hud vertical spread height inward outward vr desktop");
    let show_hud_alerts = in_hud && m("HUD Alerts & Icons Size", "hud alerts small icons badges status size vr desktop");
    let show_hud_mic = in_hud && m("HUD Mic Icon Size", "hud mic microphone icon size vr desktop");
    let show_hud_notifs = in_hud && m("HUD Notifications Size", "hud notifications toasts join feed size vr desktop");
    let show_hud_chat = in_hud && m("HUD ChatBox Size", "hud chatbox portal size vr desktop");
    if show_hud_spread
        || show_hud_spread_y
        || show_hud_alerts
        || show_hud_mic
        || show_hud_notifs
        || show_hud_chat
    {
        let mode_label = if is_vr {
            crate::i18n::t("settings.mode.vr")
        } else {
            crate::i18n::t("settings.mode.desktop")
        };
        let hud_title = crate::i18n::tf("settings.lumenic.hud_layout", &[("mode", mode_label.as_ref())]);
        let mut reset_all_clicked = false;
        lm_card(
            ui,
            search,
            jump,
            LM_HUD,
            "hud",
            &hud_title,
            accent,
            |ui| {
                ui.push_id("mm_set_lm_hud_reset_all");
                let rst_all = crate::i18n::t("common.reset_all");
                if ui
                    .tap_btn(rst_all.as_ref()).min_h(crate::theme::hit())
                    .sz(crate::theme::fs(11.0))
                    .px(8.0)
                    .py(3.0)
                    .bg(card_inner_bg())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(5.0, 1.2)
                    .clicked()
                {
                    reset_all_clicked = true;
                }
                ui.pop_id();
            },
            |ui| {

            let (raw_spread, raw_spread_y, raw_alerts, raw_mic, raw_notifs, raw_chat) = if is_vr {
                (
                    state.host.hud_spread_vr.clamp(0.5, 1.5),
                    state.host.hud_spread_y_vr.clamp(0.5, 1.5),
                    state.host.hud_alerts_scale_vr.clamp(0.5, 2.0),
                    state.host.hud_mic_scale_vr.clamp(0.5, 2.0),
                    state.host.hud_notifications_scale_vr.clamp(0.5, 2.0),
                    state.host.hud_chatbox_scale_vr.clamp(0.5, 2.0),
                )
            } else {
                (
                    state.host.hud_spread_desktop.clamp(0.5, 1.5),
                    state.host.hud_spread_y_desktop.clamp(0.5, 1.5),
                    state.host.hud_alerts_scale_desktop.clamp(0.5, 2.0),
                    state.host.hud_mic_scale_desktop.clamp(0.5, 2.0),
                    state.host.hud_notifications_scale_desktop.clamp(0.5, 2.0),
                    state.host.hud_chatbox_scale_desktop.clamp(0.5, 2.0),
                )
            };

            let def_spread = 1.0f32;
            let hud_specs = [
                (show_hud_spread, "mm_set_lm_hud_spread", format!("_lumenic_hud_spread_{is_vr}"), "Horizontal Spread", raw_spread, def_spread, 0.50f32, 1.50f32, 1u8),
                (show_hud_spread_y, "mm_set_lm_hud_spready", format!("_lumenic_hud_spready_{is_vr}"), "Vertical Spread", raw_spread_y, def_spread, 0.50f32, 1.50f32, 2u8),
                (show_hud_alerts, "mm_set_lm_hud_alerts", format!("_lumenic_hud_alerts_{is_vr}"), "Alerts & Icons Size", raw_alerts, 1.0f32, 0.50f32, 2.00f32, 3u8),
                (show_hud_mic, "mm_set_lm_hud_mic", format!("_lumenic_hud_mic_{is_vr}"), "Mic Icon Size", raw_mic, 1.0f32, 0.50f32, 2.00f32, 4u8),
                (show_hud_notifs, "mm_set_lm_hud_notifs", format!("_lumenic_hud_notifs_{is_vr}"), "Notifications Size", raw_notifs, 1.0f32, 0.50f32, 2.00f32, 5u8),
                (show_hud_chat, "mm_set_lm_hud_chat", format!("_lumenic_hud_chat_{is_vr}"), "ChatBox Size", raw_chat, 1.0f32, 0.50f32, 2.00f32, 6u8),
            ];

            for (visible, push_id, state_key, title, host_val, def_val, min_v, max_v, kind) in hud_specs {
                if !visible {
                    continue;
                }
                hits += 1;
                let host_pct = (host_val * 100.0).round() as i32;
                let def_pct = (def_val * 100.0).round() as i32;
                let (cur_f, last_i) = state
                    .main_menu
                    .settings_sliders
                    .entry(state_key)
                    .or_insert((host_pct as f32, host_pct));
                if *last_i != host_pct {
                    *cur_f = host_pct as f32;
                    *last_i = host_pct;
                }
                let mut v = *cur_f;
                let min_pct = (min_v * 100.0).round();
                let max_pct = (max_v * 100.0).round();
                let val_txt = format!("{}%", v.round() as i32);
                let mut emit_val: Option<f32> = None;
                ui.row(|ui| {
                    if crate::widgets::styled_slider(
                        ui,
                        push_id,
                        title,
                        &val_txt,
                        &mut v,
                        min_pct..=max_pct,
                        accent,
                        true,
                        false,
                    )
                    .changed
                    {
                        let next_pct = (v.round() as i32).clamp(min_pct as i32, max_pct as i32);
                        *cur_f = next_pct as f32;
                        if next_pct != *last_i {
                            *last_i = next_pct;
                            emit_val = Some(next_pct as f32 / 100.0);
                        }
                    }

                    ui.push_id(&format!("{push_id}_rst"));
                    if ui
                        .tap_btn("Reset").min_h(crate::theme::hit())
                        .sz(crate::theme::fs(11.0))
                        .px(7.0)
                        .py(4.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(5.0, 1.2)
                        .clicked()
                    {
                        *cur_f = def_pct as f32;
                        *last_i = def_pct;
                        emit_val = Some(def_val);
                    }
                    ui.pop_id();
                })
                .align_center()
                .gap(5.0);

                if let Some(next_val) = emit_val {
                    match kind {
                        1 => actions.push(UiAction::SetHudSpread { is_vr, value: next_val }),
                        2 => actions.push(UiAction::SetHudSpreadY { is_vr, value: next_val }),
                        3 => actions.push(UiAction::SetHudElementScale { is_vr, element: String::from("alerts"), value: next_val }),
                        4 => actions.push(UiAction::SetHudElementScale { is_vr, element: String::from("mic"), value: next_val }),
                        5 => actions.push(UiAction::SetHudElementScale { is_vr, element: String::from("notifications"), value: next_val }),
                        _ => actions.push(UiAction::SetHudElementScale { is_vr, element: String::from("chatbox"), value: next_val }),
                    }
                }
            }
            },
        );
        if reset_all_clicked {
            actions.push(UiAction::ResetHudLayout { is_vr });
        }
    }

    // --- LOCAL HISTORY & USER DATA ---
    let show_qm_icon_tabs = in_quick
        && m(
            "Quick Menu Mod Tabs Icons Only",
            "quick menu qm mod tabs icon only compact tooltip",
        );
    let show_qm_preset_confirm = in_quick
        && m(
            "Quick Menu Outfit Preset Confirm",
            "quick menu qm outfit preset confirm preview auto apply sync",
        );
    let show_quick_join_privacy = in_quick
        && m(
            "Quick Join Default Instance",
            "quick join world instance privacy public friends invite region fallback",
        );
    let show_recent = in_quick
        && m(
            "Track Recent History",
            "recent categories history userdata visited seen spawned",
        );
    let show_media = in_quick
        && m(
            "Show Now Playing",
            "media now playing music spotify song helper exe metadata",
        );
    let show_dust = in_quick
        && m(
            "Menu Open Dust Animation",
            "menu open animation dust smoke particles effect intro motion",
        );
    let show_clear =
        in_quick && m("Clear User Data", "clear reset history pinned pins userdata layouts");
    if show_qm_icon_tabs
        || show_qm_preset_confirm
        || show_quick_join_privacy
        || show_recent
        || show_media
        || show_dust
        || show_clear
    {
        let qm_title = crate::i18n::t("settings.lumenic.qm_user_data");
        lm_card(ui, search, jump, LM_QUICK, "quick", qm_title.as_ref(), accent, |_| {}, |ui| {

        if show_qm_preset_confirm {
            hits += 1;
            let cur_mode = state.host.qm_preset_confirm_mode.as_str();
            let mut row_resp = ui
                .row(|ui| {
                    ui.txt("QM Outfit Preset Confirm")
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(crate::theme::text_primary())
                        .min_w(140.0);
                    for (mode_id, lbl) in [
                        ("sync", "Sync Main"),
                        ("on", "Force On"),
                        ("off", "Force Off"),
                    ] {
                        let active = if cur_mode == "on" || cur_mode == "off" {
                            cur_mode == mode_id
                        } else {
                            mode_id == "sync"
                        };
                        if ui
                            .tap_btn_with(&format!("mm_set_lm_qm_preset_{mode_id}"), |ui| {
                                ui.txt(lbl)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .align(TextAlign::Center)
                                    .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                    .grow(1.0);
                            }).min_h(crate::theme::hit())
                            .grow(1.0)
                            .py(5.0)
                            .bg(if active {
                                crate::theme::tint_bg(accent, 52)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                            .bevel_rounded(5.0, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::SetQmPresetConfirmMode {
                                mode: String::from(mode_id),
                            });
                        }
                    }
                })
                .align_center()
                .px(8.0)
                .py(6.0)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            if row_resp.hovered() {
                state.main_menu.hovered_tooltip = String::from(
                    "Sync Main: follows Main Menu's Auto Apply Changes setting. Force On: always preview in 3D and require Confirm. Force Off: apply outfit presets immediately.",
                );
            }
        }

        if show_quick_join_privacy {
            hits += 1;
            let cur_priv = state.host.quick_join_privacy.as_str();
            let qj_lbl = crate::i18n::t("settings.lumenic.quick_join_privacy");
            let mut row_resp = ui
                .row(|ui| {
                    ui.txt(qj_lbl.as_ref())
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(crate::theme::text_primary())
                        .min_w(140.0);
                    for (priv_id, lbl) in [
                        ("Public", "Public"),
                        ("FriendsOfFriends", "Friends+"),
                        ("Friends", "Friends"),
                        ("EveryoneCanInvite", "Invite+"),
                        ("OwnerMustInvite", "Invite"),
                    ] {
                        let active = if matches!(
                            cur_priv,
                            "Public" | "FriendsOfFriends" | "Friends" | "EveryoneCanInvite" | "OwnerMustInvite"
                        ) {
                            cur_priv == priv_id
                        } else {
                            priv_id == "Public"
                        };
                        if ui
                            .tap_btn_with(&format!("mm_set_lm_qj_priv_{priv_id}"), |ui| {
                                ui.txt(lbl)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .align(TextAlign::Center)
                                    .fg(if active { TEXT_PRIMARY } else { TEXT_MUTED })
                                    .grow(1.0);
                            })
                            .center()
                            .min_h(crate::theme::hit())
                            .grow(1.0)
                            .py(5.0)
                            .bg(if active {
                                crate::theme::tint_bg(accent, 52)
                            } else {
                                tile_idle_bg()
                            })
                            .hover_bg(tile_idle_hover())
                            .bd(1.0, if active { tint_alpha(accent, 175) } else { border_subtle() })
                            .bevel_rounded(5.0, 1.3)
                            .clicked()
                        {
                            push_click(actions);
                            actions.push(UiAction::SetQuickJoinPrivacy {
                                privacy: String::from(priv_id),
                            });
                        }
                    }
                })
                .align_center()
                .px(8.0)
                .py(6.0)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3);
            if row_resp.hovered() {
                state.main_menu.hovered_tooltip =
                    crate::i18n::t("settings.lumenic.quick_join_privacy_tip").into_owned();
            }
        }

        if show_qm_icon_tabs {
            hits += 1;
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_qm_icon_tabs",
                "Quick Menu Mod Tabs: Icons Only",
                state.host.qm_mod_tabs_icon_only,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Show only icons for added mod tabs in the Quick Menu tab bar, with the mod name shown on hover.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::SetQmModTabsIconOnly {
                    enabled: !state.host.qm_mod_tabs_icon_only,
                });
            }
        }

        if show_recent {
            hits += 1;
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_recent",
                "Track Recent Categories (UserData)",
                state.host.enable_recent_history,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Record and show local Recent categories (Worlds, Avatars, Props, Users) in UserData/LumenicMenu/recent-history.json.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::SetEnableRecentHistory {
                    enabled: !state.host.enable_recent_history,
                });
            }
        }

        if show_dust {
            hits += 1;
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_dust",
                "Menu Open Dust Animation",
                state.host.menu_open_dust,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Play a short dust and smoke animation that forms each menu when it opens.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::SetMenuOpenDust {
                    enabled: !state.host.menu_open_dust,
                });
            }
        }

        if show_media {
            hits += 1;
            let (clicked, hov) = compact_toggle_cell(
                ui,
                "mm_set_lm_media",
                "Show Now Playing (Windows helper)",
                state.host.enable_media_metadata,
            );
            if hov {
                state.main_menu.hovered_tooltip = String::from(
                    "Show the current song on Home. Runs a small helper exe extracted to UserData/LumenicMenu while the Main Menu is open.",
                );
            }
            if clicked {
                push_click(actions);
                actions.push(UiAction::SetEnableMediaMetadata {
                    enabled: !state.host.enable_media_metadata,
                });
            }
        }

        if show_clear {
            hits += 3;
            ui.row(|ui| {
                for (btn_id, idle_lbl, hold_lbl, done_lbl, col, action) in [
                    (
                        "mm_set_lm_clr_hist",
                        "Clear Recent History",
                        "Clearing History...",
                        "Cleared!",
                        crate::theme::AMBER,
                        UiAction::ClearRecentHistory,
                    ),
                    (
                        "mm_set_lm_clr_pins",
                        "Clear Pinned Items",
                        "Clearing Pins...",
                        "Cleared!",
                        crate::theme::RED,
                        UiAction::ClearPinnedItems,
                    ),
                    (
                        "mm_set_lm_rst_tiles",
                        "Reset Tile Layouts",
                        "Resetting Tiles...",
                        "Reset!",
                        accent,
                        UiAction::ResetTileLayouts,
                    ),
                ] {
                    let holding = state.main_gestures.is_charging(btn_id);
                    let fb = state
                        .main_gestures
                        .feedback_label(btn_id)
                        .map(|s| s.to_string());
                    let lbl = if let Some(ref f) = fb {
                        f.as_str()
                    } else if holding {
                        hold_lbl
                    } else {
                        idle_lbl
                    };
                    let btn_col = if fb.is_some() { EMERALD } else { col };
                    let resp = ui
                        .tap_btn_with(btn_id, |ui| {
                            ui.txt(lbl)
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .align(TextAlign::Center)
                                .fg(if holding { TEXT_PRIMARY } else { btn_col })
                                .grow(1.0);
                        }).min_h(crate::theme::hit())
                        .grow(1.0)
                        .py(7.0)
                        .bg(if fb.is_some() {
                            crate::theme::tint_bg(EMERALD, 36)
                        } else {
                            tile_idle_bg()
                        })
                        .hover_bg(crate::theme::tint_bg(btn_col, 75))
                        .bd(1.0, tint_alpha(btn_col, 165))
                        .bevel_rounded(6.0, 1.3);
                    let hovered = resp.hovered();
                    let clicked = resp.clicked();
                    let rect = resp.prev_rect();
                    let g = crate::widgets::eval_button_gestures(
                        &mut state.main_gestures,
                        btn_id,
                        true,
                        hovered,
                        clicked,
                        false,
                        false,
                        Some(crate::widgets::DEFAULT_LONG_PRESS_SECS),
                    );
                    crate::widgets::render_long_press_fill(
                        ui,
                        rect,
                        g.hold_progress,
                        col,
                    );
                    if g.long_pressed {
                        push_click(actions);
                        state.main_gestures.set_feedback(btn_id, done_lbl, 1.6);
                        actions.push(action);
                    }
                }
            })
            .gap(6.0);

            ui.row(|ui| {
                if ui
                    .tap_btn_with("mm_set_lm_replay_ob", |ui| {
                        let lbl = crate::i18n::t("onboarding.replay_btn");
                        ui.txt(lbl.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                    }).min_h(crate::theme::hit())
                    .grow(1.0)
                    .py(7.0)
                    .bg(tile_idle_bg())
                    .hover_bg(tile_idle_hover())
                    .bd(1.0, border_subtle())
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    crate::onboarding::start_onboarding(state);
                }

                if ui
                    .tap_btn_with("mm_set_lm_start_tour", |ui| {
                        let lbl = crate::i18n::t("onboarding.offer.start");
                        ui.txt(lbl.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .align(TextAlign::Center)
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                    }).min_h(crate::theme::hit())
                    .grow(1.0)
                    .py(7.0)
                    .bg(crate::theme::tint_bg(accent, 34))
                    .hover_bg(crate::theme::tint_bg(accent, 64))
                    .bd(1.0, border_subtle())
                    .bevel_rounded(6.0, 1.3)
                    .clicked()
                {
                    push_click(actions);
                    crate::onboarding::start_guided_tour(state);
                }
            })
            .gap(6.0);
        }
        });
    }

    let show_mods = in_general
        && state.host.uix_available
        && m("Mod Settings", "mod settings uix other mods extensions bridge");
    if show_mods {
        hits += 1;
        let ms_title = crate::i18n::t("settings.mod_settings");
        lm_card(ui, search, jump, LM_GENERAL, "mods", ms_title.as_ref(), accent, |_| {}, |ui| {
            let hint = crate::i18n::t("settingsux.mod_settings_hint");
            ui.txt(hint.as_ref())
                .sz(crate::theme::fs(11.0))
                .fg(TEXT_MUTED)
                .wrap();
            let open_lbl = crate::i18n::t("settingsux.open_mod_settings");
            if ui
                .tap_btn_with("mm_set_jump_mods", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::PUZZLE, 14.0).fg(accent);
                        ui.txt(open_lbl.as_ref())
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                        icons::icon(ui, icons::CHEVRON_RIGHT, 13.0).fg(TEXT_DIM);
                    })
                    .center()
                    .gap(7.0)
                    .grow(1.0);
                })
                .w_frac(1.0)
                .px(10.0)
                .py(6.0)
                .min_h(crate::theme::hit())
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.0, 1.3)
                .clicked()
            {
                push_click(actions);
                crate::main_menu::push_nav_history(state);
                state.main_menu.active_tab = String::from("modSettings");
                crate::main_menu::close_all_detail_overlays(actions);
                actions.push(UiAction::RefreshUixSettings);
            }
        });
    }

    if q.is_empty() && in_general {
        crate::ext_view::render_slot_only(ui, state, "main", "mm.settings.lumenic", accent, actions);
    }

    hits
}

fn render_player_colors_section(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let p1 = Color::rgb(state.host.accent_r, state.host.accent_g, state.host.accent_b);
    let p2 = Color::rgb(
        state.host.accent2_r,
        state.host.accent2_g,
        state.host.accent2_b,
    );
    let colorize = state.host.colorize_menu;
    let emission = state.host.use_primary_as_emission;

    ui.row(|ui| {
        let pc_title = crate::i18n::t("settings.colors.title");
        ui.txt(pc_title.as_ref())
            .sz(crate::theme::fs(12.5))
            .bold()
            .fg(accent)
            .grow(1.0);

        ui.row(|ui| {
            ui.txt("").w(14.0).h(14.0).bg(p1).bd(1.0, TEXT_PRIMARY).r(3.0);
            let p1_lbl = crate::i18n::t("settings.colors.primary");
            ui.txt(p1_lbl.as_ref()).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED);
            ui.txt("").w(14.0).h(14.0).bg(p2).bd(1.0, TEXT_PRIMARY).r(3.0);
            let p2_lbl = crate::i18n::t("settings.colors.secondary");
            ui.txt(p2_lbl.as_ref()).sz(crate::theme::fs(11.0)).fg(TEXT_MUTED);
        })
        .align_center()
        .gap(5.0)
        .px(8.0)
        .py(3.5)
        .bg(card_inner_bg())
        .bd(1.0, border_subtle())
        .bevel_rounded(5.5, 1.3);
    })
    .align_center()
    .gap(8.0)
    .px(3.0);

    ui.row(|ui| {
        let col_lbl = crate::i18n::t("settings.colors.colorize_menu");
        let (clk_col, hov_col) =
            compact_toggle_cell(ui, "mm_pc_colorize", col_lbl.as_ref(), colorize);
        if clk_col {
            push_click(actions);
            actions.push(UiAction::SetColorizeMenu { enabled: !colorize });
        }
        if hov_col {
            state.main_menu.hovered_tooltip = String::from(
                "ON: Secondary color is accent and Primary subtly tints panels. OFF: Official ChilloutVR dark orange theme.",
            );
        }

        let em_lbl = crate::i18n::t("settings.colors.primary_emission");
        let (clk_em, hov_em) =
            compact_toggle_cell(ui, "mm_pc_emission", em_lbl.as_ref(), emission);
        if clk_em {
            push_click(actions);
            actions.push(UiAction::SetPlayerColorEmission { enabled: !emission });
        }
        if hov_em {
            state.main_menu.hovered_tooltip =
                String::from("Use your Primary player color as the emission color on player indicators.");
        }
    })
    .align_center()
    .gap(6.0);

    let presets = state.host.player_color_presets.clone();
    if !presets.is_empty() {
        let pr_lbl = crate::i18n::t("qm.presets");
        ui.txt(pr_lbl.as_ref())
            .sz(crate::theme::fs(11.0))
            .bold()
            .fg(TEXT_MUTED)
            .pt(4.0)
            .px(3.0);

        for row in presets.chunks(4) {
            ui.row(|ui| {
                for pr in row {
                    let c1 = Color::rgb(pr.r1, pr.g1, pr.b1);
                    let c2 = Color::rgb(pr.r2, pr.g2, pr.b2);
                    let selected = pr.r1 == state.host.accent_r
                        && pr.g1 == state.host.accent_g
                        && pr.b1 == state.host.accent_b
                        && pr.r2 == state.host.accent2_r
                        && pr.g2 == state.host.accent2_g
                        && pr.b2 == state.host.accent2_b;
                    if ui
                        .tap_btn_with(&format!("mm_pc_preset_{}", pr.id), |ui| {
                            ui.row(|ui| {
                                ui.row(|ui| {
                                    ui.txt("").w(12.0).h(18.0).bg(c1).r(3.0);
                                    ui.txt("").w(12.0).h(18.0).bg(c2).r(3.0);
                                })
                                .gap(2.0);
                                ui.txt(&pr.name)
                                    .sz(crate::theme::fs(11.0))
                                    .semibold()
                                    .fg(TEXT_PRIMARY)
                                    .ellipsis()
                                    .grow(1.0);
                            })
                            .align_center()
                            .gap(6.0)
                            .grow(1.0);
                        }).min_h(crate::theme::hit())
                        .grow(1.0)
                        .px(7.0)
                        .py(6.0)
                        .bg(if selected {
                            crate::theme::tint_bg(accent, 45)
                        } else {
                            card_inner_bg()
                        })
                        .hover_bg(tile_idle_hover())
                        .bd(if selected { 1.5 } else { 1.0 }, border_subtle())
                        .bevel_rounded(6.0, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::SetPlayerColorPreset { preset_id: pr.id });
                    }
                }
                for _ in row.len()..4 {
                    ui.col(|_| {}).grow(1.0);
                }
            })
            .gap(6.0);
        }
    }

    let swatches = state.host.player_color_swatches.clone();
    if !swatches.is_empty() {
        for (is_primary, heading, prefix, cur_r, cur_g, cur_b) in [
            (
                true,
                "Primary Color (Menu Panel Tint)",
                "mm_pc_sw1",
                state.host.accent_r,
                state.host.accent_g,
                state.host.accent_b,
            ),
            (
                false,
                "Secondary Color (Menu Accent)",
                "mm_pc_sw2",
                state.host.accent2_r,
                state.host.accent2_g,
                state.host.accent2_b,
            ),
        ] {
            ui.txt(heading)
                .sz(crate::theme::fs(11.0))
                .bold()
                .fg(TEXT_MUTED)
                .pt(5.0)
                .px(3.0);

            for row in swatches.chunks(11) {
                ui.row(|ui| {
                    for sw in row {
                        let col = Color::rgb(sw.r, sw.g, sw.b);
                        let active = sw.r == cur_r && sw.g == cur_g && sw.b == cur_b;
                        let resp = ui
                            .tap_btn_with(&format!("{prefix}_{}", sw.id), |ui| {
                                ui.txt("").h(22.0);
                            }).min_h(crate::theme::hit())
                            .grow(1.0)
                            .h(crate::theme::hit())
                            .bg(col)
                            .hover_bg(col)
                            .bd(
                                if active { 2.2 } else { 1.0 },
                                if active {
                                    TEXT_PRIMARY
                                } else {
                                    Color::rgba(255, 255, 255, 65)
                                },
                            )
                            .bevel_rounded(5.5, 1.2);
                        if resp.hovered() {
                            state.main_menu.hovered_tooltip = sw.name.clone();
                        }
                        if resp.clicked() {
                            push_click(actions);
                            if is_primary {
                                actions.push(UiAction::SetPlayerColorPrimary { swatch_id: sw.id });
                            } else {
                                actions.push(UiAction::SetPlayerColorSecondary { swatch_id: sw.id });
                            }
                        }
                    }
                    for _ in row.len()..11 {
                        ui.col(|_| {}).grow(1.0);
                    }
                })
                .gap(5.0);
            }
        }
    }
}

fn render_updates_section(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    // --- LUMENICMENU MOD SUPPORT & UPDATES ---
    ui.col(|ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::BOLT, 14.5).fg(accent);
            ui.txt("About LumenicMenu & Mod Support")
                .sz(crate::theme::fs(12.5))
                .bold()
                .fg(TEXT_PRIMARY);
        })
        .align_center()
        .gap(6.0);

        ui.txt("LumenicMenu is an unofficial community mod and is not affiliated with ChilloutVR or the ChilloutVR team. If you encounter any mod issues or bugs, or want to make a feature request, please open an issue or pull request on GitHub, or DM @LensError on Discord.")
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_MUTED)
            .wrap();

        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_sup_lm_gh", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::WORLD, 13.0).fg(accent);
                        ui.txt("GitHub: LensError/Lumenic-CVR-Menu")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(5.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(7.5)
                .bg(crate::theme::tint_bg(accent, 42))
                .hover_bg(crate::theme::tint_bg(accent, 75))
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
                .tap_btn_with("mm_sup_lm_issues", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::MAIL, 13.0).fg(crate::theme::AMBER);
                        ui.txt("Report Mod Issue / Feature Request")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(5.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(7.5)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenExternalUrl {
                    url: String::from("https://github.com/LensError/Lumenic-CVR-Menu/issues"),
                });
            }
        })
        .gap(7.0);

        // --- MOD UPDATES ---
        let upd = state.host.update_status.clone();
        let cur_v = if upd.current_version.is_empty() {
            env!("CARGO_PKG_VERSION")
        } else {
            upd.current_version.as_str()
        };
        let status_label = match upd.status.as_str() {
            "checking" => String::from("Checking GitHub Releases..."),
            "up_to_date" => format!("Up to date (v{cur_v})"),
            "update_available" => format!("Update available: v{} (installed v{cur_v})", upd.latest_version),
            "error" => {
                if upd.error_message.is_empty() {
                    String::from("Update check failed")
                } else {
                    format!("Check failed: {}", upd.error_message)
                }
            }
            _ => format!("Installed v{cur_v}"),
        };
        let status_color = match upd.status.as_str() {
            "update_available" => crate::theme::EMERALD,
            "error" => crate::theme::AMBER,
            _ => TEXT_MUTED,
        };

        ui.row(|ui| {
            ui.col(|ui| {
                ui.txt("Mod Updates")
                    .sz(crate::theme::fs(11.5))
                    .semibold()
                    .fg(TEXT_PRIMARY);
                ui.txt(&status_label)
                    .sz(crate::theme::fs(11.0))
                    .fg(status_color)
                    .wrap();
            })
            .grow(1.0)
            .gap(2.0);

            if ui
                .tap_btn_with("mm_sup_whats_new", |ui| {
                    ui.txt("What's New")
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                }).min_h(crate::theme::hit())
                .px(10.0)
                .py(7.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                state.host.show_whats_new = true;
            }

            if upd.status == "update_available"
                && ui
                    .tap_btn_with("mm_sup_view_upd", |ui| {
                        ui.txt("View Update")
                            .sz(crate::theme::fs(11.0))
                            .bold()
                            .fg(TEXT_PRIMARY);
                    }).min_h(crate::theme::hit())
                    .px(10.0)
                    .py(7.0)
                    .bg(crate::theme::tint_bg(crate::theme::EMERALD, 50))
                    .hover_bg(crate::theme::tint_bg(crate::theme::EMERALD, 85))
                    .bd(1.0, crate::theme::EMERALD)
                    .bevel_rounded(6.5, 1.3)
                    .clicked()
            {
                push_click(actions);
                state.host.update_status.show_modal = true;
            }

            if ui
                .tap_btn_with("mm_sup_check_upd", |ui| {
                    ui.txt(if upd.status == "checking" {
                        "Checking..."
                    } else {
                        "Check for Updates"
                    })
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_PRIMARY);
                }).min_h(crate::theme::hit())
                .px(10.0)
                .py(7.0)
                .bg(crate::theme::tint_bg(accent, 42))
                .hover_bg(crate::theme::tint_bg(accent, 75))
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                state.host.update_status.status = String::from("checking");
                actions.push(UiAction::CheckForUpdates);
            }
        })
        .align_center()
        .gap(6.0);
    })
    .p(11.0)
    .gap(7.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.5, 1.5);
}

fn render_support_section(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let lm_hint = crate::i18n::t("settingsux.lm_updates_hint");
    let lm_btn = crate::i18n::t("settingsux.lm_updates_btn");
    let mut open_updates = false;
    ui.row(|ui| {
        icons::icon(ui, icons::BOLT, 14.5).fg(accent);
        ui.txt(lm_hint.as_ref())
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_MUTED)
            .wrap()
            .grow(1.0);
        open_updates = ui
            .tap_btn_with("mm_sup_open_lm_updates", |ui| {
                ui.txt(lm_btn.as_ref())
                    .sz(crate::theme::fs(11.0))
                    .semibold()
                    .fg(TEXT_PRIMARY);
            })
            .px(10.0)
            .py(6.0)
            .min_h(crate::theme::hit())
            .bg(crate::theme::tint_bg(accent, 42))
            .hover_bg(crate::theme::tint_bg(accent, 75))
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3)
            .clicked();
    })
    .align_center()
    .gap(8.0)
    .p(11.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.5, 1.5);
    if open_updates {
        push_click(actions);
        open_lumenic_section(state, "updates");
    }

    // --- BIG MODDED CLIENT DISCLAIMER ---
    ui.col(|ui| {
        ui.row(|ui| {
            icons::icon(ui, icons::BELL, 15.0).fg(crate::theme::AMBER);
            ui.txt("IMPORTANT - Read Before Reporting Bugs to ChilloutVR")
                .sz(crate::theme::fs(12.0))
                .bold()
                .fg(crate::theme::AMBER);
        })
        .align_center()
        .gap(6.0);

        ui.txt("If you notice ANY bug even remotely related to the UI, menus, input, or rendering, you MUST completely UNINSTALL LumenicMenu (remove LumenicMenu.dll from Mods/ and restart the game - do NOT just toggle it off) and reproduce the issue on a clean vanilla client before reporting anything to ChilloutVR or the CVR team.")
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_PRIMARY)
            .wrap();
    })
    .p(11.0)
    .gap(6.0)
    .bg(crate::theme::tint_bg(crate::theme::AMBER, 26))
    .bd(1.5, tint_alpha(crate::theme::AMBER, 175))
    .bevel_rounded(8.5, 1.5);

    // --- OFFICIAL CHILLOUTVR SUPPORT ---
    ui.col(|ui| {
        ui.txt("Thank you for Playing ChilloutVR!")
            .sz(crate::theme::fs(13.0))
            .bold()
            .fg(TEXT_PRIMARY);
        ui.txt("To get general help or support from the ChilloutVR team, use the official channels below:")
            .sz(crate::theme::fs(11.0))
            .fg(TEXT_MUTED)
            .wrap();

        // 2x2 Contact Grid
        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_sup_cvr_discord", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::PLAYERS, 13.5).fg(accent);
                        ui.txt("discord.gg/ChilloutVR")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(6.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(8.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenHardcodedUrl {
                    key: String::from("Discord"),
                });
            }

            let email_resp = ui
                .tap_btn_with("mm_sup_cvr_email", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::MAIL, 13.5).fg(TEXT_MUTED);
                        ui.txt("team@chilloutvr.net")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(6.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(8.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3);
            if email_resp.hovered() {
                state.main_menu.hovered_tooltip =
                    String::from("Click to email team@chilloutvr.net.");
            }
            if email_resp.clicked() {
                push_click(actions);
                actions.push(UiAction::CopyText {
                    text: String::from("team@chilloutvr.net"),
                });
            }
        })
        .gap(7.0);

        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_sup_cvr_patreon", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::STAR, 13.5).fg(crate::theme::AMBER);
                        ui.txt("ChilloutVR Patreon")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(6.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(8.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenHardcodedUrl {
                    key: String::from("Patreon"),
                });
            }

            if ui
                .tap_btn_with("mm_sup_cvr_twitter", |ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::WORLD, 13.5).fg(TEXT_MUTED);
                        ui.txt("@ChilloutVR")
                            .sz(crate::theme::fs(11.0))
                            .semibold()
                            .fg(TEXT_PRIMARY);
                    })
                    .center()
                    .gap(6.0)
                    .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(8.0)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenHardcodedUrl {
                    key: String::from("Twitter"),
                });
            }
        })
        .gap(7.0);

        ui.txt("ChilloutVR Bug Report or Feature Request (Vanilla Only)")
            .sz(crate::theme::fs(11.0))
            .semibold()
            .fg(TEXT_MUTED)
            .pt(4.0);

        if ui
            .tap_btn_with("mm_sup_cvr_gh", |ui| {
                ui.row(|ui| {
                    icons::icon(ui, icons::WORLD, 13.5).fg(TEXT_PRIMARY);
                    ui.txt("GitHub: ChilloutVR-Team/ChilloutVR")
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .fg(TEXT_PRIMARY);
                })
                .center()
                .gap(6.0)
                .grow(1.0);
            }).min_h(crate::theme::hit())
            .w_frac(1.0)
            .py(8.0)
            .bg(tile_idle_bg())
            .hover_bg(tile_idle_hover())
            .bd(1.0, border_subtle())
            .bevel_rounded(6.5, 1.3)
            .clicked()
        {
            push_click(actions);
            actions.push(UiAction::OpenHardcodedUrl {
                key: String::from("Github"),
            });
        }

        // Utilities row: Open Logs Folder + Eat Bread
        ui.row(|ui| {
            if ui
                .tap_btn_with("mm_sup_logs", |ui| {
                    ui.txt("Open Logs Folder")
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(7.5)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3)
                .clicked()
            {
                push_click(actions);
                actions.push(UiAction::OpenLogsFolder);
            }

            let bread_resp = ui
                .tap_btn_with("mm_sup_bread", |ui| {
                    ui.txt("Eat Bread")
                        .sz(crate::theme::fs(11.0))
                        .semibold()
                        .align(TextAlign::Center)
                        .fg(TEXT_PRIMARY)
                        .grow(1.0);
                }).min_h(crate::theme::hit())
                .grow(1.0)
                .py(7.5)
                .bg(tile_idle_bg())
                .hover_bg(tile_idle_hover())
                .bd(1.0, border_subtle())
                .bevel_rounded(6.5, 1.3);
            if bread_resp.hovered() {
                state.main_menu.hovered_tooltip = String::from("nom");
            }
            if bread_resp.clicked() {
                push_click(actions);
                actions.push(UiAction::AttemptEatBread);
            }
        })
        .gap(7.0)
        .pt(2.0);
    })
    .p(11.0)
    .gap(7.0)
    .bg(card_inner_bg())
    .bd(1.0, border_subtle())
    .bevel_rounded(8.5, 1.5);
}

const LEGAL_TABS: [(&str, &str, &str); 4] = [
    (
        "tos",
        "Terms of Service",
        "https://docs.chilloutvr.net/official/legal/tos/",
    ),
    (
        "behaviour",
        "Behaviour",
        "https://docs.chilloutvr.net/official/legal/behaviour_guidelines/",
    ),
    (
        "content",
        "Content",
        "https://docs.chilloutvr.net/official/legal/content_guidelines/",
    ),
    (
        "privacy",
        "Privacy Policy",
        "https://docs.chilloutvr.net/official/legal/privacy-policy/",
    ),
];

fn render_legal_section(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
) {
    let active_idx = state.main_menu.legal_sub_tab.saturating_sub(1).min(LEGAL_TABS.len() - 1);
    let (active_id, active_title, active_url) = LEGAL_TABS[active_idx];

    let doc = state
        .host
        .cvr_settings
        .legal_docs
        .iter()
        .find(|d| d.id == active_id)
        .cloned();

    let status = doc
        .as_ref()
        .map(|d| d.status.as_str())
        .unwrap_or("idle");

    if status == "idle"
        && !state
            .main_menu
            .legal_requested_docs
            .iter()
            .any(|id| id == active_id)
    {
        state
            .main_menu
            .legal_requested_docs
            .push(String::from(active_id));
        actions.push(UiAction::FetchLegalDoc {
            doc_id: String::from(active_id),
            force: false,
        });
    }

    match status {
        "ready" => {
            if let Some(d) = doc {
                ui.col(|ui| {
                    ui.row(|ui| {
                        icons::icon(ui, icons::SHIELD, 15.0).fg(accent);
                        ui.txt(&d.title)
                            .sz(crate::theme::fs(14.0))
                            .bold()
                            .fg(TEXT_PRIMARY)
                            .grow(1.0);
                        ui.txt("docs.chilloutvr.net")
                            .sz(crate::theme::fs(11.0))
                            .fg(TEXT_DIM);
                    })
                    .align_center()
                    .gap(7.0)
                    .pb(4.0);

                    for block in &d.blocks {
                        match block.kind.as_str() {
                            "h1" => {
                                ui.txt(&block.text)
                                    .sz(crate::theme::fs(15.0))
                                    .bold()
                                    .fg(TEXT_PRIMARY)
                                    .wrap()
                                    .pt(6.0);
                            }
                            "h2" => {
                                ui.txt(&block.text)
                                    .sz(crate::theme::fs(13.0))
                                    .bold()
                                    .fg(accent)
                                    .wrap()
                                    .pt(8.0);
                            }
                            "h3" => {
                                ui.txt(&block.text)
                                    .sz(crate::theme::fs(11.8))
                                    .semibold()
                                    .fg(TEXT_PRIMARY)
                                    .wrap()
                                    .pt(5.0);
                            }
                            "li" => {
                                ui.row(|ui| {
                                    ui.txt("-")
                                        .sz(crate::theme::fs(11.0))
                                        .bold()
                                        .fg(accent)
                                        .w(12.0);
                                    ui.txt(&block.text)
                                        .sz(crate::theme::fs(11.0))
                                        .fg(TEXT_MUTED)
                                        .wrap()
                                        .grow(1.0);
                                })
                                .gap(4.0)
                                .pl(6.0);
                            }
                            _ => {
                                ui.txt(&block.text)
                                    .sz(crate::theme::fs(11.0))
                                    .fg(TEXT_PRIMARY)
                                    .wrap();
                            }
                        }
                    }
                })
                .p(13.0)
                .gap(5.0)
                .bg(card_inner_bg())
                .bd(1.0, border_subtle())
                .bevel_rounded(9.0, 1.5);
            }
        }
        "error" => {
            let err_msg = doc
                .as_ref()
                .map(|d| d.error.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Unable to reach docs.chilloutvr.net");
            ui.col(|ui| {
                icons::icon(ui, icons::SHIELD, 24.0).fg(crate::theme::AMBER);
                ui.txt(&format!("Could not load {active_title}"))
                    .sz(crate::theme::fs(13.5))
                    .bold()
                    .fg(TEXT_PRIMARY);
                ui.txt(err_msg)
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED)
                    .wrap();
                ui.row(|ui| {
                    if ui
                        .tap_btn_with("mm_set_legal_retry", |ui| {
                            ui.txt("Retry")
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .px(14.0)
                        .py(7.0)
                        .bg(crate::theme::tint_bg(accent, 48))
                        .hover_bg(crate::theme::tint_bg(accent, 80))
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::FetchLegalDoc {
                            doc_id: String::from(active_id),
                            force: true,
                        });
                    }
                    if ui
                        .tap_btn_with("mm_set_legal_err_open", |ui| {
                            ui.txt("Open in Browser")
                                .sz(crate::theme::fs(11.0))
                                .semibold()
                                .fg(TEXT_PRIMARY);
                        }).min_h(crate::theme::hit())
                        .px(14.0)
                        .py(7.0)
                        .bg(tile_idle_bg())
                        .hover_bg(tile_idle_hover())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(6.5, 1.3)
                        .clicked()
                    {
                        push_click(actions);
                        actions.push(UiAction::OpenExternalUrl {
                            url: String::from(active_url),
                        });
                    }
                })
                .gap(8.0)
                .pt(4.0);
            })
            .center()
            .p(24.0)
            .gap(8.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(9.0, 1.5);
        }
        _ => {
            ui.col(|ui| {
                icons::icon(ui, icons::SHIELD, 24.0).fg(accent);
                ui.txt(&format!("Loading {active_title}..."))
                    .sz(crate::theme::fs(13.0))
                    .semibold()
                    .fg(TEXT_PRIMARY);
                ui.txt("Fetching latest document from docs.chilloutvr.net")
                    .sz(crate::theme::fs(11.0))
                    .fg(TEXT_MUTED);
            })
            .center()
            .p(28.0)
            .gap(6.0)
            .bg(card_inner_bg())
            .bd(1.0, border_subtle())
            .bevel_rounded(9.0, 1.5);
        }
    }
}

/// First-use modal shown once until accepted, warning users to fully uninstall LumenicMenu
/// (not merely toggle it off) before reporting any UI-related bug to ChilloutVR.
pub fn render_first_use_disclaimer_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) {
    let card_w = if prefix == "qm" { 560.0 } else { 620.0 };
    ui.zstack(|ui| {
        let _ = crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_disc_scrim_fx"),
            &format!("{prefix}_disc_scrim_hit"),
        );

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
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
                                icons::icon(ui, icons::BELL, 15.0).fg(crate::theme::AMBER);
                                let wt = crate::i18n::t("onboarding.disc.warn_title");
                                ui.txt(wt.as_ref())
                                    .sz(crate::theme::fs(12.0))
                                    .bold()
                                    .fg(crate::theme::AMBER);
                            })
                            .align_center()
                            .gap(6.0);

                            let wb = crate::i18n::t("onboarding.disc.warn_body");
                            ui.txt(wb.as_ref())
                                .sz(crate::theme::fs(11.5))
                                .fg(TEXT_PRIMARY)
                                .wrap();
                        })
                        .p(11.0)
                        .gap(6.0)
                        .bg(crate::theme::tint_bg(crate::theme::AMBER, 30))
                        .bd(1.5, tint_alpha(crate::theme::AMBER, 190))
                        .bevel_rounded(8.0, 1.5);

                        ui.col(|ui| {
                            let st = crate::i18n::t("onboarding.disc.support_title");
                            ui.txt(st.as_ref())
                                .sz(crate::theme::fs(12.0))
                                .bold()
                                .fg(TEXT_PRIMARY);
                            let sb1 = crate::i18n::t("onboarding.disc.support_body1");
                            ui.txt(sb1.as_ref())
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_MUTED)
                                .wrap();
                            let sb2 = crate::i18n::t("onboarding.disc.support_body2");
                            ui.txt(sb2.as_ref())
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
                                .tap_btn_with(&format!("{prefix}_disc_gh"), |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::WORLD, 13.0).fg(accent);
                                        ui.txt("Open GitHub")
                                            .sz(crate::theme::fs(11.5))
                                            .semibold()
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .center()
                                    .gap(5.0)
                                    .grow(1.0);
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
                                    url: String::from(
                                        "https://github.com/LensError/Lumenic-CVR-Menu",
                                    ),
                                });
                            }

                            if ui
                                .tap_btn_with(&format!("{prefix}_disc_ok"), |ui| {
                                    ui.txt("I Understand")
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
                                push_click(actions);
                                state.host.disclaimer_accepted = true;
                                actions.push(UiAction::AcceptDisclaimer);
                            }
                        })
                        .gap(8.0);
                    })
                    .w(card_w)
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

pub fn render_whats_new_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) {
    let card_w = if prefix == "qm" { 540.0 } else { 600.0 };
    let cur_v = if state.host.update_status.current_version.is_empty() {
        env!("CARGO_PKG_VERSION")
    } else {
        state.host.update_status.current_version.as_str()
    };
    let notes = if state.host.whats_new_notes.trim().is_empty() {
        "LumenicMenu has been updated."
    } else {
        state.host.whats_new_notes.as_str()
    };

    let mut start_tour = false;
    let mut dismiss_whats_new = false;

    ui.zstack(|ui| {
        let _ = crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_wn_scrim_fx"),
            &format!("{prefix}_wn_scrim_hit"),
        );

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::BOLT, 18.0).fg(accent);
                            ui.txt(&format!("What's New in LumenicMenu v{cur_v}"))
                                .sz(crate::theme::fs(15.5))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                        })
                        .align_center()
                        .gap(8.0);

                        ui.scroll(&format!("{prefix}_wn_notes_scroll"), |ui| {
                            ui.txt(notes)
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_PRIMARY)
                                .wrap();
                        })
                        .h(200.0)
                        .p(10.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.0, 1.3);

                        ui.row(|ui| {
                            if ui
                                .tap_btn_with(&format!("{prefix}_wn_gh"), |ui| {
                                    ui.txt("GitHub Releases")
                                        .sz(crate::theme::fs(11.5))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .center()
                                .grow(1.0)
                                .py(8.5)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::OpenExternalUrl {
                                    url: String::from("https://github.com/LensError/Lumenic-CVR-Menu/releases"),
                                });
                            }

                            if ui
                                .tap_btn_with(&format!("{prefix}_wn_tour"), |ui| {
                                    ui.row(|ui| {
                                        icons::icon(ui, icons::COMPASS, 13.5).fg(accent);
                                        let tour_lbl = crate::i18n::t("settings.modal.retake_tour");
                                        ui.txt(tour_lbl.as_ref())
                                            .sz(crate::theme::fs(11.5))
                                            .semibold()
                                            .align(TextAlign::Center)
                                            .fg(TEXT_PRIMARY);
                                    })
                                    .center()
                                    .gap(5.0);
                                })
                                .center()
                                .grow(1.0)
                                .py(8.5)
                                .bg(crate::theme::tint_bg(accent, 34))
                                .hover_bg(crate::theme::tint_bg(accent, 62))
                                .bd(1.0, tint_alpha(accent, 140))
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                dismiss_whats_new = true;
                                start_tour = true;
                            }

                            if ui
                                .tap_btn_with(&format!("{prefix}_wn_ok"), |ui| {
                                    ui.txt("Got It")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .center()
                                .grow(1.0)
                                .py(8.5)
                                .bg(crate::theme::tint_bg(accent, 65))
                                .hover_bg(crate::theme::tint_bg(accent, 98))
                                .bd(1.5, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                dismiss_whats_new = true;
                            }
                        })
                        .gap(8.0);
                    })
                    .w(card_w)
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

    if dismiss_whats_new {
        state.host.show_whats_new = false;
        actions.push(UiAction::DismissWhatsNew);
    }
    if start_tour {
        crate::onboarding::start_guided_tour(state);
        if prefix == "qm" {
            actions.push(UiAction::SwitchTourSurface {
                surface: String::from("main"),
            });
        }
    }
}

pub fn render_mod_update_modal(
    ui: &mut UiContext,
    state: &mut AppState,
    _accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) {
    let upd = state.host.update_status.clone();
    let card_w = if prefix == "qm" { 540.0 } else { 600.0 };
    let cur_v = if upd.current_version.is_empty() {
        env!("CARGO_PKG_VERSION")
    } else {
        upd.current_version.as_str()
    };
    let latest_v = if upd.latest_version.is_empty() {
        "latest"
    } else {
        upd.latest_version.as_str()
    };
    let notes = if upd.release_notes.trim().is_empty() {
        "A new release of LumenicMenu is available on GitHub."
    } else {
        upd.release_notes.as_str()
    };

    ui.zstack(|ui| {
        let _ = crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_upd_scrim_fx"),
            &format!("{prefix}_upd_scrim_hit"),
        );

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::BOLT, 18.0).fg(crate::theme::EMERALD);
                            ui.txt("LumenicMenu Update Available")
                                .sz(crate::theme::fs(15.5))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0);
                            ui.txt(&format!("v{cur_v} -> v{latest_v}"))
                                .sz(crate::theme::fs(11.5))
                                .bold()
                                .fg(crate::theme::EMERALD)
                                .px(8.0)
                                .py(3.5)
                                .bg(crate::theme::tint_bg(crate::theme::EMERALD, 32))
                                .bd(1.0, tint_alpha(crate::theme::EMERALD, 140))
                                .bevel_rounded(6.0, 1.0);
                        })
                        .align_center()
                        .gap(8.0);

                        if !upd.release_title.trim().is_empty() {
                            ui.txt(&upd.release_title)
                                .sz(crate::theme::fs(12.5))
                                .semibold()
                                .fg(TEXT_PRIMARY)
                                .wrap();
                        }

                        ui.scroll(&format!("{prefix}_upd_notes_scroll"), |ui| {
                            ui.txt(notes)
                                .sz(crate::theme::fs(11.0))
                                .fg(TEXT_MUTED)
                                .wrap();
                        })
                        .h(180.0)
                        .p(10.0)
                        .bg(card_inner_bg())
                        .bd(1.0, border_subtle())
                        .bevel_rounded(8.0, 1.3);

                        ui.row(|ui| {
                            if ui
                                .tap_btn_with(&format!("{prefix}_upd_page"), |ui| {
                                    ui.txt("Open Release Page")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(8.5)
                                .bg(crate::theme::tint_bg(crate::theme::EMERALD, 58))
                                .hover_bg(crate::theme::tint_bg(crate::theme::EMERALD, 92))
                                .bd(1.5, crate::theme::EMERALD)
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                actions.push(UiAction::OpenExternalUrl {
                                    url: upd.release_url.clone(),
                                });
                            }
                        })
                        .gap(8.0);

                        ui.row(|ui| {
                            if ui
                                .tap_btn_with(&format!("{prefix}_upd_skip"), |ui| {
                                    ui.txt("Skip This Version")
                                        .sz(crate::theme::fs(11.0))
                                        .semibold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_MUTED)
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(7.5)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                state.host.update_status.show_modal = false;
                                actions.push(UiAction::SkipUpdateVersion {
                                    version: upd.latest_version.clone(),
                                });
                            }

                            if ui
                                .tap_btn_with(&format!("{prefix}_upd_later"), |ui| {
                                    ui.txt("Remind Later")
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
                                .bd(1.0, border_subtle())
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                state.host.update_status.show_modal = false;
                                actions.push(UiAction::RemindUpdateLater);
                            }
                        })
                        .gap(8.0);
                    })
                    .w(card_w)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(24, 24, 24, 250))
                    .bd(1.5, crate::theme::EMERALD)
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

pub fn render_system_alert_modal(
    ui: &mut UiContext,
    alert: &crate::state::SystemAlertDto,
    accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) -> bool {
    let mut keep_open = true;
    let card_w = if prefix == "qm" { 500.0 } else { 560.0 };
    let is_confirm = alert.kind == "confirm";
    let border_col = if is_confirm { accent } else { crate::theme::AMBER };
    let title = if alert.title.trim().is_empty() {
        "System Message"
    } else {
        alert.title.as_str()
    };

    ui.zstack(|ui| {
        let _ = crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_sys_scrim_fx"),
            &format!("{prefix}_sys_scrim_hit"),
        );

        ui.col(|ui| {
            ui.col(|_| {}).grow(1.0);
            ui.row(|ui| {
                ui.col(|_| {}).grow(1.0);
                let mut card = ui
                    .col(|ui| {
                        ui.row(|ui| {
                            icons::icon(ui, icons::BELL, 17.0).fg(border_col);
                            ui.txt(title)
                                .sz(crate::theme::fs(15.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0)
                                .wrap();
                        })
                        .align_center()
                        .gap(8.0);

                        if !alert.message.trim().is_empty() {
                            ui.scroll(&format!("{prefix}_sys_msg_scroll"), |ui| {
                                ui.txt(&alert.message)
                                    .sz(crate::theme::fs(11.5))
                                    .fg(TEXT_PRIMARY)
                                    .wrap();
                            })
                            .max_h(220.0)
                            .p(10.0)
                            .bg(card_inner_bg())
                            .bd(1.0, border_subtle())
                            .bevel_rounded(8.0, 1.3);
                        }

                        ui.row(|ui| {
                            if is_confirm {
                                if ui
                                    .tap_btn_with(&format!("{prefix}_sys_cancel"), |ui| {
                                        ui.txt("Cancel")
                                            .sz(crate::theme::fs(11.5))
                                            .semibold()
                                            .align(TextAlign::Center)
                                            .fg(TEXT_PRIMARY)
                                            .grow(1.0);
                                    })
                                    .grow(1.0)
                                    .py(8.5)
                                    .bg(tile_idle_bg())
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, border_subtle())
                                    .bevel_rounded(6.5, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    keep_open = false;
                                    actions.push(UiAction::RespondSystemConfirm {
                                        id: alert.id,
                                        confirmed: false,
                                    });
                                }

                                if ui
                                    .tap_btn_with(&format!("{prefix}_sys_confirm"), |ui| {
                                        ui.txt("Confirm")
                                            .sz(crate::theme::fs(11.5))
                                            .bold()
                                            .align(TextAlign::Center)
                                            .fg(TEXT_PRIMARY)
                                            .grow(1.0);
                                    })
                                    .grow(1.0)
                                    .py(8.5)
                                    .bg(crate::theme::tint_bg(accent, 65))
                                    .hover_bg(crate::theme::tint_bg(accent, 98))
                                    .bd(1.5, border_subtle())
                                    .bevel_rounded(6.5, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    keep_open = false;
                                    actions.push(UiAction::RespondSystemConfirm {
                                        id: alert.id,
                                        confirmed: true,
                                    });
                                }
                            } else if ui
                                .tap_btn_with(&format!("{prefix}_sys_ok"), |ui| {
                                    ui.txt("OK")
                                        .sz(crate::theme::fs(11.5))
                                        .bold()
                                        .align(TextAlign::Center)
                                        .fg(TEXT_PRIMARY)
                                        .grow(1.0);
                                })
                                .grow(1.0)
                                .py(8.5)
                                .bg(crate::theme::tint_bg(border_col, 55))
                                .hover_bg(crate::theme::tint_bg(border_col, 88))
                                .bd(1.5, border_col)
                                .bevel_rounded(6.5, 1.3)
                                .clicked()
                            {
                                push_click(actions);
                                keep_open = false;
                                actions.push(UiAction::DismissSystemAlert { id: alert.id });
                            }
                        })
                        .gap(8.0);
                    })
                    .w(card_w)
                    .p(16.0)
                    .gap(10.0)
                    .bg(Color::rgba(24, 24, 24, 250))
                    .bd(1.5, border_col)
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
    keep_open
}

pub fn render_dropdown_modal(
    ui: &mut UiContext,
    dropdown: &crate::state::ActiveDropdown,
    accent: Color,
    actions: &mut Vec<UiAction>,
    prefix: &str,
) -> bool {
    let mut keep_open = true;
    let card_w = if prefix == "qm" { 400.0 } else { 440.0 };

    ui.zstack(|ui| {
        if crate::theme::modal_scrim(
            ui,
            &format!("{prefix}_dd_scrim_fx"),
            &format!("{prefix}_dd_scrim_hit"),
        ) {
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
                            icons::icon(ui, icons::CHEVRON_DOWN, 18.0).fg(accent);
                            ui.txt(&dropdown.title)
                                .sz(crate::theme::fs(14.0))
                                .bold()
                                .fg(TEXT_PRIMARY)
                                .grow(1.0)
                                .wrap();
                            if ui
                                .tap_btn_with(&format!("{prefix}_dd_close"), |ui| {
                                    icons::icon(ui, icons::CLOSE, 14.0).fg(TEXT_MUTED);
                                })
                                .center()
                                .p(5.0)
                                .bg(tile_idle_bg())
                                .hover_bg(tile_idle_hover())
                                .bd(1.0, border_subtle())
                                .bevel_rounded(5.0, 1.0)
                                .clicked()
                            {
                                push_click(actions);
                                keep_open = false;
                            }
                        })
                        .align_center()
                        .gap(8.0);

                        let row_est = crate::theme::fs(11.5) + 25.0;
                        let list_h = ((dropdown.options.len() as f32) * row_est).clamp(44.0, 340.0);
                        ui.scroll(&format!("{prefix}_dd_scroll"), |ui| {
                            for (idx, opt) in dropdown.options.iter().enumerate() {
                                if ui
                                    .tap_btn_with(&format!("{prefix}_dd_opt_{idx}"), |ui| {
                                        ui.row(|ui| {
                                            ui.txt(&opt.label)
                                                .sz(crate::theme::fs(11.5))
                                                .semibold()
                                                .fg(if opt.selected {
                                                    TEXT_PRIMARY
                                                } else {
                                                    TEXT_MUTED
                                                })
                                                .grow(1.0)
                                                .wrap();
                                            if opt.selected {
                                                icons::icon(ui, icons::CHECK, 14.0).fg(accent);
                                            }
                                        })
                                        .align_center()
                                        .gap(8.0)
                                        .grow(1.0);
                                    })
                                    .w_frac(1.0)
                                    .px(10.0)
                                    .py(7.5)
                                    .bg(if opt.selected {
                                        crate::theme::tint_bg(accent, 48)
                                    } else {
                                        tile_idle_bg()
                                    })
                                    .hover_bg(tile_idle_hover())
                                    .bd(1.0, if opt.selected { tint_alpha(accent, 175) } else { border_subtle() })
                                    .bevel_rounded(6.5, 1.3)
                                    .clicked()
                                {
                                    push_click(actions);
                                    actions.push(opt.action.clone());
                                    keep_open = false;
                                }
                            }
                        })
                        .w_frac(1.0)
                        .h(list_h)
                        .gap(5.0);
                    })
                    .w(card_w)
                    .p(14.0)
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
    keep_open
}
