//! Forms and mobile lists whose optional words are a single space have no control for them, and long words keep to a narrow phone.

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

/// Every form and mobile component with `word` for each optional text and `must` for each it cannot do without.
fn all(word: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let inner = || vec![nsh_core::prelude::text("inner").into_element()];
    let mut all = vec![
        ("signature_pad", signature_pad().label(must).prompt(word).clear(word).undo(word).signed(word).baseline(word).into_element()),
        ("query_builder", query_builder().title(must).fields(vec![must.into(), " ".into()]).operators(vec![must.into(), " ".into()]).placeholder(word).combinators(words(word, 2)).add(word).remove(word).preview(word).into_element()),
        ("picker_wheel", picker_wheel().label(must).names(words(word, 2)).columns(vec![words(must, 3), words(must, 3)]).into_element()),
    ];
    for variant in [FormVariant::Card, FormVariant::Plain] {
        all.push(("form", form().title(must).submit(must).reset(word).message(word).variant(variant).children(inner()).into_element()));
    }
    for variant in [FormFieldVariant::Stacked, FormFieldVariant::Inline] {
        all.push(("form_field", form_field().label(must).hint(word).error(word).marker(word).required(true).variant(variant).children(inner()).into_element()));
        all.push(("form_field hint", form_field().label(must).hint(word).variant(variant).children(inner()).into_element()));
    }
    for variant in [FieldSetVariant::Default, FieldSetVariant::Card] {
        all.push(("field_set", field_set().legend(must).note(word).variant(variant).children(inner()).into_element()));
    }
    for variant in [FormSectionVariant::Default, FormSectionVariant::Card] {
        all.push(("form_section", form_section().title(must).description(word).index(word).expand(word).collapse(word).variant(variant).children(inner()).into_element()));
    }
    for variant in [FormWizardVariant::Stops, FormWizardVariant::Numbered] {
        all.push(("form_wizard", form_wizard().steps(words(must, 3)).value(1_u32).next(must).back(word).finish(must).step_label(word).variant(variant).children(inner()).into_element()));
    }
    for variant in [ValidationSummaryVariant::Default, ValidationSummaryVariant::Banner] {
        all.push(("validation_summary", validation_summary().heading(word).items(vec![must.into(), " ".into()]).fields(words(word, 2)).label(must).jump(word).variant(variant).into_element()));
    }
    for variant in [AddressFormVariant::Grid, AddressFormVariant::Column] {
        all.push(("address_form", address_form().title(must).labels(words(word, 12)).countries(words(word, 2)).error(word).variant(variant).into_element()));
    }
    for variant in [LoginFormVariant::Card, LoginFormVariant::Plain] {
        all.push(("login_form", login_form().title(must).description(word).labels(words(word, 14)).submit(must).error(word).variant(variant).into_element()));
    }
    for variant in [SignupFormVariant::Card, SignupFormVariant::Plain] {
        all.push(("signup_form", signup_form().title(must).description(word).labels(words(word, 14)).strength(words(word, 4)).strength_label(word).errors(words(word, 4)).submit(must).variant(variant).into_element()));
    }
    for variant in [PaymentCardFormVariant::Card, PaymentCardFormVariant::Plain] {
        all.push(("payment_card_form", payment_card_form().title(must).labels(words(word, 14)).errors(words(word, 4)).network(word).submit(must).variant(variant).into_element()));
    }
    for variant in [SearchBarVariant::Default, SearchBarVariant::Card] {
        all.push(("search_bar", search_bar().placeholder(must).scopes(words(word, 2)).scope_label(word).submit(word).recent_heading(word).recent(words(word, 2)).clear(word).variant(variant).into_element()));
    }
    for variant in [FilterBarVariant::Default, FilterBarVariant::Card] {
        all.push(("filter_bar", filter_bar().label(must).filters(vec![must.into(), " ".into()]).add(word).clear(word).remove(word).count(word).variant(variant).into_element()));
    }
    for variant in [FilterPanelVariant::Card, FilterPanelVariant::Plain] {
        all.push(("filter_panel", filter_panel().title(must).groups(vec![must.into(), " ".into()]).options(vec![must.into(), "a | b".into()]).apply(word).reset(word).variant(variant).into_element()));
    }
    for variant in [SortMenuVariant::Outline, SortMenuVariant::Ghost] {
        all.push(("sort_menu", sort_menu().label(must).keys(vec![must.into(), " ".into()]).ascending(word).descending(word).trigger(word).variant(variant).into_element()));
    }
    for variant in [KeyValueEditorVariant::Default, KeyValueEditorVariant::Table] {
        all.push(("key_value_editor", key_value_editor().title(must).key_label(must).value_label(must).pairs(vec!["a=1".into(), "a=2".into()]).add(word).remove(word).duplicate(word).variant(variant).into_element()));
    }
    for variant in [DynamicFieldListVariant::Default, DynamicFieldListVariant::Table] {
        all.push(("dynamic_field_list", dynamic_field_list().title(must).item_label(must).items(words("a", 2)).max(2_u32).add(word).limit(word).actions(words(word, 4)).variant(variant).into_element()));
    }
    for variant in [SurveyQuestionVariant::Single, SurveyQuestionVariant::Multi, SurveyQuestionVariant::Scale] {
        all.push(("survey_question", survey_question().question(must).options(vec![must.into(), must.into(), " ".into()]).progress(word).required(word).error(word).invalid(true).variant(variant).into_element()));
    }
    for variant in [ConsentFormVariant::Card, ConsentFormVariant::Plain] {
        all.push(("consent_form", consent_form().title(must).terms(words(must, 2)).required(word).optional(word).accept(must).decline(word).hint(word).variant(variant).into_element()));
    }
    for variant in [PullToRefreshVariant::Default, PullToRefreshVariant::Spinner] {
        all.push(("pull_to_refresh", pull_to_refresh().label(must).items(vec![must.into(), " ".into()]).labels(words(word, 6)).updated(word).variant(variant).into_element()));
    }
    for variant in [SwipeActionsVariant::Default, SwipeActionsVariant::Rounded] {
        all.push(("swipe_actions", swipe_actions().label(must).titles(words(must, 2)).details(words(word, 2)).labels(words(word, 8)).variant(variant).into_element()));
    }
    for variant in [LargeTitleHeaderVariant::Default, LargeTitleHeaderVariant::Leading] {
        all.push(("large_title_header", large_title_header().title(must).subtitle(word).placeholder(word).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [InfiniteScrollVariant::Default, InfiniteScrollVariant::Numbered] {
        all.push(("infinite_scroll", infinite_scroll().label(must).rows(vec![must.into(), " ".into()]).details(words(word, 2)).labels(words(word, 6)).error(word).variant(variant).into_element()));
        all.push(("infinite_scroll done", infinite_scroll().label(must).rows(words(must, 1)).details(words(word, 1)).labels(words(word, 6)).done(true).variant(variant).into_element()));
    }
    for variant in [KeyboardToolbarVariant::Default, KeyboardToolbarVariant::Floating] {
        all.push(("keyboard_toolbar", keyboard_toolbar().label(must).fields(vec![must.into(), " ".into()]).placeholders(words(word, 2)).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [StickyHeaderVariant::Default, StickyHeaderVariant::Line] {
        all.push(("sticky_header", sticky_header().label(must).sections(vec![must.into(), " ".into()]).counts(vec![1, 1]).rows(vec![must.into(), " ".into()]).variant(variant).into_element()));
    }
    for variant in [OnboardingPagerVariant::Default, OnboardingPagerVariant::Inline] {
        all.push(("onboarding_pager", onboarding_pager().titles(words(must, 2)).bodies(words(word, 2)).labels(words(word, 6)).variant(variant).into_element()));
    }
    all
}

/// Which of [`all`] is shown; the engine renders on a thread of its own.
static AT: AtomicUsize = AtomicUsize::new(0);

/// The name of the one shown; none past the last.
static NAME: Mutex<Option<&str>> = Mutex::new(None);

/// The one of [`all`] at [`AT`].
fn shown(word: &'static str, must: &'static str) -> View {
    let (name, element) = all(word, must).into_iter().nth(AT.load(Ordering::SeqCst)).unzip();
    *NAME.lock().unwrap() = name;
    view().w(PHONE).children(element.into_iter().collect::<Vec<_>>())
}

#[component]
fn Blank() -> impl IntoElement {
    shown(" ", "word")
}

#[component]
fn Long() -> impl IntoElement {
    shown(LONG_LABEL, LONG_LABEL)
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

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start::<Long>();
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// One after the other, as both use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, long) = (wrongs(silent), wrongs(squeezed));
    assert!(blank.is_empty() && long.is_empty(), "BLANK\n{}\nLONG\n{}", blank.join("\n"), long.join("\n"));
}
