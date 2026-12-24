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

use nsh_core::{AccessibilityRole, ApproxTextEngine, AttributedText, EdgeInsets, EventKind, MountBatch, MountItem, NodeId, Size, TextEngine, TextSpan, ViewKind, animation::AnimationProp, element::{Component, Root}, platform::{ColorScheme, Idiom, Os}, prelude::*, time::Clock};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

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
    let root = Root::of::<C>().tokens(ely_nsh_shadcn::theme::tokens("neutral").unwrap());
    let config = EngineConfig { viewport, clock, ..EngineConfig::new(root) };
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    app.observe(move |_: &str, batch: &MountBatch| log.lock().unwrap().extend(batch.items.iter().cloned()));
    app.first_render().unwrap();
    assert!(app.settle(), "the app never settled");
    let module = std::any::type_name::<C>().split("::").nth(1).unwrap_or_default();
    let short = short_targets(&seen.lock().unwrap());
    assert!(short.is_empty(), "touch targets under {:?} on a phone: {short:?}", ely_nsh_shadcn::tokens::size::TOUCH_MIN);
    let mut closed = closed_controls(&app, &seen.lock().unwrap());
    // Delete on the box presses its clear button, as `date_picker::delete_empties_it` shows.
    closed.retain(|c| module != "date_picker" || c != "Button Some(\"clear date\") has no keyboard");
    assert!(closed.is_empty(), "controls without a role, a name or the keyboard: {closed:?}");
    let past = past_width(&app, &seen.lock().unwrap(), viewport.width);
    assert!(past.is_empty(), "views past a phone's edges: {past:?}");
    let broken = broken_words(&app);
    assert!(broken.is_empty(), "words cut or broken across lines: {broken:?}");
    let rebuilt = restyle_rebuilds(&mut app, &seen);
    assert!(rebuilt.is_empty(), "a theme or appearance switch created or removed views: {rebuilt:?}");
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

/// Role, label and reach of the views with a hit slop and of all that take presses, where a touch reaches less than `TOUCH_MIN` of them and of any view inside them.
fn short_targets(items: &[MountItem]) -> Vec<(String, Size<Points>)> {
    let mut ids: Vec<NodeId> = items.iter().filter_map(|item| match item {
        MountItem::ViewProps { id, .. } | MountItem::Events { id, .. } => Some(*id),
        _ => None,
    }).collect();
    ids.sort_unstable();
    ids.dedup();
    let accessibility = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.accessibility.clone()),
        _ => None,
    });
    // A slider's thumb also moves by a touch on the track around it.
    let held = |id: NodeId| match accessibility(id) {
        Some(a) if a.role == AccessibilityRole::Adjustable => std::iter::successors(parent_of(items, id), |&up| parent_of(items, up)).find(|&up| listens(items, up, EventKind::Touch)).unwrap_or(id),
        _ => id,
    };
    let min = ely_nsh_shadcn::tokens::size::TOUCH_MIN;
    ids.into_iter()
        .filter(|&id| (listens(items, id, EventKind::Press) || slop_of(items, id) != EdgeInsets::default()) && attached(items, id))
        .filter(|&id| frame_of(items, id).is_some_and(|f| f.size.width > px(0.0) && f.size.height > px(0.0)))
        .map(|id| (id, reach(items, held(id))))
        .filter(|(_, size)| size.width > px(0.0) && size.height > px(0.0))
        .filter(|(_, size)| size.width < min - px(0.01) || size.height < min - px(0.01))
        .filter(|&(id, _)| !inside(items, id).into_iter().any(|d| attached(items, d) && frame_of(items, d).is_some() && reach(items, d).width >= min - px(0.01) && reach(items, d).height >= min - px(0.01)))
        .map(|(id, size)| (accessibility(id).map(|a| format!("{:?} {:?}", a.role, a.label)).unwrap_or_default(), size))
        .collect()
}

/// The adjustable views a screen reader cannot read the value of, reads nothing for or cannot step.
fn stuck_adjustables(items: &[MountItem]) -> Vec<String> {
    let mut last = std::collections::BTreeMap::new();
    for item in items {
        if let MountItem::ViewProps { id, props } = item {
            last.insert(*id, props.accessibility.clone());
        }
    }
    last.into_values().filter(|a| a.role == AccessibilityRole::Adjustable && (a.actions.is_empty() || a.value.as_ref().is_none_or(|v| v.text.as_ref().is_some_and(|t| t.trim().is_empty())))).map(|a| format!("{:?}", a.label)).collect()
}

/// Whether view `id` listens to `kind`.
fn listens(items: &[MountItem], id: NodeId, kind: EventKind) -> bool {
    items.iter().rev().find_map(|item| match item {
        MountItem::Events { id: of, events } if *of == id => Some(events.contains(kind)),
        _ => None,
    }).unwrap_or_default()
}

/// The view around view `id`.
fn parent_of(items: &[MountItem], id: NodeId) -> Option<NodeId> {
    items.iter().rev().find_map(|item| match item {
        MountItem::Insert { parent, child, .. } if *child == id => Some(*parent),
        _ => None,
    })
}

/// Views reaching over `S2` past the screen's left or right edge, a scroller or clipper standing for its content, a canvas only with its view, one a bound transform places (layout leaves transforms aside) left out with its content.
fn past_edges(app: &Headless, items: &[MountItem]) -> Vec<String> {
    past_width(app, items, SCREEN.width)
}

/// [`past_edges`] for content `wide` at the left of the screen, without the bar over the keyboard, which keeps to the screen.
fn past_width(app: &Headless, items: &[MountItem], wide: Points) -> Vec<String> {
    let slack = ely_nsh_shadcn::tokens::space::S2.0;
    let (mut held, mut over, mut moved) = (std::collections::HashSet::new(), std::collections::HashSet::new(), std::collections::HashSet::new());
    for item in items {
        if let MountItem::AnimationBindings { id, bindings } = item {
            if bindings.iter().any(|(prop, _)| matches!(prop, AnimationProp::Transform(_))) {
                moved.insert(*id);
            } else {
                moved.remove(id);
            }
        }
    }
    let mut past = vec![];
    for node in app.screen().layout_nodes() {
        if held.contains(&node.parent) || moved.contains(&node.id) {
            held.insert(node.id);
            continue;
        }
        if node.kind == ViewKind::InputAccessory && wide < SCREEN.width {
            held.insert(node.id);
            continue;
        }
        if node.scroll.is_some() || node.clips {
            held.insert(node.id);
        }
        let beyond = !node.hidden && (node.bounds.origin.x.0 < -slack || node.bounds.origin.x.0 + node.bounds.size.width.0 > wide.0 + slack);
        if beyond && (node.kind != ViewKind::Canvas || over.contains(&node.parent)) {
            over.insert(node.id);
            past.push(format!("{:?} {:?} {:?}", node.kind, node.text.map(|t| t.text.text.clone()), node.bounds));
        }
    }
    past
}

/// The words on screen wider than the box their text was laid out in: cut to an ellipsis or broken across lines.
fn broken_words(app: &Headless) -> Vec<String> {
    let mut broken = vec![];
    for node in app.screen().layout_nodes().into_iter().filter(|n| !n.hidden) {
        let Some(laid) = node.text else { continue };
        let Some(span) = laid.text.spans.first() else { continue };
        for word in laid.text.text.split_whitespace() {
            let one = AttributedText { text: word.to_owned(), spans: vec![TextSpan { start: 0, end: word.encode_utf16().count() as u32, style: span.style.clone() }], ..AttributedText::default() };
            let need = ApproxTextEngine.measure(&ApproxTextEngine.prepare(&one), None).width;
            if need.0 > laid.content.size.width.0 + 0.5 {
                broken.push(format!("{word:?} needs {} in {}", need.0, laid.content.size.width.0));
            }
        }
    }
    broken
}

/// The width of a narrow column.
const COLUMN: Points = Points(160.0);

/// More words than a [`COLUMN`] holds on a line.
const LONG_LABEL: &str = "An unusually long line of words that never fits";

/// The texts shown past the right edge of a column `wide` at the left of the screen.
fn past(app: &Headless, wide: Points) -> Vec<String> {
    let nodes = app.screen().layout_nodes().into_iter().filter(|n| !n.hidden);
    let past = nodes.filter(|n| n.bounds.origin.x + n.bounds.size.width > wide + px(0.5));
    past.filter_map(|n| n.text.map(|t| format!("{:?} in {:?}", t.text.text, n.bounds))).collect()
}

/// [`past`] a [`COLUMN`].
fn past_column(app: &Headless) -> Vec<String> {
    past(app, COLUMN)
}

/// How many texts on screen say nothing yet take a line.
fn blanks(app: &Headless) -> usize {
    app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text.trim().is_empty())).count()
}

/// The shown controls without a role, a name or a way to them by keyboard; a view that takes presses for the pointer alone says so with `focusable(false)`.
fn closed_controls(app: &Headless, items: &[MountItem]) -> Vec<String> {
    let nodes = app.screen().layout_nodes();
    let node = |id: NodeId| nodes.iter().find(|n| n.id == id);
    let props = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props),
        _ => None,
    });
    let around = |id: NodeId| std::iter::successors(node(id).map(|n| n.parent), |of| node(*of).map(|n| n.parent));
    let role = |id: NodeId| props(id).map_or(AccessibilityRole::None, |p| p.accessibility.role);
    let stop = |id: NodeId| node(id).is_some_and(|n| !n.hidden && n.kind == ViewKind::Input) || props(id).is_some_and(|p| p.focus_stop(listens(items, id, EventKind::Press)));
    let holds = |id: NodeId| inside(items, id).into_iter().any(stop);
    let worded = |id: NodeId| node(id).and_then(|n| n.text.as_ref()).is_some_and(|t| !t.text.text.trim().is_empty());
    let mut closed = Vec::new();
    for n in nodes.iter().filter(|n| !n.hidden && (listens(items, n.id, EventKind::Press) || props(n.id).is_some_and(|p| p.focusable == Some(true)))) {
        let Some(own) = props(n.id) else { continue };
        let access = &own.accessibility;
        if around(n.id).any(|of| props(of).is_some_and(|p| p.accessibility.hidden)) || (access.role == AccessibilityRole::None && own.focusable == Some(false)) {
            continue;
        }
        let named = access.label.as_ref().is_some_and(|l| !l.trim().is_empty()) || inside(items, n.id).into_iter().any(worded);
        // The keys of a list, a bar or a grid move among its items, a field's among its options; a phone steps an adjustable by its actions.
        let reached = access.state.disabled || (access.role == AccessibilityRole::Adjustable && !access.actions.is_empty()) || stop(n.id) || holds(n.id) || around(n.id).any(|of| role(of) != AccessibilityRole::None && (stop(of) || holds(of))) || (access.role == AccessibilityRole::Option && nodes.iter().any(|n| stop(n.id)));
        for (lacks, what) in [(access.role == AccessibilityRole::None && n.kind != ViewKind::Input, "role"), (!named, "name"), (!reached, "keyboard")] {
            if lacks {
                closed.push(format!("{:?} {:?} has no {what}", access.role, access.label));
            }
        }
    }
    closed
}

#[component]
fn Closed() -> impl IntoElement {
    let target = || view().size(ely_nsh_shadcn::tokens::size::TOUCH_MIN).on_press(|| {});
    view()
        .child(target().label("bare"))
        .child(target().role(AccessibilityRole::Button))
        .child(target().role(AccessibilityRole::Button).label("far").focusable(false))
        .child(target().focusable(false))
}

#[test]
#[should_panic(expected = r#"["None Some(\"bare\") has no role", "Button None has no name", "Button Some(\"far\") has no keyboard"]"#)]
fn a_control_closed_to_the_keyboard_or_a_reader_is_found() {
    start::<Closed>();
}

/// The views inside view `id`, a touch on which goes to it.
fn inside(items: &[MountItem], id: NodeId) -> Vec<NodeId> {
    let mut found = vec![id];
    let mut at = 0;
    while at < found.len() {
        let of = found[at];
        let children: Vec<NodeId> = items.iter().filter_map(|item| match item {
            MountItem::Insert { parent, child, .. } if *parent == of && !found.contains(child) => Some(*child),
            _ => None,
        }).collect();
        for child in children {
            if !found.contains(&child) {
                found.push(child);
            }
        }
        at += 1;
    }
    found.split_off(1)
}

/// Whether view `id` is in the tree: no `Remove` or `Delete` of it or an ancestor after it was last inserted.
fn attached(items: &[MountItem], id: NodeId) -> bool {
    let gone = |id: NodeId, after: usize| items[after..].iter().any(|item| matches!(item, MountItem::Remove { id: of } | MountItem::Delete { id: of } if *of == id));
    let mut at = id;
    loop {
        let last = items.iter().enumerate().rev().find_map(|(i, item)| match item {
            MountItem::Insert { parent, child, .. } if *child == at => Some((i, *parent)),
            _ => None,
        });
        match last {
            Some((i, parent)) if !gone(at, i) => at = parent,
            Some(_) => return false,
            None => return !gone(at, 0),
        }
    }
}

/// The frames of the pressable views without a role that hold other pressable views and are still an element: the web reads each as a button around controls.
fn button_wrappers(items: &[MountItem]) -> Vec<Bounds<Points>> {
    let presses: std::collections::HashMap<NodeId, bool> = items.iter().filter_map(|item| match item {
        MountItem::Events { id, events } => Some((*id, events.contains(EventKind::Press))),
        _ => None,
    }).collect();
    let pressed = |id: &NodeId| presses.get(id) == Some(&true);
    let element = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.accessibility.role == AccessibilityRole::None && props.accessibility.accessible != Some(false)),
        _ => None,
    }).unwrap_or(true);
    presses.keys()
        .filter(|id| pressed(id) && element(**id) && attached(items, **id) && inside(items, **id).iter().any(pressed))
        .filter_map(|id| frame_of(items, *id))
        .collect()
}

/// The last frame the platforms got for view `id`.
fn frame(seen: &Seen, id: NodeId) -> Bounds<Points> {
    frame_of(&seen.lock().unwrap(), id).unwrap()
}

/// The last frame among `items` for view `id`.
fn frame_of(items: &[MountItem], id: NodeId) -> Option<Bounds<Points>> {
    items.iter().rev().find_map(|item| match item {
        MountItem::Frame { id: of, frame } if *of == id => Some(*frame),
        _ => None,
    })
}

/// The hit slop the platforms last got for the pressable view showing `label`.
fn slop(app: &Headless, seen: &Seen, label: &str) -> EdgeInsets {
    slop_of(&seen.lock().unwrap(), app.screen().press_target(label).unwrap().unwrap())
}

/// What a touch on the pressable view showing `label` reaches: [`reach`].
fn touch_target(app: &Headless, seen: &Seen, label: &str) -> Size<Points> {
    reach(&seen.lock().unwrap(), app.screen().press_target(label).unwrap().unwrap())
}

/// The size of the [`area`] a touch reaches view `id` in.
fn reach(items: &[MountItem], id: NodeId) -> Size<Points> {
    area(items, id).size
}

/// The buttons, dragged controls and fields of which a touch on one also lands on another, neither inside the other nor wholly on one that is dragged, as a handle on its track.
fn shared_touches(items: &[MountItem]) -> Vec<String> {
    let label = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role != AccessibilityRole::None => Some(format!("{:?}", props.accessibility.label)),
        _ => None,
    });
    let field = |id: NodeId| items.iter().any(|item| matches!(item, MountItem::Create { id: of, kind: nsh_core::ViewKind::Input, .. } if *of == id));
    let mut ids: Vec<NodeId> = items.iter().filter_map(|item| match item {
        MountItem::Events { id, .. } | MountItem::Create { id, .. } => Some(*id),
        _ => None,
    }).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.retain(|&id| (field(id) || [EventKind::Press, EventKind::PanEnd].iter().any(|&kind| listens(items, id, kind)) && label(id).is_some()) && attached(items, id) && frame_of(items, id).is_some_and(|f| f.size.width > px(0.0) && f.size.height > px(0.0)));
    let mut shared = vec![];
    for (i, &a) in ids.iter().enumerate() {
        for &b in &ids[i + 1..] {
            let (on, under) = (area(items, a), area(items, b));
            let common = on.intersect(&under).size;
            let whole = |id, size: Size<Points>| !listens(items, id, EventKind::Press) && (common.width - size.width).0.abs() < 0.01 && (common.height - size.height).0.abs() < 0.01;
            if whole(a, under.size) || whole(b, on.size) {
                continue;
            }
            if common.width.0 > 0.01 && common.height.0 > 0.01 && !inside(items, a).contains(&b) && !inside(items, b).contains(&a) {
                let name = |id| label(id).unwrap_or_else(|| "a field".into());
                shared.push(format!("{} and {} share {common:?}", name(a), name(b)));
            }
        }
    }
    shared
}

/// The area a touch reaches view `id` in: its frame and hit slop, cut by each ancestor up to a scroll view, a full-screen layer or the root.
fn area(items: &[MountItem], id: NodeId) -> Bounds<Points> {
    let parent = |id: NodeId| parent_of(items, id);
    let frame_of = |id: NodeId| frame_of(items, id);
    let origin = |mut id: NodeId| {
        let mut at = Point::new(px(0.0), px(0.0));
        while let Some(frame) = frame_of(id) {
            at = at + frame.origin;
            match parent(id) {
                Some(up) => id = up,
                None => break,
            }
        }
        at
    };
    let frame = frame_of(id).unwrap();
    let slop = slop_of(items, id);
    let at = origin(id);
    let (mut left, mut top) = (at.x - slop.left, at.y - slop.top);
    let (mut right, mut bottom) = (at.x + frame.size.width + slop.right, at.y + frame.size.height + slop.bottom);
    let mut up = parent(id);
    let scrolls = |id: NodeId| items.iter().any(|item| matches!(item, MountItem::ScrollConfig { id: of, .. } if *of == id));
    while let Some(view) = up {
        up = parent(view);
        if up.is_none() || scrolls(view) {
            break;
        }
        let Some(bounds) = frame_of(view) else { break };
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            continue;
        }
        let o = origin(view);
        if o.x <= px(0.0) && o.y <= px(0.0) && o.x + bounds.size.width >= SCREEN.width && o.y + bounds.size.height >= SCREEN.height {
            break;
        }
        let area = items.iter().rev().find_map(|item| match item {
            MountItem::Overflow { id: of, extent } if *of == view => Some(*extent),
            _ => None,
        }).flatten().unwrap_or(Bounds::new(Point::new(px(0.0), px(0.0)), bounds.size));
        left = left.max(o.x + area.origin.x);
        top = top.max(o.y + area.origin.y);
        right = right.min(o.x + area.origin.x + area.size.width);
        bottom = bottom.min(o.y + area.origin.y + area.size.height);
    }
    Bounds::new(Point::new(left, top), Size::new((right - left).max(px(0.0)), (bottom - top).max(px(0.0))))
}

/// The hit slop the platforms last got for view `id`.
fn slop_of(items: &[MountItem], id: NodeId) -> EdgeInsets {
    items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.hit_slop),
        _ => None,
    }).unwrap_or_default()
}
