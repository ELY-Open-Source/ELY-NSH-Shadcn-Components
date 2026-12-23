//! 0090 Icon: a glyph on the 24 pt grid of reference image 1, stroked in the text color around it.

use nsh_core::{
    SvgPaint,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    Size,
    tokens::{color, icon, size, stroke},
};

/// A glyph of an [`Icon`]; `plus` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconGlyph {
    /// Add (image 2 + CREATE NEW).
    #[default]
    Plus,
    /// Go on (image 2 CONFIRM ACTION →).
    ArrowRight,
    /// Leaves the app (a link).
    ArrowUpRight,
    /// Opens below (image 2 EXPORT ▾).
    ChevronDown,
    /// Closes above (image 2 ACTIONS ▴).
    ChevronUp,
    /// Done (image 2 SAVE TO DRIVE ✓).
    Check,
    /// Close or dismiss.
    Close,
    /// Copy to the clipboard.
    Copy,
    /// Power (image 2 0048 POWERTOGGLE).
    Power,
    /// Play (image 2 PLAY ▶).
    Play,
    /// Stop (image 2 HOLD TO ERASE ■).
    Stop,
    /// Record, always in the accent (image 2 REC ●).
    Record,
    /// Shift (image 2 SHIFT ⇧).
    Shift,
    /// Command (image 2 CMD ⌘).
    Command,
    /// Option (image 2 OPT ⌥).
    Option,
    /// Enter (image 2 ENTER ↵).
    Enter,
    /// A list (image 2 LIST ☰).
    Menu,
    /// Search (image 3 COMMANDPALETTE ⌕).
    Search,
    /// Shows hidden text (a password).
    Eye,
    /// Hides text again.
    EyeOff,
    /// A fault (image 3 PASSWORD [ERROR] ⓘ).
    Alert,
    /// Edit (image 3 Edit Selected Token ✎).
    Edit,
    /// Pause (image 4 transport keys).
    Pause,
    /// The track before (image 4 transport keys).
    Previous,
    /// The track after (image 4 transport keys).
    Next,
    /// Sound on.
    Volume,
    /// Sound off.
    VolumeOff,
    /// Fill the screen.
    Expand,
    /// Leave the full screen.
    Collapse,
    /// Captions.
    Captions,
    /// A camera.
    Camera,
    /// A quarter turn clockwise: rotate, skip ahead.
    Turn,
    /// A turn back: skip back.
    TurnBack,
    /// Play again from the start at the end.
    Loop,
    /// A flash.
    Flash,
    /// Settings: two faders.
    Settings,
    /// A file with a folded corner.
    File,
    /// A folder.
    Folder,
    /// Send up: upload.
    Upload,
    /// Bring down: download.
    Download,
    /// Remove for good.
    Trash,
    /// Less: zoom out.
    Minus,
    /// A grid of tiles.
    Grid,
    /// Attach: a clip.
    Attach,
    /// Take back the last change.
    Undo,
    /// Do again what was taken back.
    Redo,
    /// Select and move.
    Pointer,
    /// Draw freehand.
    Pen,
    /// A straight line.
    Line,
    /// A rectangle.
    Rect,
    /// An ellipse.
    Ellipse,
    /// Set text.
    Type,
    /// Rub out.
    Eraser,
    /// Match letter case.
    Case,
    /// Match whole words.
    Word,
    /// A pattern.
    Regex,
    /// Pick a color off the screen.
    Eyedropper,
    /// A microphone.
    Mic,
    /// A silenced microphone.
    MicOff,
    /// A camera turned off.
    CameraOff,
    /// A screen to share.
    Screen,
    /// End a call.
    Hangup,
    /// Send.
    Send,
    /// An emoji.
    Smile,
    /// Pin in place.
    Pin,
    /// A letter.
    Mail,
    /// A message.
    Chat,
    /// A link.
    Link,
    /// Print.
    Print,
    /// Reply.
    Reply,
    /// More options.
    More,
    /// Maximize a window.
    Maximize,
    /// Restore a maximized window.
    Restore,
    /// Keyboard.
    Keyboard,
}

/// The color of an [`Icon`]; `current` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconVariant {
    /// The text color of the views around it: a button's, in each of its states.
    #[default]
    Current,
    /// Secondary text.
    Muted,
    /// The accent.
    Accent,
}

/// The props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// The glyph.
    #[prop(default)]
    pub glyph: Prop<IconGlyph>,
    /// What screen readers say; none hides it from them (an icon beside its words).
    pub label: Prop<Option<SharedString>>,
    /// The color.
    #[prop(default)]
    pub variant: Prop<IconVariant>,
    /// 16, 20 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side of the icon at `size`.
pub(crate) fn side(size: Size) -> Points {
    match size {
        Size::Small => size::ICON_SMALL,
        Size::Default => icon::DEFAULT,
        Size::Large => size::ICON,
    }
}

/// The glyph's strokes and fills, as SVG path data on the 24 pt grid.
fn shape(glyph: IconGlyph) -> (&'static str, &'static str) {
    match glyph {
        IconGlyph::Plus => ("M12 5V19M5 12H19", ""),
        IconGlyph::ArrowRight => ("M5 12H19M13 6L19 12L13 18", ""),
        IconGlyph::ArrowUpRight => ("M7 17L17 7M9 7H17V15", ""),
        IconGlyph::ChevronDown => ("", "M6 9H18L12 16Z"),
        IconGlyph::ChevronUp => ("", "M6 15H18L12 8Z"),
        IconGlyph::Check => ("M5 12L10 17L19 7", ""),
        IconGlyph::Close => ("M6 6L18 18M18 6L6 18", ""),
        IconGlyph::Copy => ("M9 9H19V19H9ZM5 15V5H15", ""),
        IconGlyph::Power => ("M12 4V12M7.5 7A7 7 0 1 0 16.5 7", ""),
        IconGlyph::Play => ("", "M8 5L19 12L8 19Z"),
        IconGlyph::Stop => ("", "M6 6H18V18H6Z"),
        IconGlyph::Record => ("", "M12 7A5 5 0 1 1 11.99 7Z"),
        IconGlyph::Shift => ("M12 4L20 12H16V19H8V12H4Z", ""),
        IconGlyph::Command => (
            "M9 9H15V15H9ZM9 9V6.5A2.5 2.5 0 1 0 6.5 9H17.5A2.5 2.5 0 1 0 15 6.5V17.5A2.5 2.5 0 1 0 17.5 15H6.5A2.5 2.5 0 1 0 9 17.5Z",
            "",
        ),
        IconGlyph::Option => ("M4 7H9L15 17H20M14 7H20", ""),
        IconGlyph::Enter => ("M19 5V13H6M10 9L6 13L10 17", ""),
        IconGlyph::Menu => ("M5 7H19M5 12H19M5 17H19", ""),
        IconGlyph::Search => ("M4.5 10.5A6 6 0 1 0 16.5 10.5A6 6 0 1 0 4.5 10.5ZM15 15L20 20", ""),
        IconGlyph::Eye => ("M3 12C5.5 7.5 8.5 6 12 6C15.5 6 18.5 7.5 21 12C18.5 16.5 15.5 18 12 18C8.5 18 5.5 16.5 3 12ZM9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z", ""),
        IconGlyph::EyeOff => ("M3 12C5.5 7.5 8.5 6 12 6C15.5 6 18.5 7.5 21 12C18.5 16.5 15.5 18 12 18C8.5 18 5.5 16.5 3 12ZM5 5L19 19", ""),
        IconGlyph::Alert => ("M4 12A8 8 0 1 0 20 12A8 8 0 1 0 4 12ZM12 7.5V12.5M12 16.2V16.3", ""),
        IconGlyph::Edit => ("M5 19L6 15L15.5 5.5L18.5 8.5L9 18ZM13.5 7.5L16.5 10.5", ""),
        IconGlyph::Pause => ("", "M7 5H10V19H7ZM14 5H17V19H14Z"),
        IconGlyph::Previous => ("", "M6 5H8V19H6ZM19 5L9 12L19 19Z"),
        IconGlyph::Next => ("", "M16 5H18V19H16ZM5 5L15 12L5 19Z"),
        IconGlyph::Volume => ("M16 9A4 4 0 0 1 16 15M18.5 6.5A7.5 7.5 0 0 1 18.5 17.5", "M3 9H7L12 5V19L7 15H3Z"),
        IconGlyph::VolumeOff => ("M16 9.5L21 14.5M21 9.5L16 14.5", "M3 9H7L12 5V19L7 15H3Z"),
        IconGlyph::Expand => ("M4 9V4H9M15 4H20V9M20 15V20H15M9 20H4V15", ""),
        IconGlyph::Collapse => ("M9 4V9H4M15 4V9H20M20 15H15V20M9 20V15H4", ""),
        IconGlyph::Captions => ("M3 6H21V18H3ZM7 11H11M13 11H17M7 14H15", ""),
        IconGlyph::Camera => ("M3 8H7L9 5H15L17 8H21V19H3ZM8.5 13A3.5 3.5 0 1 0 15.5 13A3.5 3.5 0 1 0 8.5 13Z", ""),
        IconGlyph::Turn => ("M20 12A8 8 0 1 1 17.66 6.34M20 4V8H16", ""),
        IconGlyph::TurnBack => ("M4 12A8 8 0 1 0 6.34 6.34M4 4V8H8", ""),
        IconGlyph::Loop => ("M4 11V9A3 3 0 0 1 7 6H18M15 3L18 6L15 9M20 13V15A3 3 0 0 1 17 18H6M9 15L6 18L9 21", ""),
        IconGlyph::Flash => ("", "M13 3L5 14H11L10 21L19 10H13Z"),
        IconGlyph::Settings => ("M4 7H20M4 17H20M9 4V10M15 14V20", ""),
        IconGlyph::File => ("M6 3H14L19 8V21H6ZM14 3V8H19", ""),
        IconGlyph::Folder => ("M3 6H10L12 8H21V19H3Z", ""),
        IconGlyph::Upload => ("M12 16V4M7 9L12 4L17 9M4 15V20H20V15", ""),
        IconGlyph::Download => ("M12 4V16M7 11L12 16L17 11M4 15V20H20V15", ""),
        IconGlyph::Trash => ("M4 7H20M9 7V4H15V7M6 7L7 20H17L18 7M10 11V16M14 11V16", ""),
        IconGlyph::Minus => ("M5 12H19", ""),
        IconGlyph::Grid => ("M4 4H10V10H4ZM14 4H20V10H14ZM4 14H10V20H4ZM14 14H20V20H14Z", ""),
        IconGlyph::Attach => ("M16 7V16A4 4 0 0 1 8 16V6A2.5 2.5 0 0 1 13 6V15A1 1 0 0 1 11 15V8", ""),
        IconGlyph::Undo => ("M9 14L4 9L9 4M4 9H15A5 5 0 0 1 15 19H11", ""),
        IconGlyph::Redo => ("M15 14L20 9L15 4M20 9H9A5 5 0 0 0 9 19H13", ""),
        IconGlyph::Pointer => ("M5 3L19 12L12 13.5L9 20Z", ""),
        IconGlyph::Pen => ("M4 20L5 15L16 4L20 8L9 19ZM14 6L18 10", ""),
        IconGlyph::Line => ("M5 19L19 5", ""),
        IconGlyph::Rect => ("M4 6H20V18H4Z", ""),
        IconGlyph::Ellipse => ("M3 12A9 6 0 1 0 21 12A9 6 0 1 0 3 12Z", ""),
        IconGlyph::Type => ("M5 6V4H19V6M12 4V20M9 20H15", ""),
        IconGlyph::Eraser => ("M8 20H20M3 15L13 5L20 12L12 20H8ZM8 10L15 17", ""),
        IconGlyph::Case => ("M2 19L7 5L12 19M4 14H10M14 12H20V19H14Z", ""),
        IconGlyph::Word => ("M3 6V18M21 6V18M7 15H17", ""),
        IconGlyph::Regex => ("M17 3V11M13.5 5L20.5 9M13.5 9L20.5 5M4 17H8V21H4Z", ""),
        IconGlyph::Eyedropper => ("M14 4L20 10M17 7L6 18L4 20M6 18H9L18 9M15 6L6 15V18", ""),
        IconGlyph::Mic => ("M9 4H15V13H9ZM5 11A7 7 0 0 0 19 11M12 18V21M8 21H16", ""),
        IconGlyph::MicOff => ("M9 4H15V13H9ZM5 11A7 7 0 0 0 19 11M12 18V21M8 21H16M4 4L20 20", ""),
        IconGlyph::CameraOff => ("M3 8H7L9 5H15L17 8H21V19H3ZM8.5 13A3.5 3.5 0 1 0 15.5 13A3.5 3.5 0 1 0 8.5 13ZM4 4L20 20", ""),
        IconGlyph::Screen => ("M3 4H21V16H3ZM8 20H16M12 16V20M9 10L12 7L15 10M12 7V13", ""),
        IconGlyph::Hangup => ("M3 14L6 10H18L21 14L18 16L16 13H8L6 16Z", ""),
        IconGlyph::Send => ("M4 12L20 4L14 20L11 13ZM11 13L20 4", ""),
        IconGlyph::Smile => ("M4 12A8 8 0 1 0 20 12A8 8 0 1 0 4 12ZM8.5 14A4 4 0 0 0 15.5 14M9 9.5V10M15 9.5V10", ""),
        IconGlyph::Pin => ("M9 3H15M10 3V9L6 13H18L14 9V3M12 13V21", ""),
        IconGlyph::Mail => ("M3 6H21V18H3ZM3 6L12 13L21 6", ""),
        IconGlyph::Chat => ("M4 5H20V16H10L5 20V16H4Z", ""),
        IconGlyph::Link => ("M10 14L14 10M9 7L11 5A4 4 0 0 1 17 11L15 13M15 17L13 19A4 4 0 0 1 7 13L9 11", ""),
        IconGlyph::Print => ("M7 9V3H17V9M5 9H19V17H5ZM7 14H17V21H7Z", ""),
        IconGlyph::Reply => ("M10 6L4 12L10 18M4 12H14A6 6 0 0 1 20 18", ""),
        IconGlyph::More => ("M5 12V12.1M12 12V12.1M19 12V12.1", ""),
        IconGlyph::Maximize => ("M6 6H18V18H6Z", ""),
        IconGlyph::Restore => ("M6 9H15V18H6ZM9 9V6H18V15H15", ""),
        IconGlyph::Keyboard => ("M3 7H21V17H3ZM7 11V11.1M11 11V11.1M15 11V11.1M8 14H16", ""),
    }
}

/// A glyph of round-capped 1.5 pt strokes on the 24 pt grid, scaled to 16, 20 or 24 pt.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let side = move || side(props.size.get());
    let drawing = canvas(move || {
        let scale = side().0 / icon::PATH_GRID;
        let (strokes, fills) = shape(props.glyph.get());
        let mut p = Painter::new()
            .scale(scale, scale)
            .line_width(stroke::LINE.0 / scale)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round);
        let fixed = match (props.glyph.get(), props.variant.get()) {
            (IconGlyph::Record, _) | (_, IconVariant::Accent) => Some(color::primary()),
            (_, IconVariant::Muted) => Some(color::muted_foreground()),
            (_, IconVariant::Current) => None,
        };
        p = match fixed {
            Some(c) => p.stroke_color(nsh_core::prelude::color(c)).fill_color(nsh_core::prelude::color(c)),
            None => p.stroke_style_from_view(SvgPaint::CurrentColor).fill_style_from_view(SvgPaint::CurrentColor),
        };
        if !strokes.is_empty() {
            p = p.stroke_svg(strokes);
        }
        if !fills.is_empty() {
            p = p.fill_svg(fills);
        }
        p
    })
    .size(side)
    .flex_shrink_0();
    let label = props.label;
    drawing
        .accessible(move || label.with(Option::is_some))
        .role(move || if label.with(Option::is_some) { AccessibilityRole::Image } else { AccessibilityRole::None })
        .label(move || label.get().unwrap_or_default())
}
