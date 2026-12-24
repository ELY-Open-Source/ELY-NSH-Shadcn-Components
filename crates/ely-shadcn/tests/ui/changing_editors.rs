//! Editors and sequencers whose entries have no name leave them out and keep the others' indices; what lost its word leaves a way back.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::*;
use nsh_core::{Checked, EventKind, MountItem, NodeId, platform::Os, prelude::{text, *}, time::Clock};
use nsh_testing::{Headless, TouchAction, TouchPointer};

use crate::{listens, shared_touches, start, start_desktop, start_on, start_wide};

/// `words` as shared strings.
fn names<const N: usize>(words: [&'static str; N]) -> Vec<SharedString> {
    words.map(SharedString::from).to_vec()
}

/// A line that reads `said:` and what was reported last.
fn heard(said: Signal<String>) -> impl IntoElement {
    text(move || format!("said:{}", said.get()))
}

/// Presses `target` in `C`, which then reads `said`.
fn reports<C: Component>(target: &str, said: &str)
where
    C::Props: Default,
{
    let (mut app, _) = start::<C>();
    app.press(target).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows(&format!("said:{said}")), "{:?}", app.screen().texts());
}

#[component]
fn Chords() -> impl IntoElement {
    let said = signal(String::new());
    view().child(chord_pad().label("pads").chords(names(["C", " ", "Am"])).on_play(move |i: &u32| said.set(format!("play {i}")))).child(heard(said))
}

#[component]
fn Patterns() -> impl IntoElement {
    let said = signal(String::new());
    view().child(pattern_grid().label("patterns").patterns(names(["intro", " ", "drop"])).on_queue(move |i: &u32| said.set(format!("queue {i}")))).child(heard(said))
}

#[component]
fn Grids() -> impl IntoElement {
    let said = signal(String::new());
    view().child(swing_control().label("swing").grids(names(["eighths", " ", "sixteenths"])).on_grid(move |i: &u32| said.set(format!("grid {i}")))).child(heard(said))
}

#[component]
fn Meters() -> impl IntoElement {
    let said = signal(String::new());
    view().child(metronome().label("click").value(120.0).meters(names(["4/4", " ", "3/4"])).on_meter(move |i: &u32| said.set(format!("meter {i}")))).child(heard(said))
}

#[test]
fn an_entry_after_a_nameless_one_reports_its_own_index() {
    reports::<Chords>("label:Am", "play 2");
    reports::<Patterns>("label:drop", "queue 2");
    reports::<Grids>("label:sixteenths", "grid 2");
    reports::<Meters>("label:4/4", "meter 2");
}

#[component]
fn NamelessMeter() -> impl IntoElement {
    metronome().label("click").value(120.0).meter(1_u32).meters(names(["4/4", " "]))
}

#[test]
fn a_meter_without_a_name_gives_way_to_one_with() {
    let (app, _) = start::<NamelessMeter>();
    assert!(app.shows("4/4"), "{:?}", app.screen().texts());
}

#[component]
fn NamelessSection() -> impl IntoElement {
    song_arranger().label("song").sections(names([" "])).tracks(names(["drums"])).values(vec![0, 0, 0, 4])
}

#[test]
fn a_block_of_a_nameless_section_is_called_by_its_track() {
    let (app, _) = start::<NamelessSection>();
    assert!(app.screen().layout("label:drums").unwrap().is_some());
}

#[component]
fn Graph() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(node_editor().label("graph").nodes(names([" ", "gain"])).labels(names(["add"])).on_change(move |e: &NodeEditorEvent| said.set(format!("{e:?}"))))
        .child(heard(said))
}

#[test]
fn a_kind_without_a_name_makes_no_step() {
    reports::<Graph>("label:add", "Change(2, 0)");
}

/// Two boards, each saying what it holds once it changes.
#[component]
fn Boards() -> impl IntoElement {
    let said = signal(String::new());
    let board = move |label: &'static str, kind: &'static str| node_editor().label(label).nodes(names([kind])).ports(names(["in", "out", "cv", "gate"])).on_change(move |e: &NodeEditorEvent| said.update(|s| *s += &format!("{label} {e:?};")));
    view().child(board("left", "gain")).child(board("right", "delay")).child(heard(said))
}

#[test]
fn delete_reaches_only_the_board_pressed_last() {
    for (steps, said) in [(&["gain", "delay"][..], "right"), (&["gain", "delay", "gain"][..], "left")] {
        let (mut app, _) = start::<Boards>();
        app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
        for step in steps {
            app.press(&format!("label:{step}")).unwrap();
        }
        app.press_key("delete").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(&format!("said:{said} Change(0, 0);")), "{steps:?}: {:?}", app.screen().texts());
    }
}

#[component]
fn Page() -> impl IntoElement {
    let all = signal(true);
    view()
        .child(markdown_editor().label("notes").value("# x").variant(MarkdownEditorVariant::Tabs).labels(move || if all.get() { names(["write", "read"]) } else { names([" ", "read"]) }))
        .child(button().label("turn").on_press(move || all.set(false)))
}

#[test]
fn a_page_without_a_tab_back_gives_way_to_its_source() {
    let (mut app, _) = start::<Page>();
    let writes = |app: &Headless| app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.kind == nsh_core::ViewKind::Input).count();
    let before = writes(&app);
    app.press("label:read").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(writes(&app) < before, "the page still has its source");
    app.press("label:turn").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(writes(&app), before);
}

/// Whether what `C` said last is `said`, and no more.
fn says(app: &Headless, said: &str) -> bool {
    app.screen().texts().contains(&format!("said:{said}").as_str())
}

/// Whether the control called `name` is the one chosen.
fn chosen(app: &Headless, name: &str) -> bool {
    let state = app.screen().accessibility_state(&format!("label:{name}")).unwrap();
    state.selected || [state.pressed, state.checked].contains(&Some(Checked::True))
}

/// Presses each of `targets` in turn.
fn press_all(app: &mut Headless, targets: &[&str]) {
    for target in targets {
        app.press(&format!("label:{target}")).unwrap();
        assert!(app.settle(), "the app never settled");
    }
}

#[test]
fn a_second_delete_does_not_reach_the_other_board() {
    let (mut app, _) = start::<Boards>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    press_all(&mut app, &["gain", "delay"]);
    app.press_key("delete").unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(says(&app, "right Change(0, 0);"), "{:?}", app.screen().texts());
}

#[component]
fn Chain() -> impl IntoElement {
    let said = signal(String::new());
    let board = node_editor().label("graph").nodes(names(["gain", "delay", "out"])).ports(names(["in", "send", "cv", "gate"])).labels(names(["add", "delete"]));
    view().child(board.on_change(move |e: &NodeEditorEvent| said.set(format!("{e:?}"))).on_connect(move |e: &NodeEditorEvent| said.set(format!("{e:?}")))).child(heard(said))
}

#[test]
fn a_cable_from_a_removed_step_connects_nothing() {
    let (mut app, _) = start::<Chain>();
    press_all(&mut app, &["gain", "gain gate", "delete", "out cv"]);
    assert!(says(&app, "Change(2, 1)"), "{:?}", app.screen().texts());
}

#[test]
fn a_board_on_a_touch_screen_is_not_drawn_too_small_for_a_finger() {
    let (app, _) = start::<Chain>();
    assert!(!app.shows("100%"), "{:?}", app.screen().texts());
}

#[component]
fn Pedal() -> impl IntoElement {
    let (said, gone) = (signal(String::new()), signal(false));
    let keys = keyboard().label("keys").value(4_u32).labels(move || names(["octave", "down", "up", if gone.get() { " " } else { "hold" }]));
    view()
        .child(keys.on_note_off(move |p: &u32| said.update(|s| *s += &format!("off {p};"))).on_sustain(move |on: &bool| said.update(|s| *s += &format!("{on};"))))
        .child(button().label("turn").on_press(move || gone.set(true)))
        .child(heard(said))
}

#[test]
fn a_pedal_that_lost_its_word_lets_go() {
    let (mut app, _) = start::<Pedal>();
    press_all(&mut app, &["hold", "C4"]);
    assert!(says(&app, "true;"), "{:?}", app.screen().texts());
    press_all(&mut app, &["turn"]);
    assert!(says(&app, "true;off 60;false;"), "{:?}", app.screen().texts());
}

#[component]
fn OneWord() -> impl IntoElement {
    let said = signal(String::new());
    view().child(metronome().label("click").value(120.0).labels(names(["go"])).on_play(move |on: &bool| said.set(on.to_string()))).child(heard(said))
}

#[test]
fn a_metronome_with_one_word_can_be_stopped() {
    let (mut app, _) = start::<OneWord>();
    press_all(&mut app, &["go", "go"]);
    assert!(says(&app, "false"), "{:?}", app.screen().texts());
}

#[component]
fn Renamed() -> impl IntoElement {
    let more = signal(false);
    let panel = arpeggiator_panel().label("arp").modes(names(["rise", "fall"])).values(vec![0.0, 0.0, 1.0, 0.5]);
    view().child(panel.rates(move || if more.get() { names(["1/4", "1/8", "1/16"]) } else { names(["1/4", "1/8"]) })).child(button().label("turn").on_press(move || more.set(true)))
}

#[test]
fn new_rates_leave_the_mode_as_it_was_set() {
    let (mut app, _) = start::<Renamed>();
    press_all(&mut app, &["fall", "turn"]);
    assert!(chosen(&app, "fall"), "the mode went back: {:?}", app.screen().accessibility_state("label:fall"));
}

#[component]
fn NamelessGrid() -> impl IntoElement {
    swing_control().label("swing").grids(names([" ", "sixteenths"]))
}

#[component]
fn NamedGrid() -> impl IntoElement {
    swing_control().label("swing").grid(1_u32).grids(names([" ", "sixteenths"]))
}

#[test]
fn a_grid_without_a_name_gives_way_to_one_with() {
    let count = |app: &Headless| app.screen().layout_nodes().len();
    assert_eq!(count(&start::<NamelessGrid>().0), count(&start::<NamedGrid>().0), "the notes stand in another grid than the one marked");
}

#[component]
fn OffTheTracks() -> impl IntoElement {
    song_arranger().label("song").sections(names(["intro"])).tracks(names(["drums"])).labels(names(["{bars} bars", "{track}"])).values(vec![0, 0, 0, 4, 0, 9, 1000, 4])
}

#[test]
fn a_block_off_the_tracks_makes_no_song_longer() {
    let (app, _) = start::<OffTheTracks>();
    assert!(app.shows("16 bars"), "{:?}", app.screen().texts());
}

#[component]
fn Moved() -> impl IntoElement {
    let (said, less) = (signal(String::new()), signal(false));
    let roll = piano_roll().label("roll").value(move || if less.get() { 80_u32 } else { 40 }).on_add(move |e: &PianoRollEvent| said.set(format!("{e:?}")));
    let steps = step_sequencer().label("steps").tracks(move || if less.get() { names(["kick"]) } else { names(["kick", "snare", "hat"]) }).on_toggle(move |e: &StepSequencerEvent| said.set(format!("{e:?}")));
    view().child(button().label("turn").on_press(move || less.set(true))).child(roll).child(steps).child(heard(said))
}

#[test]
fn the_cursor_stays_on_the_rows_there_are() {
    let (mut app, _) = start::<Moved>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for key in ["tab", "tab", "tab", "up"] {
        app.press_key(key).unwrap();
    }
    app.press("label:turn").unwrap();
    for (tabs, said) in [(2, "Add(80, 0)"), (3, "Toggle(1, 0, true)")] {
        app.press("label:turn").unwrap();
        for _ in 0..tabs {
            app.press_key("tab").unwrap();
        }
        app.press_key("enter").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(says(&app, said), "{:?}", app.screen().texts());
    }
}

#[component]
fn Shrinking() -> impl IntoElement {
    let (said, less) = (signal(String::new()), signal(false));
    set_timeout(Duration::from_millis(500), move || less.set(true));
    let clips = clip_launcher().label("clips").tracks(names(["drums", "bass"])).clips(move || if less.get() { names(["a", "c"]) } else { names(["a", "b", "c", "d"]) });
    view().child(clips.on_launch(move |e: &ClipLauncherEvent| said.set(format!("{e:?}")))).child(heard(said))
}

#[test]
fn a_scene_gone_before_its_bar_starts_no_other_clip() {
    let (mut app, _) = start_on::<Shrinking>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:b").unwrap();
    app.run_for(Duration::from_millis(2500)).unwrap();
    assert!(says(&app, ""), "{:?}", app.screen().texts());
}

#[component]
fn Board() -> impl IntoElement {
    whiteboard_canvas().label("board").note("hello").names(names(["select", "pen", "line"]))
}

#[test]
fn a_drag_keeps_the_tool_it_began_with() {
    let (mut app, _) = start::<Board>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("v").unwrap();
    assert!(chosen(&app, "select"), "the board has no focus");
    let left = |app: &Headless| app.screen().layout_nodes().iter().find(|n| n.kind == nsh_core::ViewKind::Input).unwrap().bounds.origin.x;
    let from = left(&app);
    let finger = |app: &mut Headless, action| app.touch(&[TouchPointer::new(1, vec![action])]).unwrap();
    finger(&mut app, TouchAction::Down { target: "role:image".into(), position: Some(point(px(60.0), px(80.0))) });
    app.press_key("l").unwrap();
    finger(&mut app, TouchAction::Move { position: point(px(100.0), px(80.0)) });
    finger(&mut app, TouchAction::Up);
    assert!(app.settle(), "the app never settled");
    assert!(chosen(&app, "line"), "the tool was not taken");
    assert_eq!(left(&app) - from, px(40.0), "the note did not follow the finger");
}

#[component]
fn FarShape() -> impl IntoElement {
    whiteboard_canvas().label("board").shapes(vec![vec![3.0, -3e38, 0.0, 3e38, 10.0]]).labels(names(["undo", "redo", "clear"]))
}

#[test]
fn a_shape_past_any_board_is_left_out() {
    let (app, _) = start::<FarShape>();
    assert!(!app.screen().enabled("label:clear").unwrap());
}

#[component]
fn Console() -> impl IntoElement {
    let more = signal(false);
    let lines = move || if more.get() { names(["booted", "done"]) } else { names(["booted"]) };
    view().child(terminal_view().label("shell").prompt("$ ").connected(true).lines(lines)).child(button().label("turn").on_press(move || more.set(true)))
}

#[test]
fn a_line_on_many_rows_is_rubbed_out_and_printed_over_whole() {
    let (mut app, _) = start::<Console>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.type_text("label:shell", &"ab ".repeat(40)).unwrap();
    app.type_text("label:shell", "世").unwrap();
    app.press_key("backspace").unwrap();
    app.press("label:turn").unwrap();
    assert!(app.settle(), "the app never settled");
    let all: String = app.screen().texts().concat();
    assert_eq!((all.matches('$').count(), all.matches("booted").count(), all.matches("done").count(), all.matches("ab").count()), (1, 1, 1, 40), "{:?}", app.screen().texts());
}

/// Two blocks of a bar side by side, and a loop of a bar among many.
#[component]
fn Tight() -> impl IntoElement {
    view()
        .gap(px(60.0))
        .child(song_arranger().label("song").sections(names(["one", "two"])).tracks(names(["drums"])).values(vec![0, 0, 4, 1, 1, 0, 5, 1]))
        .child(loop_brace().label("loop").total(64_u32).values(vec![20, 21]).labels(names(["in", "out"])))
}

#[test]
fn a_finger_takes_one_block_and_one_part_of_a_loop() {
    let (app, seen) = start_wide::<Tight>(px(320.0));
    assert_eq!(shared_touches(&seen.lock().unwrap()), Vec::<String>::new());
    for label in ["label:in", "label:out", "label:loop >> label:loop", "label:one"] {
        let target = app.screen().layout(label).unwrap().unwrap_or_else(|| panic!("no {label}")).bounds.size;
        assert!(target.width >= px(43.9), "{label}: {target:?}");
    }
}

/// Buttons whose words are only a name that says nothing.
#[component]
fn Templates() -> impl IntoElement {
    view()
        .child(clip_launcher().label("clips").tracks(names([" "])).clips(names(["a"])).labels(names([" ", " ", "{track}"])))
        .child(song_arranger().label("song").sections(names([" "])).tracks(names([" "])).values(vec![0, 0, 0, 4]).labels(names([" ", "{section}{track}"])))
        .child(step_sequencer().label("steps").tracks(names([" "])).labels(names(["{track}"])))
}

#[test]
fn a_template_of_nothing_but_blank_names_leaves_no_button_unnamed() {
    start::<Templates>();
}

#[component]
fn Emptied() -> impl IntoElement {
    let (said, none) = (signal(String::new()), signal(false));
    set_timeout(Duration::from_millis(500), move || none.set(true));
    let words = move |word: &'static str| move || if none.get() { vec![] } else { names([word]) };
    let clips = clip_launcher().label("clips").tracks(words("drums")).clips(words("a")).labels(names(["scene {n}", "empty", "stop {track}"]));
    view().child(clips.on_stop(move |t: &u32| said.set(format!("stop {t}")))).child(heard(said))
}

#[test]
fn a_track_gone_before_its_bar_stops_nothing() {
    let (mut app, _) = start_on::<Emptied>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:stop drums").unwrap();
    app.run_for(Duration::from_millis(2500)).unwrap();
    assert!(says(&app, ""), "{:?}", app.screen().texts());
}

#[test]
fn a_line_written_narrow_is_rubbed_out_whole_once_wide() {
    let (mut app, _) = start_wide::<Console>(px(320.0));
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.type_text("label:shell", &"ab ".repeat(20)).unwrap();
    app.type_text("label:shell", "世").unwrap();
    app.set_viewport(nsh_core::Size::new(px(1200.0), px(844.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("backspace").unwrap();
    app.press("label:turn").unwrap();
    assert!(app.settle(), "the app never settled");
    let all: String = app.screen().texts().concat();
    assert_eq!((all.matches('$').count(), all.matches("done").count(), all.matches("ab").count()), (1, 1, 20), "{:?}", app.screen().texts());
}

/// A song of the most bars there are, whose first block is `values`.
fn long_song(values: [u32; 4]) -> impl IntoElement {
    let said = signal(String::new());
    let values = [values, [1, 0, 1023, 1]].concat();
    let song = song_arranger().label("song").sections(names(["one", "two"])).tracks(names(["drums"])).values(values);
    view().child(song.on_move(move |e: &SongArrangerEvent| said.set(format!("{e:?}")))).child(heard(said))
}

#[component]
fn PastTheEnd() -> impl IntoElement {
    long_song([0, 0, 1000, 50])
}

#[test]
fn a_block_cut_at_the_end_stays_there() {
    let mut app = start_desktop::<PastTheEnd>();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(says(&app, ""), "{:?}", app.screen().texts());
}

#[component]
fn Longest() -> impl IntoElement {
    long_song([0, 0, 0, 1])
}

#[test]
fn a_block_follows_the_pointer_where_a_bar_is_less_than_a_point() {
    let mut app = start_desktop::<Longest>();
    app.drag("label:one", point(px(100.0), px(0.0)), Default::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    let to: u32 = app.screen().texts().iter().find_map(|t| t.strip_prefix("said:Move(0, ")?.strip_suffix(')')?.parse().ok()).expect("the block did not move");
    assert!(to > 200, "moved to {to}");
}

#[component]
fn Struck() -> impl IntoElement {
    let said = signal(String::new());
    let keys = keyboard().label("keys").value(4_u32).on_note_on(move |p: &u32| said.update(|s| *s += &format!("on {p};"))).on_note_off(move |p: &u32| said.update(|s| *s += &format!("off {p};")));
    view().child(keys).child(heard(said))
}

#[test]
fn a_held_key_sounds_on_though_a_typed_one_of_its_pitch_ends() {
    let (mut app, _) = start_on::<Struck>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.pause_clock().unwrap();
    app.press_key("tab").unwrap();
    app.press_key("a").unwrap();
    app.drag_and_hold("label:C4", point(px(0.0), px(0.0)), Default::default()).unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    assert!(says(&app, "on 60;on 60;"), "{:?}", app.screen().texts());
    assert!(chosen(&app, "C4"), "the held key went dark");
}

#[component]
fn Inset() -> impl IntoElement {
    let said = signal(String::new());
    view().child(curve_editor().label("curve").points(vec![0.25, 0.2, 0.75, 0.8]).on_change(move |p: &Vec<f64>| said.set(format!("{p:?}")))).child(heard(said))
}

#[test]
fn an_end_of_a_curve_keeps_its_place_across() {
    let mut app = start_desktop::<Inset>();
    app.press_key("tab").unwrap();
    app.press_key("up").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(says(&app, "[0.25, 0.21, 0.75, 0.8]"), "{:?}", app.screen().texts());
}

#[component]
fn Huge() -> impl IntoElement {
    spreadsheet_grid().label("sheet").rows(vec![names(["1e308"]), names(["1e308"])]).selected(vec![0, 0, 1, 0]).labels(names(["sheet", "formula", "cell {name}", "sum", "mean"]))
}

#[test]
fn a_mean_of_huge_numbers_is_one_of_them() {
    let (app, _) = start::<Huge>();
    assert!(app.shows("1.00e308") && app.shows("–") && !app.shows("inf"), "{:?}", app.screen().texts());
}

#[component]
fn Swapped() -> impl IntoElement {
    let other = signal(false);
    set_timeout(Duration::from_millis(600), move || other.set(true));
    code_editor().label("source").value(move || SharedString::from(if other.get() { "b" } else { "a" })).labels(names(["line {line}, col {col}", "rust", "copy", "copied"]))
}

#[test]
fn other_code_was_not_copied() {
    let (mut app, _) = start_on::<Swapped>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:copy").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("copied"), "{:?}", app.screen().texts());
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("copied"), "{:?}", app.screen().texts());
}

/// Two boards with all their controls, beside a value of the app's own.
#[component]
fn Desks() -> impl IntoElement {
    let (said, own) = (signal(String::new()), global::<Option<u32>>());
    let board = move |label: &'static str, kind: &'static str, words: [&'static str; 4]| node_editor().label(label).nodes(names([kind])).ports(names(["in", "out", "cv", "gate"])).labels(names(words)).on_change(move |e: &NodeEditorEvent| said.update(|s| *s += &format!("{label} {e:?};")));
    view()
        .child(board("left", "gain", ["plus", "bin", "", "zoom"]))
        .child(board("right", "delay", ["more", "drop", "", "scale"]))
        .child(heard(said))
        .child(text(move || format!("own:{:?}", own.get())))
}

#[test]
fn whatever_is_used_on_a_board_brings_the_keys_to_it() {
    for control in ["gain", "gain in", "gain out", "gain cv", "gain gate", "plus", "bin", "zoom 100%"] {
        let mut app = start_desktop::<Desks>();
        press_all(&mut app, &["gain", "delay", control]);
        app.press_key("delete").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(!app.screen().texts().iter().any(|t| t.contains("right Change")), "{control}: {:?}", app.screen().texts());
        assert!(app.shows("own:None"), "{control} wrote over the app's own value");
    }
}

#[test]
fn a_press_beside_the_steps_brings_the_keys_to_their_board() {
    let (mut app, seen) = start::<Desks>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    let ground: NodeId = {
        let seen = seen.lock().unwrap();
        let bare = |id: NodeId| !seen.iter().any(|item| matches!(item, MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role != nsh_core::AccessibilityRole::None));
        let presses = seen.iter().filter_map(|item| match item {
            MountItem::Events { id, .. } if listens(&seen, *id, EventKind::Press) && bare(*id) => Some(*id),
            _ => None,
        });
        let top = |id: &NodeId| app.screen().layout(&format!("view:{id}")).unwrap().map_or(f32::MAX, |n| n.bounds.origin.y.0);
        presses.min_by(|a, b| top(a).total_cmp(&top(b))).expect("no ground takes a press")
    };
    press_all(&mut app, &["gain", "delay"]);
    app.press_at(&format!("view:{ground}"), point(px(4.0), px(4.0))).unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(says(&app, ""), "{:?}", app.screen().texts());
}

#[test]
fn the_focus_on_a_port_brings_the_keys_to_its_board() {
    // Back from the end over the eight stops of the right board to the last port of the left one, and over its four ports to its step.
    for (tabs, said) in [(9, ""), (13, "left Change(0, 0);")] {
        let mut app = start_desktop::<Desks>();
        press_all(&mut app, &["delay"]);
        for _ in 0..tabs {
            app.press_key("shift+tab").unwrap();
        }
        app.press_key("delete").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(says(&app, said), "{tabs}: {:?}", app.screen().texts());
    }
}
