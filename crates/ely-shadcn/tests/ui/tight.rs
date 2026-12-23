//! 0059 to 0086 in a narrow column with one letter, many words, mixed scripts and blanks: nothing leaves the column, and no control goes without a name.

use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicUsize, Ordering},
};

use ely_nsh_shadcn::*;
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

/// One letter, more words than a line holds, scripts mixed without a space, and a blank.
const WORDS: [&str; 4] = ["A", LONG_LABEL, "Deploy部署完成，preview预览", " "];

/// Which of [`WORDS`] the components are given; the engine renders on a thread of its own.
static GIVEN: AtomicUsize = AtomicUsize::new(0);

/// Held by a test while it gives words.
static TURN: Mutex<()> = Mutex::new(());

fn given() -> SharedString {
    WORDS[GIVEN.load(Ordering::SeqCst)].into()
}

macro_rules! tight {
    ($($name:ident: |$w:ident| $part:expr;)*) => {
        $(#[component]
        fn $name() -> impl IntoElement {
            let $w = given;
            view().child(view().w(COLUMN).child($part)).child(view().w(COLUMN).flex_row().child($part))
        })*

        #[test]
        fn words_of_any_length_stay_in_their_column() {
            let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
            let mut wrong = Vec::new();
            for i in 0..WORDS.len() {
                GIVEN.store(i, Ordering::SeqCst);
                $(let past = past_column(&start_desktop::<$name>());
                if !past.is_empty() {
                    wrong.push(format!("{} given {:?}: {past:?}", stringify!($name), WORDS[i]));
                })*
            }
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    };
}

tight! {
    Words: |w| ely_nsh_shadcn::text().text(w());
    Titles: |w| heading().text(w()).index(w());
    Labels: |w| label().text(w()).note(w()).required(w());
    Captions: |w| caption().text(w()).index(w());
    Codes: |w| code().text(w());
    Keys: |w| kbd().keys(vec![w(), w(), w(), w()]).action(w());
    Caps: |w| kbd().keys(vec!["Control".into(), "Shift".into(), "Command".into(), w()]);
    Links: |w| link().text(w());
    Quotes: |w| blockquote().text(w()).cite(w());
    Cuts: |w| truncate().text(w()).more(w()).less(w());
    Marks: |w| highlight().text(w()).query(w());
    Numbers: |w| number_display().value(12.0).label(w()).unit(w());
    Times: |w| relative_time().label(w());
    Readings: |w| mono_readout().label(w()).value("12").unit(w());
    Badges: |w| badge().label(w());
    Tags: |w| tag().label(w()).remove(w()).on_remove(|| {});
    Dots: |w| status_dot().label(w());
    Spins: |w| spinner().label(w());
    Bars: |w| progress_bar().label(w()).value(40.0).format(w());
    Rings: |w| progress_ring().label(w()).value(40.0);
    Bones: |w| skeleton().label(w());
    Hints: |w| tooltip().label(w()).text(w());
    Alerts: |w| alert().title(w()).body(w()).action(w()).dismiss(w());
    Empties: |w| empty_state().title(w()).body(w()).action(w());
    Counts: |w| indicator().label(w());
    Lamps: |w| led_indicator().label(w()).on(w()).off(w());
    Digits: |w| counter().label(w()).value(12u32);
}

#[component]
fn Blank() -> impl IntoElement {
    let pins = signal(0);
    view()
        .child(truncate().text(LONG_LABEL.repeat(4)).more(" ").less("less"))
        .child(tag().label("tag").remove(" ").on_remove(|| {}))
        .child(alert().title("alert").action(" ").dismiss(" "))
        .child(toast().open(true).title("toast").action(" ").dismiss(" "))
        .child(empty_state().title("empty").action(" "))
        .child(code_block().code("one").copy(" "))
        .child(tooltip().label("hint").text(" ").on_pin(move |_: &bool| pins.update(|n| *n += 1)))
        .child(nsh_core::prelude::text(move || format!("pins:{}", pins.get())))
}

#[test]
fn a_blank_word_names_no_control() {
    let (mut app, _) = start::<Blank>();
    app.press("label:hint").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("pins:0"), "{:?}", app.screen().texts());
}
