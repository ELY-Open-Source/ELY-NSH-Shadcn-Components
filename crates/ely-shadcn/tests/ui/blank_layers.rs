//! Layers and players whose optional words are a single space have no control for them, those of which nothing is left have none at all, and long words keep to a narrow phone.

use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

use ely_nsh_shadcn::*;
use nsh_core::prelude::{text, *};

use crate::{LONG_LABEL, blanks, past_width, shared_touches, start_wide};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// Every layer and player with `word` for each optional text, `item` for each entry of its lists and `must` for its name.
fn all(word: &'static str, item: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let two = || -> Vec<SharedString> { vec![item.into(), " ".into()] };
    let mut all = vec![];
    for variant in [ActionSheetVariant::Grouped, ActionSheetVariant::Joined] {
        all.push(("action_sheet", action_sheet().open(true).title(must).message(word).actions(two()).danger(item).cancel(word).variant(variant).into_element()));
    }
    for variant in [AlertDialogVariant::Default, AlertDialogVariant::Destructive] {
        all.push(("alert_dialog", alert_dialog().open(true).title(must).body(word).confirm(word).cancel(word).variant(variant).into_element()));
    }
    for variant in [AudioPlayerVariant::Default, AudioPlayerVariant::Strip] {
        all.push(("audio_player", ely_nsh_shadcn::audio_player().src("a.mp3").title(must).source(word).peaks(vec![0.2, 0.8, 0.5]).labels(words(word, 12)).variant(variant).into_element()));
    }
    for variant in [BannerVariant::Default, BannerVariant::Warning] {
        all.push(("banner", banner().message(must).action(word).dismiss(word).variant(variant).into_element()));
    }
    for variant in [CalloutVariant::Default, CalloutVariant::Warning] {
        all.push(("callout", callout().title(must).body(word).variant(variant).into_element()));
    }
    for variant in [CameraCaptureVariant::Photo, CameraCaptureVariant::Scan] {
        all.push(("camera_capture", camera_capture().label(must).src(word).labels(words(word, 12)).variant(variant).into_element()));
    }
    for variant in [CarouselVariant::Default, CarouselVariant::Peek] {
        all.push(("carousel", carousel().label(must).images(two()).captions(words(word, 2)).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [CoachmarkVariant::Default, CoachmarkVariant::Primary] {
        all.push(("coachmark", coachmark().target(must).title(word).body(word).dismiss(word).variant(variant).into_element()));
    }
    for variant in [DialogVariant::Default, DialogVariant::Destructive] {
        all.push(("dialog", dialog().open(true).title(must).close(word).child(text("x")).variant(variant).into_element()));
    }
    for variant in [DrawerVariant::Right, DrawerVariant::Left, DrawerVariant::Bottom] {
        all.push(("drawer", drawer().open(true).title(must).close(word).grabber(word).child(text("x")).variant(variant).into_element()));
    }
    for variant in [FullscreenModalVariant::Default, FullscreenModalVariant::Wide] {
        all.push(("fullscreen_modal", fullscreen_modal().open(true).title(must).close(word).action(word).child(text("x")).variant(variant).into_element()));
    }
    for variant in [HoverCardVariant::Default, HoverCardVariant::Compact] {
        all.push(("hover_card", hover_card().trigger(must).title(word).subtitle(word).body(word).values(two()).labels(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [ImageCompareVariant::Wipe, ImageCompareVariant::Fade] {
        all.push(("image_compare", image_compare().before("a.png").after("b.png").labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [ImageCropperVariant::Default, ImageCropperVariant::Plain] {
        all.push(("image_cropper", image_cropper().src("a.png").label(must).aspects(two()).labels(words(word, 8)).variant(variant).into_element()));
    }
    for variant in [ImageGalleryVariant::Grid, ImageGalleryVariant::Strip] {
        all.push(("image_gallery", image_gallery().label(must).images(two()).captions(words(word, 2)).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [InlineConfirmVariant::Destructive, InlineConfirmVariant::Primary] {
        all.push(("inline_confirm", inline_confirm().action(must).prompt(word).confirm(word).cancel(word).done(word).variant(variant).into_element()));
    }
    for variant in [LightboxVariant::Default, LightboxVariant::Blur] {
        all.push(("lightbox", lightbox().open(true).images(two()).captions(words(word, 2)).controls(words(word, 6)).counter(word).variant(variant).into_element()));
    }
    for variant in [MediaControlsVariant::Default, MediaControlsVariant::Float] {
        all.push(("media_controls", media_controls().label(must).duration(90.0).labels(words(word, 10)).variant(variant).into_element()));
    }
    for variant in [MiniPlayerVariant::Default, MiniPlayerVariant::Card] {
        all.push(("mini_player", mini_player().src(word).title(word).progress(0.4).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [NotificationVariant::Default, NotificationVariant::Row] {
        all.push(("notification", notification().title(must).body(word).time(word).actions(two()).dismiss(word).unread(word).variant(variant).into_element()));
    }
    for variant in [NotificationCenterVariant::Default, NotificationCenterVariant::Inline] {
        all.push(("notification_center", notification_center().label(must).open(word).title(word).actions(two()).empty(word).items(vec![two(), words(word, 4)]).variant(variant).into_element()));
    }
    for variant in [OverlayVariant::Default, OverlayVariant::Blur] {
        all.push(("overlay", ely_nsh_shadcn::overlay().open(true).message(word).detail(word).dismiss(word).child(view().h(px(300.0))).variant(variant).into_element()));
    }
    for variant in [PlaybackSpeedVariant::Default, PlaybackSpeedVariant::Slider] {
        all.push(("playback_speed", playback_speed().label(must).normal(word).variant(variant).into_element()));
    }
    for variant in [PlaylistVariant::List, PlaylistVariant::Card] {
        all.push(("playlist", playlist().label(must).tracks(two()).durations(words(word, 2)).count(word).current_label(word).variant(variant).into_element()));
    }
    for variant in [PopoverVariant::Default, PopoverVariant::Flush] {
        all.push(("popover", popover().trigger(must).title(word).close(word).open(true).child(text("x")).variant(variant).into_element()));
    }
    for variant in [ScrubberVariant::Default, ScrubberVariant::Chapters] {
        all.push(("scrubber", scrubber().label(must).duration(90.0).marks(vec![0.0, 30.0]).chapters(two()).buffer_label(word).variant(variant).into_element()));
    }
    for variant in [SubtitleTrackVariant::Overlay, SubtitleTrackVariant::Transcript] {
        all.push(("subtitle_track", subtitle_track().label(must).off(word).tracks(two()).cues(two()).times(vec![0.0, 5.0]).value(1_u32).variant(variant).into_element()));
    }
    for variant in [TourVariant::Default, TourVariant::Primary] {
        all.push(("tour", tour().start(must).targets(two()).titles(two()).bodies(words(word, 2)).counter(word).keys(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [VideoPlayerVariant::Default, VideoPlayerVariant::Theater] {
        all.push(("video_player", video_player().src("a.mp4").title(must).poster(word).labels(words(word, 14)).cues(two()).times(vec![0.0, 5.0]).variant(variant).into_element()));
    }
    for variant in [VolumeControlVariant::Default, VolumeControlVariant::Meter] {
        all.push(("volume_control", volume_control().label(must).mute(word).unmute(word).variant(variant).into_element()));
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
    let (app, _) = start_wide::<Blank>(PHONE);
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// The lines and controls left where every entry says nothing.
fn left() -> Vec<String> {
    let (app, _) = start_wide::<Emptied>(PHONE);
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start_wide::<Long>(PHONE);
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// The buttons a touch presses two of, where words are long.
fn crossed() -> Vec<String> {
    let (_, seen) = start_wide::<Long>(PHONE);
    let shared = shared_touches(&seen.lock().unwrap());
    shared
}

/// One after the other, as all use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, emptied, long, shared) = (wrongs(silent), wrongs(left), wrongs(squeezed), wrongs(crossed));
    assert!(blank.is_empty() && emptied.is_empty() && long.is_empty() && shared.is_empty(), "BLANK\n{}\nEMPTIED\n{}\nLONG\n{}\nSHARED\n{}", blank.join("\n"), emptied.join("\n"), long.join("\n"), shared.join("\n"));
}
