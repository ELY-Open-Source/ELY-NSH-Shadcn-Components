//! 0158 Comparison: cells line up under products, the recommended one is tagged, a press or the arrow keys choose, marks are heard as their words.

use ely_nsh_shadcn::{ComparisonVariant, comparison};
use nsh_core::{Checked, platform::Os, prelude::*};
use nsh_testing::Headless;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            comparison()
                .label("plans")
                .products(vec!["solo".into(), "rack".into()])
                .features(vec!["inputs".into()])
                .values(vec![vec!["2".into(), "16".into()]])
                .recommended("best")
                .pick(1)
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

/// Whether the product `label` is chosen.
fn chosen(app: &Headless, label: &str) -> bool {
    app.screen().accessibility_state(&format!("label:{label}")).unwrap().checked == Some(Checked::True)
}

#[test]
fn a_product_press_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("16") && app.shows("best"), "{:?}", app.screen().texts());
    app.press("label:rack best").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    assert!(chosen(&app, "rack best") && !chosen(&app, "solo"));
}

#[test]
fn the_arrow_keys_choose() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for key in ["tab", "right"] {
        app.press_key(key).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    app.press_key("left").unwrap();
    assert!(app.settle());
    assert!(app.shows("picked:Some(0)") && chosen(&app, "solo"), "{:?}", app.screen().texts());
}

#[component]
fn Marked() -> impl IntoElement {
    let plans = |variant| {
        comparison()
            .label("plans")
            .products(vec!["solo".into(), "rack".into(), "hall".into()])
            .features(vec!["sync".into(), "racks".into()])
            .values(vec![vec!["no".into(), "yes".into()], vec!["1".into(), "4".into(), "9".into()]])
            .marks(vec!["yes".into(), "no".into()])
            .pick(9)
            .variant(variant)
    };
    view().child(plans(ComparisonVariant::Table)).child(plans(ComparisonVariant::Columns))
}

#[test]
fn marks_are_drawn_and_heard_and_a_missing_cell_is_left_out() {
    let (app, _) = start::<Marked>();
    assert!(!app.shows("yes") && !app.shows("no"), "{:?}", app.screen().texts());
    assert_eq!((app.screen().count("label:yes").unwrap(), app.screen().count("label:no").unwrap()), (2, 2));
    assert!(app.shows("9") && app.shows("hall"), "{:?}", app.screen().texts());
    // A card is one radio button, which hides what it holds from screen readers.
    let heard = |name: &str| app.screen().accessibility_description(&format!("label:{name} >> nth=1")).unwrap().unwrap_or_default();
    assert_eq!((heard("rack"), heard("hall")), ("sync yes, racks 4".to_string(), "sync, racks 9".to_string()));
}

#[component]
fn Snug() -> impl IntoElement {
    let cards = comparison().label("plans").products(vec!["Pro".into()]).recommended("Recommended").pick(0_u32).variant(ComparisonVariant::Columns);
    view().w(px(200.0)).child(cards)
}

#[test]
fn a_recommendation_that_fits_beside_its_name_is_whole() {
    let (app, _) = start::<Snug>();
    assert!(app.shows("Recommended"), "{:?}", app.screen().texts());
}

fn table(products: &[&'static str], recommended: &'static str, pick: u32) -> View {
    view().child(comparison().label("plans").products(products.iter().map(|p| SharedString::from(*p)).collect::<Vec<_>>()).features(vec!["f".into()]).values(vec![vec!["1".into(); products.len()]]).recommended(recommended).pick(pick))
}

macro_rules! tables {
    ($($name:ident: $products:expr, $recommended:expr, $pick:expr;)*) => {
        $(#[component]
        fn $name() -> impl IntoElement {
            table(&$products, $recommended, $pick)
        })*
    };
}

tables! {
    Plain: ["solo", "rack", " "], " ", 0;
    Nameless: ["solo", "rack", " "], crate::LONG_LABEL, 2;
    Outside: ["solo", "rack", " "], crate::LONG_LABEL, 7;
    Tagged: ["solo", "rack", " "], crate::LONG_LABEL, 1;
}

#[test]
fn a_recommendation_no_product_shows_takes_no_width() {
    let wide = |app: Headless| app.screen().layout("label:solo").unwrap().unwrap().bounds.size.width;
    let plain = wide(start::<Plain>().0);
    assert_eq!([wide(start::<Nameless>().0), wide(start::<Outside>().0)], [plain; 2]);
    assert!(wide(start::<Tagged>().0) > plain, "the shown badge has no room");
}
