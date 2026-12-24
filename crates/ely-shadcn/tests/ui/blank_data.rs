//! Tables, lists and desktop frames whose optional words are a single space have no control for them, those of which nothing is left have none at all, and long words keep to a narrow phone.

use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

use ely_nsh_shadcn::*;
use nsh_core::prelude::*;

use crate::{LONG_LABEL, blanks, past_width, start};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// Every data and desktop component with `word` for each optional text, `item` for each entry of its lists and `must` for its name.
fn all(word: &'static str, item: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let two = || -> Vec<SharedString> { vec![item.into(), " ".into()] };
    // An empty cell among others is the app's data; a row of them has nothing to show.
    let cells = || vec![words("a", 2), words(" ", 2)];
    let mut all = vec![];
    for variant in [CardGridVariant::Grid, CardGridVariant::Masonry] {
        all.push(("card_grid", card_grid().label(must).titles(two()).meta(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [ComparisonVariant::Table, ComparisonVariant::Columns] {
        all.push(("comparison", comparison().label(must).products(two()).features(two()).values(cells()).marks(words(word, 2)).recommended(word).variant(variant).into_element()));
    }
    for variant in [DataTableVariant::Default, DataTableVariant::Striped, DataTableVariant::Ledger] {
        all.push(("data_table", data_table().columns(two()).rows(cells()).label(must).empty(word).sort(word).variant(variant).into_element()));
        all.push(("data_table empty", data_table().columns(two()).rows(Vec::<Vec<SharedString>>::new()).label(must).empty(word).variant(variant).into_element()));
    }
    for variant in [DescriptionListVariant::Rows, DescriptionListVariant::Cells] {
        all.push(("description_list", description_list().title(word).terms(two()).details(two()).variant(variant).into_element()));
    }
    for variant in [DiffViewerVariant::Split, DiffViewerVariant::Unified] {
        all.push(("diff_viewer", diff_viewer().label(must).titles(words(word, 2)).before(words("a", 1)).after(words("b", 1)).counts(words(word, 2)).modes(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [DockLayoutVariant::Framed, DockLayoutVariant::Flush] {
        all.push(("dock_layout", view().h(px(500.0)).child(dock_layout().label(must).panels(vec![item.into(), " ".into(), item.into(), " ".into()]).bodies(words(word, 4)).labels(words(word, 2)).variant(variant)).into_element()));
    }
    for variant in [EditableTableVariant::Default, EditableTableVariant::Plain] {
        all.push(("editable_table", editable_table().label(must).columns(two()).rows(cells()).edit(word).invalid(word).variant(variant).into_element()));
    }
    for variant in [FeedVariant::Stream, FeedVariant::Cards] {
        all.push(("feed", feed().label(must).authors(words(word, 2)).posts(two()).times(words(word, 2)).more(word).fresh(word).unread(2_u32).variant(variant).into_element()));
    }
    for variant in [GanttChartVariant::Default, GanttChartVariant::Outline] {
        all.push(("gantt_chart", gantt_chart().label(must).tasks(two()).starts(vec![1, 2]).durations(vec![2, 2]).today(2_u32).marks(words(word, 2)).bar(word).variant(variant).into_element()));
    }
    for variant in [InspectorVariant::Panel, InspectorVariant::Flush] {
        all.push(("inspector", inspector().label(must).sections(two()).counts(vec![2, 1]).fields(vec![item.into(), " ".into(), item.into()]).values(words("a", 3)).empty(word).variant(variant).into_element()));
        all.push(("inspector empty", inspector().label(must).empty(word).variant(variant).into_element()));
    }
    for variant in [JsonViewerVariant::Tree, JsonViewerVariant::Text] {
        all.push(("json_viewer", json_viewer().label(must).source(r#"{"a":[1]}"#).expand(word).collapse(word).copy(word).copied(word).variant(variant).into_element()));
    }
    for variant in [KanbanVariant::Board, KanbanVariant::Lanes] {
        all.push(("kanban", kanban().label(must).columns(two()).cards(two()).lanes(vec![0, 0]).add(word).shift(word).empty(word).variant(variant).into_element()));
    }
    all.push(("keyboard_shortcut_help", keyboard_shortcut_help().groups(two()).members(vec![0, 1]).actions(two()).keys(words("Ctrl+K", 2)).labels(words(word, 8)).variant(KeyboardShortcutHelpVariant::Card).into_element()));
    for variant in [KpiStripVariant::Default, KpiStripVariant::Muted] {
        all.push(("kpi_strip", kpi_strip().label(must).items(two()).values(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [ListVariant::Rows, ListVariant::Index] {
        all.push(("list", view().h(px(300.0)).child(ely_nsh_shadcn::list().label(must).items(two()).descriptions(words(word, 2)).empty(word).variant(variant)).into_element()));
        all.push(("list empty", view().h(px(300.0)).child(ely_nsh_shadcn::list().label(must).empty(word).variant(variant)).into_element()));
    }
    for variant in [LogViewerVariant::Console, LogViewerVariant::Bare] {
        all.push(("log_viewer", log_viewer().label(must).lines(two()).placeholder(word).clear(word).levels(words(word, 2)).follow(word).paused(word).variant(variant).into_element()));
    }
    for variant in [PivotTableVariant::Default, PivotTableVariant::Heat] {
        all.push(("pivot_table", pivot_table().label(must).row_field(word).column_field(word).rows(two()).columns(two()).values(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).total(word).variant(variant).into_element()));
    }
    for variant in [PreferencesWindowVariant::Window, PreferencesWindowVariant::Plain] {
        all.push(("preferences_window", preferences_window().labels(words(word, 3)).categories(two()).members(vec![0, 0]).rows(two()).hints(words(word, 2)).choices(vec![vec![], two()]).values(vec![1, 0]).variant(variant).into_element()));
    }
    for variant in [PropertyGridVariant::Panel, PropertyGridVariant::Bare] {
        all.push(("property_grid", property_grid().title(word).groups(two()).members(vec![0, 1]).properties(two()).values(words("a", 2)).placeholder(word).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [SplitPaneVariant::Columns, SplitPaneVariant::Rows] {
        all.push(("split_pane", view().h(px(400.0)).child(split_pane().label(must).panes(words(word, 2)).bodies(words(word, 2)).variant(variant)).into_element()));
    }
    for variant in [StatCardVariant::Default, StatCardVariant::Primary] {
        all.push(("stat_card", stat_card().label(must).value(word).delta(word).up(word).down(word).period(word).variant(variant).into_element()));
    }
    for variant in [StatusBarVariant::Default, StatusBarVariant::Primary] {
        all.push(("status_bar", status_bar().label(must).items(words(word, 2)).values(two()).message(word).variant(variant).into_element()));
    }
    for variant in [TabbedDocumentVariant::Default, TabbedDocumentVariant::Line] {
        all.push(("tabbed_document", view().h(px(400.0)).child(tabbed_document().label(must).names(two()).bodies(words(word, 2)).edited(vec![0]).labels(words(word, 5)).variant(variant)).into_element()));
        all.push(("tabbed_document empty", view().h(px(400.0)).child(tabbed_document().label(must).labels(words(word, 5)).variant(variant)).into_element()));
    }
    for variant in [TimelineVariant::Rail, TimelineVariant::Stacked] {
        all.push(("timeline", timeline().label(must).events(two()).times(words(word, 2)).details(words(word, 2)).now(word).current(0_u32).variant(variant).into_element()));
    }
    for variant in [TrayMenuVariant::Default, TrayMenuVariant::Icon] {
        all.push(("tray_menu", tray_menu().label(must).tooltip(word).title(word).items(two()).variant(variant).into_element()));
    }
    for variant in [TreeTableVariant::Table, TreeTableVariant::Outline] {
        all.push(("tree_table", tree_table().label(must).columns(two()).rows(cells()).depths(vec![0, 0]).variant(variant).into_element()));
    }
    for variant in [WindowControlsVariant::Windows, WindowControlsVariant::Mac] {
        all.push(("window_controls", window_controls().labels(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [WindowTitleBarVariant::Leading, WindowTitleBarVariant::Centered] {
        all.push(("window_title_bar", window_title_bar().title(must).document(word).edited(word).variant(variant).children(Vec::<AnyElement>::new()).into_element()));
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

/// The lines that say nothing.
fn silent() -> Vec<String> {
    let (app, _) = start::<Blank>();
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// The lines and controls left where every entry says nothing.
fn left() -> Vec<String> {
    let (app, _) = start::<Emptied>();
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start::<Long>();
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// One after the other, as all use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, emptied, long) = (wrongs(silent), wrongs(left), wrongs(squeezed));
    assert!(blank.is_empty() && emptied.is_empty() && long.is_empty(), "BLANK\n{}\nEMPTIED\n{}\nLONG\n{}", blank.join("\n"), emptied.join("\n"), long.join("\n"));
    an_entry_keeps_its_place_past_a_nameless_one();
}

/// A nameless entry before `b`.
fn after_blank() -> Vec<SharedString> {
    vec![" ".into(), "b".into()]
}

#[component]
fn Skipping() -> impl IntoElement {
    let said = signal(Vec::<String>::new());
    let note = move |of: &'static str| move |i: &u32| said.update(|s| s.push(format!("{of}{i}")));
    let at = AT.load(Ordering::SeqCst);
    let element = match at {
        0 => card_grid().label("l").titles(after_blank()).on_select(note("card")).into_element(),
        1 => view().h(px(200.0)).child(ely_nsh_shadcn::list().label("l").items(after_blank()).on_select(note("row"))).into_element(),
        2 => timeline().label("l").events(after_blank()).on_select(note("event")).into_element(),
        3 => gantt_chart().label("l").tasks(after_blank()).starts(vec![1, 2]).durations(vec![2, 2]).on_select(note("task")).into_element(),
        4 => tabbed_document().label("l").names(after_blank()).bodies(vec!["none".into(), "text of b".into()]).on_select(note("file")).into_element(),
        _ => data_table().label("l").columns(vec!["c".into()]).rows(vec![vec![" ".into()], vec!["b".into()]]).on_select(note("line")).into_element(),
    };
    view().w(PHONE).child(element).child(nsh_core::prelude::text(move || format!("said:{}", said.get().join(" "))))
}

#[component]
fn Categories() -> impl IntoElement {
    preferences_window().labels(words("w", 3)).categories(after_blank()).members(vec![0, 1]).rows(vec!["hidden".into(), "seen".into()])
}

/// In one test with the rest of what uses [`AT`].
fn an_entry_keeps_its_place_past_a_nameless_one() {
    for (at, told) in ["card1", "row1", "event1", "task1", "file1", "line1"].into_iter().enumerate() {
        AT.store(at, Ordering::SeqCst);
        let (mut app, _) = start::<Skipping>();
        if at == 4 {
            assert!(app.shows("text of b"), "the first file with a name is not the one shown: {:?}", app.screen().texts());
        }
        app.press(if at == 5 { "b" } else { "label:b" }).unwrap();
        assert!(app.settle(), "{told}: the app never settled");
        assert!(app.shows(&format!("said:{told}")), "{told}: {:?}", app.screen().texts());
    }
}

#[test]
fn the_first_category_with_a_name_is_the_one_shown() {
    let (app, _) = start::<Categories>();
    assert!(app.shows("seen") && !app.shows("hidden"), "{:?}", app.screen().texts());
}
