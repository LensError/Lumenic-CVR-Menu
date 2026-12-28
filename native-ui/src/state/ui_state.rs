use std::collections::{HashMap, HashSet};

use lumenic::{Rect, TextEditState};

use super::actions::UiAction;
use super::dtos::{AUDIO_CHANNELS, AUDIO_DEFAULT_LEVELS};
use super::host::HostStateSnapshot;
use super::textures::SurfaceTextureCache;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MainNavEntry {
    Tab(String),
    ContentDetail {
        tab: String,
        kind: String,
        id: String,
    },
    InstanceDetail {
        tab: String,
        instance_id: String,
    },
    UserDetail {
        tab: String,
        user_id: String,
        detail_tab: usize,
    },
    GroupDetail {
        tab: String,
        group_id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OnboardingStage {
    #[default]
    Inactive,
    Language,
    WelcomeDisclaimer,
    QuickSettings,
    TourOffer,
    SpotlightTour(usize),
}

#[derive(Debug, Clone)]
pub struct DropdownOption {
    pub label: String,
    pub action: UiAction,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct ActiveDropdown {
    pub title: String,
    pub options: Vec<DropdownOption>,
}

#[derive(Debug, Clone, Default)]
pub struct FloatingTooltipState {
    pub text: String,
    pub width: f32,
}

/// Local UI state for the Phase 3A Main Menu Shell & Home Dashboard.
pub struct MainMenuState {
    pub active_tab: String,
    pub last_open_seq: u32,
    pub nav_history: Vec<MainNavEntry>,
    pub info_tab: usize,    // 0 = Game Info, 1 = Instance Info
    pub info_modal_open: bool,
    pub calendar_modal_open: bool,
    pub calendar_view_year: i32,
    pub calendar_view_month: u8,
    pub leaflet_tab: usize, // 0 = Online Friends, 1 = Active Worlds
    /// Home Inbox segment: 0 = Notifications, 1 = Activity; None follows whether notifications exist.
    pub home_inbox_tab: Option<usize>,
    pub quit_confirm: bool,
    pub leave_confirm: bool,
    pub exit_menu_open: bool,
    /// Header search scope: true = global search even on pages that offer a page filter.
    pub search_everywhere: bool,
    /// Tab the header search text was last rendered on, used to drop stale page filters on tab change.
    pub search_scope_tab: String,
    pub ext_tabs_hint_dismissed: bool,
    pub go_home_confirm: bool,
    pub safety_confirm_action: String,
    pub group_edit_id: String,
    pub group_detail_tab: usize, // 0 = Overview, 1 = Members, 2 = Manage (staff only)
    pub group_manage_members_mode: bool,
    pub group_name_input: TextEditState,
    pub group_desc_input: TextEditState,
    pub group_member_search: TextEditState,
    pub group_member_role_filter: String,
    pub group_selected_members: HashSet<String>,
    pub group_mass_confirm: bool,
    pub group_invite_modal_open: bool,
    pub group_invite_group_id: String,
    pub group_invite_tab: usize, // 0 = In Instance, 1 = Friends
    pub group_invite_filter: TextEditState,
    pub group_invited_ids: HashSet<String>,
    pub search_input: TextEditState,
    pub mm_root_rect: Option<[f32; 4]>,
    pub uix_selected_category: String,
    pub uix_search_input: TextEditState,
    pub uix_sliders: HashMap<String, (f32, f32)>,
    pub uix_text_inputs: HashMap<String, (TextEditState, String)>,
    pub cb_last_revisions: HashMap<String, i32>,
    pub cb_load_more_requested_page: HashMap<String, (i32, i32)>,
    pub cb_auto_loaded: HashSet<String>,
    pub search_filter_kind: String,
    pub friends_filter: usize, // 0 = Online, 1 = All, 2 = Offline
    pub user_detail_tab: usize, // 0 = Overview, 1 = Badges, 2 = Groups, 3 = Content
    pub user_content_tab: usize, // 0 = Avatars, 1 = Worlds, 2 = Props
    pub user_note_user_id: String,
    pub user_note_input: TextEditState,
    pub profile_edit_user_id: String,
    pub profile_pronouns_input: TextEditState,
    pub profile_bio_input: TextEditState,
    pub profile_editing: bool,
    pub discover_tab: usize,    // 0 = Random Worlds, 1 = Random Avatars, 2 = Random Props
    pub messages_filter: String,
    pub settings_tab: usize,
    pub lumenic_sub_tab: usize, // 0 = General, 1 = Colors, 2 = HUD, 3 = Quick Menu, 4 = Updates
    pub safety_sub_tab: usize, // 0 = Avatar Filters, 1 = Prop Filters
    pub legal_sub_tab: usize,  // 0 = Support, 1 = ToS, 2 = Behaviour, 3 = Content, 4 = Privacy
    pub legal_requested_docs: Vec<String>,
    pub settings_sliders: HashMap<String, (f32, i32)>,
    pub settings_float_sliders: HashMap<String, (f32, f32)>,
    pub avatar_sliders: HashMap<String, (f32, f32)>,
    pub avatar_inputs: HashMap<String, (TextEditState, f32)>,
    pub aas_profile_edit_mode: bool,
    pub aas_profile_editor_target: String,
    pub aas_new_profile_input: TextEditState,
    pub aas_preview_rect: Option<[f32; 4]>,
    pub aas_preview_dragging: bool,
    pub aas_last_preview_sync: Option<[f32; 4]>,
    pub aas_preview_target: String,
    pub aas_preview_rendered: bool,
    pub world_pano_enabled: bool,
    pub last_nav_seq: u32,
    pub hovered_tooltip: String,
    pub tooltip_layout: FloatingTooltipState,
    pub mm_tools_reorder_mode: bool,
    pub mm_tools_reorder_selected: Option<usize>,
    pub active_dropdown: Option<ActiveDropdown>,
    pub locale_picker_fonts_requested: bool,
    pub onboarding_stage: OnboardingStage,
    pub onboarding_quick_page: usize,
    pub onboarding_auto_started: bool,
    pub spotlight_rects: HashMap<&'static str, Rect>,
    pub share_modal_open: bool,
    pub share_modal_content_id: String,
    pub share_picker_tab: usize, // 0 = In Instance, 1 = Friends
    pub share_filter_input: TextEditState,
    pub release_share_confirm: bool,
    pub cb_manage_categories: bool,
    pub cb_create_cat_kind: Option<String>,
    pub cb_create_cat_input: TextEditState,
    pub cb_delete_cat_confirm: Option<(String, String, String)>,
    pub cb_cat_picker_open: bool,
    pub cb_cat_picker_content_id: String,
    pub cb_cat_picker_filter: TextEditState,
    /// Content detail page foldouts/popover; reset whenever `det_ui_id` stops matching the open detail.
    pub det_ui_id: String,
    pub det_desc_expanded: bool,
    pub det_desc_overflow: bool,
    pub det_details_open: bool,
    pub det_inst_opts_open: bool,
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {
            active_tab: String::from("home"),
            last_open_seq: 0,
            nav_history: Vec::new(),
            info_tab: 0,
            info_modal_open: false,
            calendar_modal_open: false,
            calendar_view_year: 0,
            calendar_view_month: 0,
            leaflet_tab: 0,
            home_inbox_tab: None,
            quit_confirm: false,
            leave_confirm: false,
            exit_menu_open: false,
            search_everywhere: false,
            search_scope_tab: String::new(),
            ext_tabs_hint_dismissed: false,
            go_home_confirm: false,
            safety_confirm_action: String::new(),
            group_edit_id: String::new(),
            group_detail_tab: 0,
            group_manage_members_mode: false,
            group_name_input: TextEditState::new(),
            group_desc_input: TextEditState::new(),
            group_member_search: TextEditState::new(),
            group_member_role_filter: String::from("all"),
            group_selected_members: HashSet::new(),
            group_mass_confirm: false,
            group_invite_modal_open: false,
            group_invite_group_id: String::new(),
            group_invite_tab: 0,
            group_invite_filter: TextEditState::new(),
            group_invited_ids: HashSet::new(),
            search_input: TextEditState::new(),
            mm_root_rect: None,
            uix_selected_category: String::new(),
            uix_search_input: TextEditState::new(),
            uix_sliders: HashMap::new(),
            uix_text_inputs: HashMap::new(),
            cb_last_revisions: HashMap::new(),
            cb_load_more_requested_page: HashMap::new(),
            cb_auto_loaded: HashSet::new(),
            search_filter_kind: String::from("all"),
            friends_filter: 0,
            user_detail_tab: 0,
            user_content_tab: 0,
            user_note_user_id: String::new(),
            user_note_input: TextEditState::new(),
            profile_edit_user_id: String::new(),
            profile_pronouns_input: TextEditState::new(),
            profile_bio_input: TextEditState::new(),
            profile_editing: false,
            discover_tab: 0,
            messages_filter: String::from("all"),
            settings_tab: 0,
            lumenic_sub_tab: 0,
            safety_sub_tab: 0,
            legal_sub_tab: 0,
            legal_requested_docs: Vec::new(),
            settings_sliders: HashMap::new(),
            settings_float_sliders: HashMap::new(),
            avatar_sliders: HashMap::new(),
            avatar_inputs: HashMap::new(),
            aas_profile_edit_mode: false,
            aas_profile_editor_target: String::new(),
            aas_new_profile_input: TextEditState::new(),
            aas_preview_rect: None,
            aas_preview_dragging: false,
            aas_last_preview_sync: None,
            aas_preview_target: String::new(),
            aas_preview_rendered: false,
            world_pano_enabled: true,
            last_nav_seq: 0,
            hovered_tooltip: String::new(),
            tooltip_layout: FloatingTooltipState::default(),
            mm_tools_reorder_mode: false,
            mm_tools_reorder_selected: None,
            active_dropdown: None,
            locale_picker_fonts_requested: false,
            onboarding_stage: OnboardingStage::Inactive,
            onboarding_quick_page: 0,
            onboarding_auto_started: false,
            spotlight_rects: HashMap::new(),
            share_modal_open: false,
            share_modal_content_id: String::new(),
            share_picker_tab: 0,
            share_filter_input: TextEditState::new(),
            release_share_confirm: false,
            cb_manage_categories: false,
            cb_create_cat_kind: None,
            cb_create_cat_input: TextEditState::new(),
            cb_delete_cat_confirm: None,
            cb_cat_picker_open: false,
            cb_cat_picker_content_id: String::new(),
            cb_cat_picker_filter: TextEditState::new(),
            det_ui_id: String::new(),
            det_desc_expanded: false,
            det_desc_overflow: false,
            det_details_open: false,
            det_inst_opts_open: false,
        }
    }
}

/// Local UI state for the Quick Menu & UILib bridge.
pub struct QuickMenuState {
    pub go_home_confirm: bool,
    /// Per-channel slider shadow, last host value seen, and volume to restore on unmute.
    pub audio_sliders: [f32; AUDIO_CHANNELS],
    pub audio_last_host: [i32; AUDIO_CHANNELS],
    pub audio_saved: [i32; AUDIO_CHANNELS],
    pub focus_distance_slider: f32,
    pub focus_outside_slider: f32,
    pub focus_last_host: (i32, i32),
    /// UILib tab id of CVR's Audio page (empty when the game has none).
    pub audio_tab_id: String,
    /// Per-element UILib slider shadow values (element_id -> (current, last_synced_host)).
    pub uilib_sliders: HashMap<String, (f32, f32)>,
    /// Number input modal state.
    pub modal_number_edit: TextEditState,
    pub modal_number_revision: u64,
    pub modal_number_error: String,
    /// Logical [x, y, w, h] of the Quick Menu root container for framing the menu-wide glow shader.
    pub qm_root_rect: Option<[f32; 4]>,
    /// Whether the clickable FPS / System Info telemetry modal popout is open.
    pub show_info_modal: bool,
    /// Whether the clickable Clock & Calendar popout modal is open.
    pub show_calendar_modal: bool,
    pub calendar_view_year: i32,
    pub calendar_view_month: u8,
    /// Logical [x, y, w, h] of the bottom UILib tab strip hscroll for touch-drag panning.
    pub tab_strip_rect: Option<[f32; 4]>,
    pub avatar_preview_rect: Option<[f32; 4]>,
    pub avatar_preview_dragging: bool,
    pub last_avatar_preview_sync: Option<[f32; 4]>,
    pub avatar_preview_target: String,
    pub avatar_preview_rendered: bool,
    pub hovered_tooltip: String,
    pub tooltip_layout: FloatingTooltipState,
    pub qm_reorder_mode: bool,
    pub qm_actions_collapsed: bool,
    pub qm_reorder_selected: Option<usize>,
    pub qm_pinned_filter: usize, // 0 = All, 1 = Avatars, 2 = Worlds, 3 = Props
    pub qm_pinned_edit: bool,
    pub qm_presets_open: bool,
    pub qm_world_modal: Option<(String, String)>, // (world_id, world_name)
    pub spotlight_rects: HashMap<&'static str, Rect>,
}

impl Default for QuickMenuState {
    fn default() -> Self {
        Self {
            go_home_confirm: false,
            audio_sliders: AUDIO_DEFAULT_LEVELS.map(|v| v as f32),
            audio_last_host: AUDIO_DEFAULT_LEVELS,
            audio_saved: AUDIO_DEFAULT_LEVELS,
            focus_distance_slider: 2.0,
            focus_outside_slider: 10.0,
            focus_last_host: (20, 10),
            audio_tab_id: String::new(),
            uilib_sliders: HashMap::new(),
            modal_number_edit: TextEditState::new(),
            modal_number_revision: 0,
            modal_number_error: String::new(),
            qm_root_rect: None,
            show_info_modal: false,
            show_calendar_modal: false,
            calendar_view_year: 0,
            calendar_view_month: 0,
            tab_strip_rect: None,
            avatar_preview_rect: None,
            avatar_preview_dragging: false,
            last_avatar_preview_sync: None,
            avatar_preview_target: String::new(),
            avatar_preview_rendered: false,
            hovered_tooltip: String::new(),
            tooltip_layout: FloatingTooltipState::default(),
            qm_reorder_mode: false,
            qm_actions_collapsed: false,
            qm_reorder_selected: None,
            qm_pinned_filter: 0,
            qm_pinned_edit: false,
            qm_presets_open: false,
            qm_world_modal: None,
            spotlight_rects: HashMap::new(),
        }
    }
}

pub struct ExtTextInputSlot {
    pub edit: TextEditState,
    pub last_host: String,
    pub last_sent: String,
    pub was_focused: bool,
    pub last_ext_rev: u64,
    pub awaiting_submit_sync: bool,
}

impl ExtTextInputSlot {
    pub fn new(initial: &str) -> Self {
        Self {
            edit: TextEditState::with_text(initial),
            last_host: initial.to_owned(),
            last_sent: initial.to_owned(),
            was_focused: false,
            last_ext_rev: 0,
            awaiting_submit_sync: false,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ButtonGestureState {
    pub left_down: bool,
    pub prev_left_down: bool,
    pub frame_dt: f32,
    pub active_id: String,
    pub elapsed_secs: f32,
    pub triggered: bool,
    pub suppress_click_id: String,
    pub charging_this_frame: bool,
    pub started_sound_emitted: bool,
    pub pending_sound: Option<&'static str>,
    pub button_feedback: HashMap<String, (String, f32)>,
}

impl ButtonGestureState {
    pub fn begin_frame(&mut self, left_down: bool, dt_secs: f32) {
        self.prev_left_down = self.left_down;
        self.left_down = left_down;
        self.frame_dt = dt_secs.clamp(0.0, 0.25);
        self.charging_this_frame = false;

        if !self.button_feedback.is_empty() && self.frame_dt > 0.0 {
            self.button_feedback.retain(|_, (_, rem)| {
                *rem -= self.frame_dt;
                *rem > 0.0
            });
        }

        if !left_down {
            self.active_id.clear();
            self.elapsed_secs = 0.0;
            self.triggered = false;
            self.started_sound_emitted = false;
            // Keep suppress_click_id alive only for the single release frame (true -> false).
            if !self.prev_left_down {
                self.suppress_click_id.clear();
            }
        }
    }

    pub fn end_frame(&mut self) {
        if self.left_down && !self.charging_this_frame && !self.triggered {
            self.active_id.clear();
            self.elapsed_secs = 0.0;
            self.started_sound_emitted = false;
        }
    }

    pub fn needs_redraw(&self) -> bool {
        (self.left_down && self.charging_this_frame && !self.triggered)
            || !self.button_feedback.is_empty()
    }

    pub fn set_feedback(&mut self, widget_id: &str, label: &str, duration_secs: f32) {
        self.button_feedback.insert(
            widget_id.to_owned(),
            (label.to_owned(), duration_secs.clamp(0.4, 5.0)),
        );
    }

    pub fn feedback_label(&self, widget_id: &str) -> Option<&str> {
        self.button_feedback.get(widget_id).map(|(lbl, _)| lbl.as_str())
    }

    pub fn is_charging(&self, widget_id: &str) -> bool {
        self.left_down
            && !self.triggered
            && self.active_id == widget_id
            && self.elapsed_secs > crate::widgets::LONG_PRESS_GRACE_SECS
    }
}

/// Complete pure-Rust UI state shared between Main Menu and Quick Menu renderers.
#[derive(Default)]
pub struct AppState {
    pub host: HostStateSnapshot,
    pub extensions: crate::ext::ExtensionsSnapshot,
    pub extensions_rev: u64,
    pub main_menu: MainMenuState,
    pub quick: QuickMenuState,
    pub main_gestures: ButtonGestureState,
    pub quick_gestures: ButtonGestureState,
    pub main_textures: SurfaceTextureCache,
    pub quick_textures: SurfaceTextureCache,
    pub ext_sliders: HashMap<String, (f32, f32, f32)>,
    pub ext_text_inputs: HashMap<String, ExtTextInputSlot>,
    pub ext_scroll_counts: HashMap<String, usize>,
}

impl AppState {
    pub fn gesture_state(&self, surface_id: u32) -> &ButtonGestureState {
        if surface_id == 0 {
            &self.main_gestures
        } else {
            &self.quick_gestures
        }
    }

    pub fn gesture_state_mut(&mut self, surface_id: u32) -> &mut ButtonGestureState {
        if surface_id == 0 {
            &mut self.main_gestures
        } else {
            &mut self.quick_gestures
        }
    }
}

