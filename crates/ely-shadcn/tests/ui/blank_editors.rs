//! Editors and sequencers whose optional words are a single space have no control for them and no blank line, and long words keep to a narrow phone.

use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

use ely_nsh_shadcn::*;
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::{LONG_LABEL, past_width, shared_touches, start_wide};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// Every editor and sequencer with `word` for each optional text, `item` for each entry of its lists and `must` for its name.
fn all(word: &'static str, item: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let two = || -> Vec<SharedString> { vec![item.into(), " ".into()] };
    let mut all = vec![];
    for variant in [ArpeggiatorPanelVariant::Default, ArpeggiatorPanelVariant::Plain] {
        all.push(("arpeggiator_panel", arpeggiator_panel().label(must).modes(two()).rates(two()).values(vec![0.0, 0.0, 2.0, 0.5]).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [ChordPadVariant::Outline, ChordPadVariant::Secondary] {
        all.push(("chord_pad", chord_pad().label(must).chords(vec!["C".into(), " ".into(), "Am7".into(), "F#dim".into()]).value(word).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [ClipLauncherVariant::Outline, ClipLauncherVariant::Secondary] {
        all.push(("clip_launcher", clip_launcher().label(must).tracks(two()).clips(vec![item.into(), " ".into(), item.into(), item.into()]).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [CodeEditorVariant::Panel, CodeEditorVariant::Bare] {
        all.push(("code_editor", code_editor().label(must).value("let a = 1;").filename(word).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [ColorPickerVariant::Panel, ColorPickerVariant::Compact] {
        all.push(("color_picker", color_picker().label(must).value("#3366ff").labels(words(word, 10)).variant(variant).into_element()));
    }
    for variant in [CurveEditorVariant::Grid, CurveEditorVariant::Dots] {
        all.push(("curve_editor", curve_editor().label(must).points(vec![0.0, 0.0, 0.5, 0.7, 1.0, 1.0]).presets(words(word, 5)).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [EmojiPickerVariant::Panel, EmojiPickerVariant::Compact] {
        all.push(("emoji_picker", emoji_picker().label(must).placeholder(word).groups(words(word, 10)).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [FindReplaceVariant::Find, FindReplaceVariant::Replace] {
        all.push(("find_replace", find_replace().label(must).value("one two one").query("one").labels(words(word, 13)).variant(variant).into_element()));
    }
    for variant in [FormulaInputVariant::Field, FormulaInputVariant::Inline] {
        all.push(("formula_input", formula_input().label(must).value("=1+1").placeholder(word).functions(words(word, 6)).descriptions(words(word, 6)).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [KeyboardVariant::Default, KeyboardVariant::Named] {
        all.push(("keyboard", keyboard().label(must).value(3_u32).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [LoopBraceVariant::Outline, LoopBraceVariant::Secondary] {
        all.push(("loop_brace", loop_brace().label(must).values(vec![1, 3]).total(8_u32).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [MarkdownEditorVariant::Split, MarkdownEditorVariant::Tabs] {
        all.push(("markdown_editor", markdown_editor().label(must).value("# x").labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [MentionInputVariant::Field, MentionInputVariant::Composer] {
        all.push(("mention_input", mention_input().label(must).value("@word").placeholder(word).people(two()).roles(words(word, 2)).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [MetronomeVariant::Default, MetronomeVariant::Plain] {
        all.push(("metronome", metronome().label(must).value(120.0).meters(two()).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [NodeEditorVariant::Dots, NodeEditorVariant::Ruled] {
        all.push(("node_editor", node_editor().label(must).nodes(two()).ports(words(word, 4)).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [PatternGridVariant::Outline, PatternGridVariant::Secondary] {
        all.push(("pattern_grid", pattern_grid().label(must).patterns(two()).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [PianoRollVariant::Default, PianoRollVariant::Plain] {
        all.push(("piano_roll", piano_roll().label(must).notes(vec![60, 0, 4]).value(48_u32).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [PianoRollVariant::Default, PianoRollVariant::Plain] {
        all.push(("piano_roll", piano_roll().label(must).value(48_u32).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [RichTextEditorVariant::Default, RichTextEditorVariant::Floating] {
        all.push(("rich_text_editor", rich_text_editor().label(must).value("x").placeholder(word).names(words(word, 10)).count(word).variant(variant).into_element()));
    }
    for variant in [SlashMenuVariant::List, SlashMenuVariant::Grid] {
        all.push(("slash_menu", slash_menu().label(must).value("/").placeholder(word).commands(two()).descriptions(words(word, 2)).empty(word).variant(variant).into_element()));
    }
    for variant in [SongArrangerVariant::Default, SongArrangerVariant::Plain] {
        all.push(("song_arranger", song_arranger().label(must).sections(two()).tracks(two()).values(vec![0, 0, 0, 4, 1, 1, 4, 4]).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [SpreadsheetGridVariant::Grid, SpreadsheetGridVariant::Ledger] {
        all.push(("spreadsheet_grid", spreadsheet_grid().label(must).columns(two()).rows(vec![vec!["1".into(), "2".into()]]).selected(vec![0, 0]).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [StepSequencerVariant::Default, StepSequencerVariant::Plain] {
        all.push(("step_sequencer", step_sequencer().label(must).tracks(two()).values(vec![1, 2, 4]).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [SwingControlVariant::Outline, SwingControlVariant::Secondary] {
        all.push(("swing_control", swing_control().label(must).value(0.6).grids(two()).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [TempoTapVariant::Outline, TempoTapVariant::Primary] {
        all.push(("tempo_tap", tempo_tap().label(must).value(120.0).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [TerminalViewVariant::Panel, TerminalViewVariant::Bare] {
        all.push(("terminal_view", terminal_view().label(must).prompt("$").lines(vec!["ok".into()]).connected(true).labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [WhiteboardCanvasVariant::Dots, WhiteboardCanvasVariant::Ruled] {
        all.push(("whiteboard_canvas", whiteboard_canvas().label(must).names(words(word, 7)).labels(words(word, 4)).shapes(vec![vec![2.0, 0.1, 0.1, 0.5, 0.5]]).note(word).variant(variant).into_element()));
    }
    all
}

/// Which of [`all`] is shown; the engine renders on a thread of its own.
static AT: AtomicUsize = AtomicUsize::new(0);

/// The name of the one shown; none past the last.
static NAME: Mutex<Option<&str>> = Mutex::new(None);

/// The one of [`all`] at [`AT`].
fn shown(word: &'static str, item: &'static str, must: &'static str) -> View {
    let (name, element) = all(word, item, must).into_iter().nth(AT.load(Ordering::SeqCst)).unzip();
    *NAME.lock().unwrap() = name;
    view().w(PHONE).children(element.into_iter().collect::<Vec<_>>())
}

#[component]
fn Blank() -> impl IntoElement {
    shown(" ", "word", "word")
}

#[component]
fn Emptied() -> impl IntoElement {
    shown(" ", " ", "word")
}

#[component]
fn Long() -> impl IntoElement {
    shown(LONG_LABEL, LONG_LABEL, LONG_LABEL)
}

/// What each of [`all`] does wrong under `check`, by its name.
fn wrongs(check: fn() -> Vec<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    for at in 0.. {
        AT.store(at, Ordering::SeqCst);
        let found = std::panic::catch_unwind(check);
        let Some(name) = *NAME.lock().unwrap() else { break };
        match found {
            Ok(found) if found.is_empty() => {}
            Ok(found) => wrong.push(format!("{at} {name}: {found:?}")),
            Err(e) => wrong.push(format!("{at} {name}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default())),
        }
    }
    wrong
}

/// The rows of the console below its prompt, which are blank as any console's.
const CONSOLE: usize = 14;

/// The blank lines of the one shown beside a console's own.
fn wordless(app: &Headless) -> Vec<String> {
    let own = if *NAME.lock().unwrap() == Some("terminal_view") { CONSOLE } else { 0 };
    app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text.trim().is_empty())).skip(own).map(|_| "a blank line".to_string()).collect()
}

/// The lines that say nothing.
fn silent() -> Vec<String> {
    wordless(&start_wide::<Blank>(PHONE).0)
}

/// The lines and controls left where every entry says nothing.
fn left() -> Vec<String> {
    wordless(&start_wide::<Emptied>(PHONE).0)
}

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start_wide::<Long>(PHONE);
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// The buttons a touch presses two of, where words are long; the sharps of a keyboard lie over its naturals, as on any.
fn crossed() -> Vec<String> {
    let (_, seen) = start_wide::<Long>(PHONE);
    if *NAME.lock().unwrap() == Some("keyboard") {
        return vec![];
    }
    let shared = shared_touches(&seen.lock().unwrap());
    shared
}

/// One after the other, as all use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, emptied, long, shared) = (wrongs(silent), wrongs(left), wrongs(squeezed), wrongs(crossed));
    assert!(blank.is_empty() && emptied.is_empty() && long.is_empty() && shared.is_empty(), "BLANK\n{}\nEMPTIED\n{}\nLONG\n{}\nSHARED\n{}", blank.join("\n"), emptied.join("\n"), long.join("\n"), shared.join("\n"));
}
