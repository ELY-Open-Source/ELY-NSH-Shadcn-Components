//! The components run headless on a phone: a module per component, plus themes and conventions.

mod action_sheet;
mod activity_log;
mod address_form;
mod agenda_view;
mod alert;
mod alert_dialog;
mod analog_gauge;
mod anchor;
mod app_switcher;
mod arpeggiator_panel;
mod aspect_ratio;
mod attachment_bar;
mod audio_player;
mod avatar;
mod avatar_group;
mod back_button;
mod badge;
mod banner;
mod bar_chart;
mod barcode;
mod bare;
mod battery_gauge;
mod blank;
mod blank_data;
mod blank_editors;
mod blank_forms;
mod blank_hardware;
mod blank_media;
mod blank_layers;
mod blank_nav;
mod blockquote;
mod box_plot;
mod bpm_display;
mod breadcrumb;
mod button;
mod button_group;
mod calendar;
mod call_controls;
mod callout;
mod camera_capture;
mod candlestick_chart;
mod caption;
mod card;
mod card_grid;
mod carousel;
mod cascader;
mod chart_legend;
mod chart_tooltip;
mod chat_thread;
mod changing_editors;
mod changing_hardware;
mod changing_data;
mod changing_layers;
mod changing_nav;
mod checkbox;
mod checkbox_group;
mod chip_select;
mod chord_pad;
mod clear;
mod clip_launcher;
mod clock_display;
mod coachmark;
mod code;
mod code_block;
mod code_editor;
mod color_picker;
mod color_swatch_picker;
mod combobox;
mod command_palette;
mod comment_thread;
mod comparison;
mod composer;
mod consent_form;
mod conventions;
mod conversation_list;
mod copy_button;
mod countdown;
mod counter;
mod crossfader;
mod curve_editor;
mod data_table;
mod date_picker;
mod description_list;
mod device_panel;
mod dialog;
mod diff_viewer;
mod disabled_touch;
mod divider;
mod dock_layout;
mod dot_matrix_display;
mod drawer;
mod dropdown_menu;
mod dropzone;
mod drum_pad;
mod dual_knob;
mod dynamic_field_list;
mod editable_table;
mod emoji_picker;
mod emptied_forms;
mod empty_state;
mod endless_encoder;
mod envelope_editor;
mod eq_curve;
mod fader;
mod fader_bank;
mod feed;
mod field_set;
mod file_browser;
mod file_card;
mod file_list;
mod file_preview;
mod file_upload;
mod filter_bar;
mod filter_curve;
mod filter_panel;
mod find_replace;
mod form;
mod form_field;
mod form_section;
mod form_wizard;
mod formula_input;
mod frame;
mod fullscreen_modal;
mod funnel_chart;
mod gantt_chart;
mod gauge_chart;
mod goniometer;
mod grid_label_strip;
mod hamburger_menu;
mod harness;
mod heading;
mod heatmap;
mod held_data;
mod hidden_forms;
mod highlight;
mod hold_button;
mod hover_card;
mod icon;
mod icon_button;
mod icon_picker;
mod image;
mod image_compare;
mod image_cropper;
mod image_gallery;
mod image_uploader;
mod indicator;
mod infinite_scroll;
mod inline_confirm;
mod inline_edit;
mod input_affix;
mod inspector;
mod invite_dialog;
mod jog_wheel;
mod json_viewer;
mod kanban;
mod kbd;
mod key_cap;
mod key_value_editor;
mod keyboard;
mod keyboard_shortcut_help;
mod keyboard_toolbar;
mod knob;
mod kpi_strip;
mod label;
mod large_title_header;
mod lcd_readout;
mod led_bar;
mod led_indicator;
mod led_ring;
mod lfo_shape;
mod lightbox;
mod line_chart;
mod link;
mod list;
mod list_box;
mod loading_button;
mod log_viewer;
mod login_form;
mod logo;
mod loop_brace;
mod markdown_editor;
mod masked_input;
mod media_controls;
mod mega_menu;
mod mention_input;
mod menu;
mod menu_bar;
mod menu_item;
mod message_bubble;
mod metronome;
mod mini_player;
mod mode_selector;
mod module_rack;
mod mono_readout;
mod month_picker;
mod multi_select;
mod nav_bar;
mod nav_item;
mod navigation_rail;
mod node_editor;
mod notification;
mod notification_center;
mod number_display;
mod number_field;
mod onboarding_pager;
mod oscilloscope;
mod otp_input;
mod overlay;
mod pad_grid;
mod page_dots;
mod page_indicator_leds;
mod pagination;
mod panel;
mod parameter_readout;
mod password_field;
mod patch_bay;
mod patch_cable;
mod pattern_grid;
mod payment_card_form;
mod pdf_viewer;
mod peak_meter;
mod piano_roll;
mod picker_wheel;
mod pie_chart;
mod pivot_table;
mod playback_speed;
mod playlist;
mod popover;
mod power_toggle;
mod preferences_window;
mod presence_avatars;
mod progress_bar;
mod progress_ring;
mod property_grid;
mod pull_to_refresh;
mod push_encoder;
mod qr_code;
mod query_builder;
mod radar_chart;
mod radio_group;
mod rating;
mod reaction_bar;
mod relative_time;
mod rich_text_editor;
mod rocker_switch;
mod sample_slicer;
mod sankey_chart;
mod scatter_chart;
mod scroll_area;
mod scrubbable_number;
mod scrubber;
mod search_bar;
mod search_field;
mod segment_display;
mod segmented_control;
mod segmented_nav;
mod select;
mod share_sheet;
mod shift_key;
mod side_bar;
mod signal_bars;
mod signature_pad;
mod signup_form;
mod silkscreen_label;
mod skeleton;
mod skip_link;
mod slash_menu;
mod slider;
mod song_arranger;
mod sort_menu;
mod spacer;
mod sparkline;
mod spectrum_analyzer;
mod spinner;
mod split_button;
mod split_pane;
mod spotlight;
mod spreadsheet_grid;
mod stack;
mod stat_card;
mod status_bar;
mod status_dot;
mod step_indicator;
mod step_sequencer;
mod stepped_knob;
mod steps_nav;
mod sticky_header;
mod subtitle_track;
mod survey_question;
mod swing_control;
mod swipe_actions;
mod switch;
mod tab;
mod tab_bar;
mod tabbed_document;
mod table_of_contents;
mod tabs;
mod tag;
mod tag_input;
mod tape_counter;
mod tape_reel;
mod tempo_tap;
mod tight_hardware;
mod terminal_view;
mod text;
mod text_area;
mod text_field;
mod theme;
mod thumbnail;
mod tight;
mod time_picker;
mod timeline;
mod timezone_picker;
mod toast;
mod toggle_button;
mod toggle_chip;
mod toggle_lever;
mod toolbar;
mod tooltip;
mod touch_strip;
mod tour;
mod transfer_list;
mod transport_key;
mod tray_menu;
mod tree_select;
mod tree_table;
mod treemap;
mod tri_state_checkbox;
mod truncate;
mod typing_indicator;
mod upload_progress;
mod user_card;
mod validation_summary;
mod video_frame;
mod video_grid;
mod video_player;
mod volume_control;
mod vu_meter;
mod waveform;
mod week_view;
mod whiteboard_canvas;
mod window_controls;
mod window_title_bar;
mod xy_pad;

use std::sync::{Arc, Mutex};

use std::time::{Duration, SystemTime};

use nsh_core::{MountBatch, MountItem, Size, element::{Component, Root}, platform::{ColorScheme, Idiom, Os}, prelude::*, time::Clock};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

use harness::*;

/// The phone-sized surface the tests render on.
const SCREEN: Size<Points> = Size { width: Points(390.0), height: Points(844.0) };

/// The mount items an app sent.
type Seen = Arc<Mutex<Vec<MountItem>>>;

/// `C` rendered headless on a phone-sized surface in the neutral theme, its mount items recorded.
fn start<C: Component>() -> (Headless, Seen)
where
    C::Props: Default,
{
    start_on::<C>(Clock::system())
}

/// [`start`] on a phone `wide`.
fn start_wide<C: Component>(wide: Points) -> (Headless, Seen)
where
    C::Props: Default,
{
    start_in::<C>(Clock::system(), Size { width: wide, ..SCREEN })
}

/// [`start`] on `clock`: a manual one moves only as the test says.
fn start_on<C: Component>(clock: Clock) -> (Headless, Seen)
where
    C::Props: Default,
{
    start_in::<C>(clock, SCREEN)
}

/// [`start_on`] a phone of the size `viewport`.
fn start_in<C: Component>(clock: Clock, viewport: Size<Points>) -> (Headless, Seen)
where
    C::Props: Default,
{
    let (mut app, seen) = launch::<C>(clock.clone(), viewport);
    let module = std::any::type_name::<C>().split("::").nth(1).unwrap_or_default();
    let short = short_targets(&seen.lock().unwrap());
    assert!(short.is_empty(), "touch targets under {:?} on a phone: {short:?}", ely_nsh_shadcn::tokens::size::TOUCH_MIN);
    let crowded = crowded_touches(&app, &seen.lock().unwrap());
    assert!(crowded.is_empty(), "touch targets left under {:?} by another over them: {crowded:?}", ely_nsh_shadcn::tokens::size::TOUCH_MIN);
    let (mut closed, far) = lacking(&app, &seen.lock().unwrap());
    if !far.is_empty() {
        // Others of it are walked, as the keys change it, on a clock that no key waits for; an editor keeps Tab, so what is before one is walked to from the front.
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs_f64(clock.unix_ms() / 1000.0);
        let walked = |tab| {
            let (mut twin, its) = launch::<C>(Clock::manual(now), viewport);
            closed_controls(&mut twin, &its, tab)
        };
        closed = walked("shift+tab");
        if !closed.is_empty() {
            let front = walked("tab");
            closed.retain(|c| front.contains(c));
        }
    }
    // Delete on the box presses its clear button, as `date_picker::delete_empties_it` shows.
    closed.retain(|c| module != "date_picker" || !c.ends_with("Button Some(\"clear date\") has no keyboard"));
    assert!(closed.is_empty(), "controls without a role, a name or the keyboard: {closed:?}");
    let past = past_width(&app, &seen.lock().unwrap(), viewport.width);
    assert!(past.is_empty(), "views past a phone's edges: {past:?}");
    let broken = broken_words(&app);
    assert!(broken.is_empty(), "words cut or broken across lines: {broken:?}");
    let rebuilt = restyle_rebuilds(&mut app, &seen);
    assert!(rebuilt.is_empty(), "a theme or appearance switch created or removed views: {rebuilt:?}");
    (app, seen)
}

/// `C` rendered headless on `clock` in `viewport`, its mount items recorded, nothing checked.
fn launch<C: Component>(clock: Clock, viewport: Size<Points>) -> (Headless, Seen)
where
    C::Props: Default,
{
    let root = Root::of::<C>().tokens(ely_nsh_shadcn::theme::tokens("neutral").unwrap());
    let config = EngineConfig { viewport, clock, ..EngineConfig::new(root) };
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    assert!(app.settle(), "the app never settled");
    (app, seen)
}

/// `C` rendered headless as in a desktop browser, in the neutral theme: the desktop layout, which an app reads at its first render.
fn start_desktop<C: Component>() -> Headless
where
    C::Props: Default,
{
    let root = Root::of::<C>().tokens(ely_nsh_shadcn::theme::tokens("neutral").unwrap());
    let mut config = EngineConfig { viewport: SCREEN, ..EngineConfig::new(root) };
    (config.environment.os, config.environment.idiom) = (Os::Web, Idiom::Desktop);
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    assert!(app.settle(), "the app never settled");
    app
}

/// The views a theme or appearance switch and back created or removed; the items the switches sent are dropped.
fn restyle_rebuilds(app: &mut Headless, seen: &Seen) -> Vec<(&'static str, MountItem)> {
    let mark = seen.lock().unwrap().len();
    let mut rebuilt = vec![];
    let switches: [(&str, &dyn Fn(&mut Headless)); 4] = [
        ("theme", &|app| app.engine().control().set_tokens(Some(ely_nsh_shadcn::theme::tokens("blue").unwrap()))),
        ("theme back", &|app| app.engine().control().set_tokens(None)),
        ("dark", &|app| app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark).unwrap()),
        ("light", &|app| app.set_environment("light", |e| e.color_scheme = ColorScheme::Light).unwrap()),
    ];
    for (name, switch) in switches {
        let from = seen.lock().unwrap().len();
        switch(app);
        assert!(app.settle(), "the app never settled after the {name} switch");
        rebuilt.extend(seen.lock().unwrap()[from..].iter().filter(|i| matches!(i, MountItem::Create { .. } | MountItem::Remove { .. } | MountItem::Delete { .. })).map(|i| (name, i.clone())));
    }
    seen.lock().unwrap().truncate(mark);
    rebuilt
}
