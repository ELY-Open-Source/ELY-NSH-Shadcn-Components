//! 0090 Icon: a Lucide glyph, stroked in the text color around it.

use nsh_core::{
    SvgPaint,
    canvas::{LineCap, LineJoin},
    prelude::*,
};

use crate::{
    Size,
    styled::icon_paths::outline,
    tokens::{color, icon, size},
};

/// A glyph of an [`Icon`]; `plus` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconGlyph {
    /// Add.
    #[default]
    Plus,
    /// Go on.
    ArrowRight,
    /// Leaves the app (a link).
    ArrowUpRight,
    /// Opens below.
    ChevronDown,
    /// Closes above.
    ChevronUp,
    /// Done.
    Check,
    /// Close or dismiss.
    Close,
    /// Copy to the clipboard.
    Copy,
    /// Power.
    Power,
    /// Play.
    Play,
    /// Stop.
    Stop,
    /// Record.
    Record,
    /// Shift.
    Shift,
    /// Command.
    Command,
    /// Option.
    Option,
    /// Enter.
    Enter,
    /// A list.
    Menu,
    /// Search.
    Search,
    /// Shows hidden text (a password).
    Eye,
    /// Hides text again.
    EyeOff,
    /// A fault.
    Alert,
    /// Edit.
    Edit,
    /// Pause.
    Pause,
    /// The track before.
    Previous,
    /// The track after.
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
    /// Settings: two sliders.
    Settings,
    /// A file.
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
    /// Back one step.
    ChevronLeft,
    /// On one step; a submenu.
    ChevronRight,
    /// Opens a list of choices.
    ChevronsUpDown,
    /// Go back.
    ArrowLeft,
    /// Take care.
    Warning,
    /// Good to know.
    Info,
    /// It worked.
    Success,
    /// Busy.
    Loader,
    /// A date.
    Calendar,
    /// A time.
    Clock,
    /// A person.
    User,
    /// People.
    Users,
    /// Notifications.
    Bell,
    /// The start.
    Home,
    /// Adjust.
    Sliders,
    /// The web; a region.
    Globe,
    /// A branch.
    Branch,
    /// A command line.
    Terminal,
    /// Traffic.
    Activity,
    /// The sidebar.
    PanelLeft,
    /// Light appearance.
    Sun,
    /// Dark appearance.
    Moon,
    /// Sign out.
    LogOut,
    /// Billing.
    CreditCard,
    /// Locked.
    Lock,
    /// A favorite.
    Star,
    /// A like.
    Heart,
    /// Saved.
    Bookmark,
    /// A label.
    Tag,
    /// A picture.
    Image,
    /// Source code.
    Code,
}

/// The color of an [`Icon`]; `current` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum IconVariant {
    /// The text color of the views around it: a button's, in each of its states.
    #[default]
    Current,
    /// Secondary text.
    Muted,
    /// The primary color.
    Primary,
    /// The error color.
    Destructive,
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

/// A glyph of round-capped strokes on Lucide's 24 grid, scaled to 16, 20 or 24 pt.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let side = move || side(props.size.get());
    let drawing = canvas(move || {
        let scale = side().0 / icon::PATH_GRID;
        let (path, filled) = outline(props.glyph.get());
        let p = Painter::new().scale(scale, scale).line_width(icon::STROKE).line_cap(LineCap::Round).line_join(LineJoin::Round);
        let fixed = match props.variant.get() {
            IconVariant::Current => None,
            IconVariant::Muted => Some(color::muted_foreground()),
            IconVariant::Primary => Some(color::primary()),
            IconVariant::Destructive => Some(color::destructive()),
        };
        let p = match fixed {
            Some(c) => p.stroke_color(nsh_core::prelude::color(c)).fill_color(nsh_core::prelude::color(c)),
            None => p.stroke_style_from_view(SvgPaint::CurrentColor).fill_style_from_view(SvgPaint::CurrentColor),
        };
        if filled { p.fill_svg(path).stroke_svg(path) } else { p.stroke_svg(path) }
    })
    .size(side)
    .flex_shrink_0();
    let label = props.label;
    drawing
        .accessible(move || label.with(Option::is_some))
        .role(move || if label.with(Option::is_some) { AccessibilityRole::Image } else { AccessibilityRole::None })
        .label(move || label.get().unwrap_or_default())
}
