//! Layers and players whose entries have no name leave them out and keep the others' indices; opened, they keep to a narrow phone.

use ely_nsh_shadcn::*;
use nsh_core::{EventKind, MountItem, NodeId, platform::Os, prelude::{text, *}};

use crate::{LONG_LABEL, SCREEN, Seen, blanks, changing_nav::{blinking, stays_shut}, frame_of, listens, past_width, shared_touches, start, start_wide, touch_target};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `words` as shared strings.
fn names<const N: usize>(words: [&'static str; N]) -> Vec<SharedString> {
    words.map(SharedString::from).to_vec()
}

#[component]
fn Stops() -> impl IntoElement {
    let said = signal(String::new());
    let walk = tour().start("start").targets(names(["gain", " ", "clock"])).titles(names(["one", "two", " "])).counter("step {n} of {total}").keys(names(["back", "next", "skip", "done"]));
    view().child(walk.on_step(move |i: &u32| said.set(format!("step {i}")))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_tour_passes_over_a_stop_without_a_name() {
    let (mut app, _) = start::<Stops>();
    app.press("label:start").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("step 1 of 2"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:step 2") && app.shows("step 2 of 2") && app.shows("done"), "{:?}", app.screen().texts());
}

#[component]
fn BlinkingStop() -> impl IntoElement {
    let stop = blinking("entry");
    tour().start("popup").targets(move || stop.get()).titles(names(["title"]))
}

#[test]
fn a_stop_that_is_gone_does_not_open_again() {
    stays_shut::<BlinkingStop>("title");
}

#[component]
fn Tracks() -> impl IntoElement {
    let said = signal(String::new());
    let queue = playlist().label("queue").tracks(names(["intro", " ", "outro"])).durations(names(["01:00", "01:00", "01:00"])).count("{n} tracks");
    view().child(queue.on_select(move |i: &u32| said.set(format!("pick {i}")))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_track_without_a_name_is_neither_listed_nor_counted() {
    let (mut app, _) = start::<Tracks>();
    assert!(app.shows("2 tracks") && app.shows("02:00"), "{:?}", app.screen().texts());
    app.press("label:outro").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:pick 2"), "{:?}", app.screen().texts());
}

#[component]
fn Cues() -> impl IntoElement {
    let said = signal(String::new());
    let track = subtitle_track().label("captions").cues(names(["hello", " ", "bye"])).times(vec![0.0, 5.0, 9.0]).variant(SubtitleTrackVariant::Transcript);
    view().child(track.on_seek(move |to: &f64| said.set(format!("seek {to}")))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_caption_after_one_without_words_seeks_to_its_own_time() {
    let (mut app, _) = start::<Cues>();
    app.press("label:bye").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:seek 9"), "{:?}", app.screen().texts());
}

#[component]
fn Inbox() -> impl IntoElement {
    view().child(notification_center().label("inbox").title("inbox").open("{n} new").items(vec![names(["deployed"]), names([" ", "lost"])]))
}

#[test]
fn a_notice_without_a_title_is_neither_listed_nor_counted() {
    let (mut app, _) = start::<Inbox>();
    app.press("label:1 new").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("deployed") && !app.shows("lost"), "{:?}", app.screen().texts());
}

/// Every one that opens, with `word` for each of its texts and `must` for its name.
fn opening(word: &'static str, must: &'static str) -> View {
    view()
        .w(PHONE)
        .gap(px(16.0))
        .child(inline_confirm().action("ask").prompt(word).confirm(must).cancel(word).done(word))
        .child(tour().start("walk").targets(names([must, must])).titles(names([word, word])).bodies(names([word, word])).counter(word).keys(names([word, word, word, word])))
}

#[component]
fn Silent() -> impl IntoElement {
    opening(" ", "word")
}

#[component]
fn Wordy() -> impl IntoElement {
    opening(LONG_LABEL, LONG_LABEL)
}

#[test]
fn opened_they_say_no_blank_line() {
    for name in ["label:ask", "label:walk"] {
        let (mut app, _) = start_wide::<Silent>(PHONE);
        app.press(name).unwrap();
        assert!(app.settle(), "the app never settled");
        assert_eq!(blanks(&app), 0, "{name}: {:?}", app.screen().texts());
    }
}

#[test]
fn opened_they_keep_long_words_to_a_narrow_phone() {
    for name in ["label:ask", "label:walk"] {
        let (mut app, seen) = start_wide::<Wordy>(PHONE);
        app.press(name).unwrap();
        assert!(app.settle(), "the app never settled");
        let seen = seen.lock().unwrap();
        let (past, shared) = (past_width(&app, &seen, PHONE), shared_touches(&seen));
        assert!(past.is_empty() && shared.is_empty(), "{name}: {past:?} {shared:?}");
    }
}

#[component]
fn Rate() -> impl IntoElement {
    view().w(PHONE).child(playback_speed().label(LONG_LABEL).normal("normal"))
}

#[test]
fn the_rate_stands_clear_of_a_long_label() {
    let (app, _) = start_wide::<Rate>(PHONE);
    let bounds = |words: &str| app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == words)).unwrap().bounds;
    let (label, rate) = (bounds(LONG_LABEL), bounds("normal"));
    assert!(!label.intersects(&rate), "{label:?} {rate:?}");
}

#[component]
fn Uncounted() -> impl IntoElement {
    lightbox().open(true).images(names(["a.png"])).controls(names(["back", "on", "close"])).counter(" ")
}

#[test]
fn the_close_button_keeps_its_corner_without_a_counter() {
    let (_, seen) = start::<Uncounted>();
    let seen = seen.lock().unwrap();
    let close = seen.iter().find_map(|item| match item {
        MountItem::ViewProps { id, props } if props.accessibility.label.as_deref() == Some("close") => frame_of(&seen, *id),
        _ => None,
    }).unwrap();
    assert!(close.origin.x > SCREEN.width / 2.0, "{close:?}");
}

/// What the app last heard, shown as `said:`.
fn heard(said: Signal<String>) -> impl IntoElement {
    text(move || format!("said:{}", said.get()))
}

/// Every switch of the players with the word for one of its states only: `off` for those it starts in, else for the others.
fn switches(off: bool) -> View {
    let pair = |a: &'static str, b: &'static str| if off { [a, " "] } else { [" ", b] };
    let ([play, pause], [mute, unmute], [once, again]) = (pair("play", "play"), pair("mute", "mute"), pair("loop", "loop"));
    view()
        .child(media_controls().label("a").duration(60.0).labels(names([play, pause])))
        .child(mini_player().title("b").labels(names([play, pause])))
        .child(ely_nsh_shadcn::audio_player().src("a.mp3").title("c").labels(names([play, pause, "", "", "", "", "", again, once])))
        .child(volume_control().label("d").value(0.5).mute(mute).unmute(unmute))
        .child(camera_capture().label("e").labels(if off { names(["", "", "", "flash", ""]) } else { names(["", "", "flash", "", ""]) }))
}

#[component]
fn Started() -> impl IntoElement {
    switches(true)
}

#[component]
fn Turned() -> impl IntoElement {
    switches(false)
}

fn stays_switchable<C: Component>()
where
    C::Props: Default,
{
    let (mut app, _) = start::<C>();
    for name in ["label:play >> nth=0", "label:play >> nth=1", "label:play >> nth=2", "label:mute", "label:loop", "label:flash"] {
        for turn in 0..3 {
            app.press(name).unwrap_or_else(|e| panic!("{name} at turn {turn}: {e}"));
            assert!(app.settle(), "the app never settled");
        }
    }
}

#[test]
fn a_switch_with_one_word_can_always_be_turned_back() {
    stays_switchable::<Started>();
    stays_switchable::<Turned>();
}

#[component]
fn Screen() -> impl IntoElement {
    video_player().src("a.mp4").title("film").labels(names(["play", "", "", "", "", "", "mute", "", "full", "", "", "captions"])).cues(names(["hello"])).times(vec![0.0])
}

#[test]
fn a_film_with_one_word_for_each_switch_can_always_be_turned_back() {
    let (mut app, _) = start::<Screen>();
    // The full screen has a button of its own over the page's, and is gone with it.
    for name in ["label:mute", "label:mute", "label:captions", "label:captions", "label:play", "label:play", "label:full", "label:full >> nth=0", "label:full"] {
        app.press(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(app.settle(), "the app never settled");
    }
}

#[component]
fn Unanswered() -> impl IntoElement {
    let said = signal(String::new());
    view().child(inline_confirm().action("erase").on_confirm(move || said.set("confirm".into()))).child(heard(said))
}

#[test]
fn a_question_without_words_is_answered_by_its_action() {
    let (mut app, _) = start::<Unanswered>();
    app.press("label:erase").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("said:confirm"));
    app.press("label:erase").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:confirm"), "{:?}", app.screen().texts());
}

/// An alert over the whole screen with `confirm` for its button.
fn alert(confirm: &'static str) -> View {
    let said = signal(String::new());
    view().size_full().child(alert_dialog().open(true).title("erase").confirm(confirm).on_cancel(move || said.set("cancel".into()))).child(heard(said))
}

#[component]
fn Silenced() -> impl IntoElement {
    alert(" ")
}

#[component]
fn Answerable() -> impl IntoElement {
    alert("yes")
}

#[test]
fn an_alert_without_a_button_is_left_by_a_press_beside_it() {
    let left = |(mut app, seen): (nsh_testing::Headless, Seen)| {
        let scrim = {
            let seen = seen.lock().unwrap();
            let bare = |id: NodeId| !seen.iter().any(|item| matches!(item, MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role != AccessibilityRole::None));
            seen.iter().find_map(|item| match item {
                MountItem::Events { id, .. } if listens(&seen, *id, EventKind::Press) && bare(*id) => Some(*id),
                _ => None,
            }).expect("nothing beside the alert takes a press")
        };
        app.press_at(&format!("view:{scrim}"), point(px(8.0), px(8.0))).unwrap();
        assert!(app.settle(), "the app never settled");
        app.shows("said:cancel")
    };
    assert!(left(start::<Silenced>()));
    assert!(!left(start::<Answerable>()));
}

#[component]
fn Untitled() -> impl IntoElement {
    view().child(notification_center().label("inbox").items(vec![names(["deployed"])])).child(popover().trigger("share").child(text("link")))
}

#[test]
fn a_layer_without_a_title_goes_by_what_opened_it() {
    for (name, shown) in [("label:inbox", "deployed"), ("label:share", "link")] {
        let (mut app, seen) = start::<Untitled>();
        app.press(name).unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(shown) && blanks(&app) == 0, "{:?}", app.screen().texts());
        let nameless = seen.lock().unwrap().iter().any(|item| matches!(item, MountItem::ViewProps { props, .. } if props.accessibility.role == AccessibilityRole::Dialog && props.accessibility.label.as_deref().is_none_or(|l| l.trim().is_empty())));
        assert!(!nameless, "{name} opened a dialog without a name");
    }
}

#[component]
fn Short() -> impl IntoElement {
    view().child(coachmark().target("i")).child(tour().start("go").targets(names(["j"])))
}

#[test]
fn a_target_with_a_short_name_takes_a_finger() {
    let (app, seen) = start::<Short>();
    for name in ["i", "j"] {
        let target = touch_target(&app, &seen, name);
        assert!(target.width >= px(44.0) && target.height >= px(44.0), "{name}: {target:?}");
    }
}

#[component]
fn Chapterless() -> impl IntoElement {
    view()
        .child(scrubber().label("a").value(50.0).duration(100.0).marks(vec![0.0, 40.0]).chapters(names(["start", " "])).variant(ScrubberVariant::Chapters))
        .child(scrubber().label("b").value(50.0).duration(100.0).marks(vec![0.0, 40.0]).chapters(names(["start"])).variant(ScrubberVariant::Chapters))
}

#[test]
fn a_chapter_without_a_name_leaves_no_blank_line() {
    let (app, _) = start::<Chapterless>();
    assert_eq!(blanks(&app), 0, "{:?}", app.screen().texts());
}

#[component]
fn Tags() -> impl IntoElement {
    view().w(PHONE).child(image_compare().before("a.png").after("b.png").labels(names([LONG_LABEL, "Another line of words that is too long to fit", "split"])).value(0.5))
}

#[test]
fn the_names_of_two_pictures_stand_clear_of_each_other() {
    let (app, _) = start_wide::<Tags>(PHONE);
    let bounds = |words: &str| app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with(words))).unwrap().bounds;
    let (before, after) = (bounds("An unusually"), bounds("Another line"));
    assert!(!before.intersects(&after), "{before:?} {after:?}");
}

#[component]
fn Pictureless() -> impl IntoElement {
    lightbox().open(true).captions(names(["old"])).controls(names(["back", "on", "close"])).counter("{n} / {total}")
}

#[test]
fn a_lightbox_without_pictures_shows_nothing() {
    let (app, seen) = start::<Pictureless>();
    assert!(app.screen().texts().is_empty(), "{:?}", app.screen().texts());
    assert!(!seen.lock().unwrap().iter().any(|item| matches!(item, MountItem::ViewProps { props, .. } if props.accessibility.label.is_some())));
}

#[component]
fn Times() -> impl IntoElement {
    let said = signal(String::new());
    let hear = move |to: &f64| said.set(format!("seek {to}"));
    view()
        .child(media_controls().label("a").at(90.0).duration(60.0).labels(names(["", "", "past"])).on_seek(hear))
        .child(media_controls().label("b").at(f64::INFINITY).duration(60.0).labels(names(["", "", "endless"])).on_seek(hear))
        .child(media_controls().label("c").at(30.0).labels(names(["", "", "", "live"])).on_seek(hear))
        .child(subtitle_track().label("d").cues(names(["before"])).times(vec![-5.0]).variant(SubtitleTrackVariant::Transcript).on_seek(hear))
        .child(heard(said))
}

#[test]
fn a_seek_goes_from_the_time_shown_to_one_there_is() {
    let (mut app, _) = start::<Times>();
    for (name, to) in [("past", 50), ("endless", 50), ("live", 40), ("before", 0)] {
        app.press(&format!("label:{name}")).unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(&format!("said:seek {to}")), "{name}: {:?}", app.screen().texts());
    }
}

#[component]
fn Endless() -> impl IntoElement {
    view()
        .child(scrubber().label("a").value(f64::INFINITY))
        .child(scrubber().label("b").duration(60.0).buffered(f64::INFINITY).buffer_label("loaded"))
}

#[test]
fn a_position_without_an_end_reads_as_a_time() {
    let (app, seen) = start::<Endless>();
    assert!(app.screen().texts().iter().all(|t| t.len() <= 6), "{:?}", app.screen().texts());
    let said = seen.lock().unwrap().iter().any(|item| matches!(item, MountItem::ViewProps { props, .. } if props.accessibility.label.as_deref() == Some("loaded 01:00")));
    assert!(said, "the bar is full and said to be empty");
}

#[component]
fn Between() -> impl IntoElement {
    playback_speed().label("speed").normal("normal").value(1.1)
}

#[test]
fn a_rate_that_is_not_offered_is_not_the_normal_one() {
    let (app, _) = start::<Between>();
    assert!(app.shows("1.1×") && !app.shows("normal"), "{:?}", app.screen().texts());
}

#[component]
fn Locked() -> impl IntoElement {
    let said = signal(String::new());
    let crop = image_cropper().src("a.png").label("crop").aspects(names(["free", "1:1", "1e308:1", "1:1e308"])).labels(names(["frame", "tl", "tr", "bl", "br"]));
    view().w(px(360.0)).child(crop.on_change(move |r: &Vec<f64>| said.set(format!("rect {:.2} {:.2}", r[2], r[3])))).child(heard(said))
}

#[test]
fn a_locked_corner_follows_the_keys_up_and_down() {
    let (mut app, _) = start::<Locked>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press("label:1:1").unwrap();
    assert!(app.settle(), "the app never settled");
    let rect = |app: &nsh_testing::Headless| app.screen().texts().into_iter().find(|t| t.starts_with("said:")).unwrap().to_string();
    let before = rect(&app);
    for _ in 0..5 {
        app.press_key("tab").unwrap();
    }
    app.press_key("up").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_ne!(rect(&app), before);
}

#[test]
fn a_shape_no_frame_has_still_leaves_a_frame() {
    for shape in ["1e308:1", "1:1e308"] {
        let (mut app, _) = start::<Locked>();
        app.press(&format!("label:{shape}")).unwrap();
        assert!(app.settle(), "the app never settled");
        let said = app.screen().texts().into_iter().find(|t| t.starts_with("said:rect")).unwrap();
        let sides: Vec<f64> = said["said:rect ".len()..].split(' ').map(|n| n.parse().unwrap()).collect();
        assert!(sides.iter().all(|s| *s >= 0.1), "{shape}: {said}");
    }
}

/// Whether the control called `name` was mounted disabled, where there is one.
fn closed(seen: &Seen, name: &str) -> Option<bool> {
    seen.lock().unwrap().iter().find_map(|item| match item {
        MountItem::ViewProps { props, .. } if props.accessibility.label.as_deref() == Some(name) => Some(props.accessibility.state.disabled),
        _ => None,
    })
}

#[component]
fn Timeless() -> impl IntoElement {
    let cues = names(["none", "never", "real", "late"]);
    let times = vec![f64::NAN, f64::INFINITY, 0.0];
    view()
        .child(subtitle_track().label("a").cues(cues.clone()).times(times.clone()).variant(SubtitleTrackVariant::Transcript))
        .child(subtitle_track().label("b").cues(names(["shown", "hidden"])).times(vec![0.0, f64::INFINITY]).at(f64::INFINITY).value(1_u32))
}

#[test]
fn a_caption_without_a_time_is_words_alone() {
    let (app, seen) = start::<Timeless>();
    let texts = app.screen().texts();
    assert_eq!(texts.iter().filter(|t| t.contains("00:00")).count(), 1, "{texts:?}");
    for name in ["none", "never", "late"] {
        assert!(app.shows(name) && closed(&seen, name).is_none(), "{name}: {texts:?}");
    }
    assert!(closed(&seen, "real").is_some());
    assert!(app.shows("shown") && !app.shows("hidden"), "{texts:?}");
}

#[component]
fn Live() -> impl IntoElement {
    view().child(scrubber().label("live").value(30.0)).child(scrubber().label("known").value(30.0).duration(60.0))
}

#[test]
fn a_timeline_without_a_length_takes_no_seek() {
    let (_app, seen) = start::<Live>();
    assert_eq!((closed(&seen, "live"), closed(&seen, "known")), (Some(true), Some(false)));
}

#[component]
fn Cornered() -> impl IntoElement {
    let said = signal(String::new());
    let crop = image_cropper().src("a.png").label("crop").aspects(names(["16:9", "free"])).labels(names(["frame", "tl", "tr", "bl", "br"])).value(vec![0.85, 0.8, 0.15, 0.2]);
    view().w(px(320.0)).child(crop.on_change(move |r: &Vec<f64>| said.set(format!("rect {} {}", r[2] * 320.0, r[3] * 240.0)))).child(heard(said))
}

#[test]
fn a_frame_from_the_app_keeps_to_the_limits() {
    let sides = |app: &nsh_testing::Headless| -> Vec<f64> {
        let texts = app.screen().texts();
        let said = texts.iter().find(|t| t.starts_with("said:rect ")).unwrap_or_else(|| panic!("{texts:?}"));
        said["said:rect ".len()..].split(' ').map(|n| n.parse().unwrap()).collect()
    };
    let kept = |sides: &[f64]| sides.iter().all(|s| *s >= 48.0) && (sides[0] / sides[1] - 16.0 / 9.0).abs() < 0.01;
    let (mut app, _) = start::<Cornered>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..5 {
        app.press_key("tab").unwrap();
    }
    app.press_key("left").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(kept(&sides(&app)), "{:?}", sides(&app));
    // Freed from its shape, the frame stays the one that was shown.
    let (mut app, _) = start::<Cornered>();
    app.press("label:free").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(kept(&sides(&app)), "{:?}", sides(&app));
}
