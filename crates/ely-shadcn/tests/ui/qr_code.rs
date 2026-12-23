//! 0094 QrCode: screen readers hear the label, else the value; the caption shows; the tile is white in dark mode too; nothing to encode shows a warning mark.

use std::time::SystemTime;

use ely_nsh_shadcn::{QrCodeVariant, Size, qr_code};
use nsh_core::{ViewKind, platform::ColorScheme, prelude::*, time::Clock};

use crate::{start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(qr_code().value("https://example.com/ely").label("pairing code").caption("scan to pair"))
        .child(qr_code().value("plain text").variant(QrCodeVariant::Round))
}

#[test]
fn reads_the_label() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("role:image[pairing code]").unwrap());
    assert!(app.screen().matches("role:image[plain text]").unwrap());
    assert!(app.shows("scan to pair"), "{:?}", app.screen().texts());
}

#[test]
fn stays_on_white_in_dark_mode() {
    let (mut app, _) = start::<Probe>();
    let ground = |app: &nsh_testing::Headless| app.screen().view_style("label:pairing code").unwrap().unwrap().background_color;
    assert_eq!(ground(&app), Some(0xffff_ffff));
    app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark).unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(ground(&app), Some(0xffff_ffff));
}

#[component]
fn Nothing() -> impl IntoElement {
    view().child(qr_code().value("").label("empty")).child(qr_code().value("x".repeat(3000)).label("too long"))
}

#[test]
fn what_cannot_be_encoded_shows_a_mark() {
    let (app, _) = start::<Nothing>();
    let canvases = app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count();
    assert_eq!(canvases, 4, "each tile has its canvas and the warning mark");
}

#[component]
fn Dense() -> impl IntoElement {
    view().child(qr_code().value("abcdefghij".repeat(200)).size(Size::Small))
}

#[test]
fn modules_smaller_than_a_pixel_show_a_mark() {
    let (mut app, _) = start::<Dense>();
    for (ratio, canvases) in [(1.0, 2), (3.0, 1)] {
        app.set_environment("another screen", |e| e.pixel_ratio = ratio).unwrap();
        assert!(app.settle(), "the app never settled");
        assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Canvas).count(), canvases, "at {ratio}x");
    }
}