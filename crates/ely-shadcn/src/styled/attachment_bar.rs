//! 0254 AttachmentBar: the files attached to a message as chips beside a clip button; chips past the most fold into one that opens them.

use nsh_core::{FadingEdge, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        button::{ButtonVariant, button},
        file_list::{file_name, glyph, ringed_inside},
        file_upload::{bytes, word},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{appear, named, raised},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of an [`AttachmentBar`]; `chips` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AttachmentBarVariant {
    /// Chips that wrap onto more lines.
    #[default]
    Chips,
    /// Chips on one line that scrolls sideways.
    Rail,
}

/// The props of [`AttachmentBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The attached files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes, in the same order; a missing one shows none.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// The most chips before the rest fold into one; 0, or no text for the folded chip, shows all.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The texts, in order: attach, remove (`{name}`), the count (`{n}`), the folded chip (`{n}`), the size units split on `" | "`; a button without its text is not there.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AttachmentBarVariant>,
}

/// What an [`AttachmentBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentBarEvent {
    /// The clip button was pressed: the app opens the system's picker.
    Add,
    /// A chip was pressed: its index.
    #[args(index)]
    Open(u32),
    /// A chip's remove button was pressed: its index.
    #[args(index)]
    Remove(u32),
}

/// The widest a name gets in a chip.
const NAME: Points = px(space::S16.0 * 2.5);

/// The least room for chips beside the clip button; with less they go under it.
const BESIDE: Points = px(space::S16.0 * 4.0);

/// Chips a press, Return or Space opens, each with a button that removes it when that has a text; a chip that comes grows in.
#[component]
pub fn AttachmentBar(props: AttachmentBarProps, cx: Scope<AttachmentBarEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let counted = move |at: usize, n: usize| SharedString::from(word(at).replace("{n}", &n.to_string()));
    let rail = move || props.variant.get() == AttachmentBarVariant::Rail;
    let count = move || props.files.with(Vec::len);
    let opened = signal(false);
    let shown = move || {
        let most = props.max.get() as usize;
        if most == 0 || opened.get() || word(3).is_empty() { count() } else { most.min(count()) }
    };
    // A bar that was emptied folds again.
    effect(move || {
        if count() == 0 {
            opened.set(false);
        }
    });
    let folded = move || count() - shown();
    let size_of = move |i: usize| props.sizes.with(|s| s.get(i).copied()).map(|n| bytes(n, &word(4))).unwrap_or_default();
    // The border stands inside the height, so on touch screens a chip is taller by it.
    let height = if is_desktop() { size::CONTROL_SMALL } else { size::TOUCH_MIN + stroke::BORDER * 2.0 };
    let chip = move |file: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let open = nsh_base::button()
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", file.get(), size_of(index.get())).trim_end().to_string())))
            .on_press(move || cx.emit(AttachmentBarEvent::Open(index.get_untracked() as u32)))
            .flex_shrink(1.0)
            .h_full()
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .px(space::S2)
            .rounded_l(radius::MD)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed_inside)
            .child(icon().glyph(Prop::bind(move || file.with(|f| glyph(f)))).variant(IconVariant::Muted).size(Size::Small))
            .child(file_name(file, text::LABEL).max_w(NAME))
            .child(typeset(text(move || SharedString::from(size_of(index.get()))).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground));
        let remove = move || {
            let button = nsh_base::button()
                .accessibility_label(move || Some(SharedString::from(word(1).replace("{name}", &file.get()))))
                .on_press(move || cx.emit(AttachmentBarEvent::Remove(index.get_untracked() as u32)))
                .h_full()
                .w(touch_height(space::S6))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded_r(radius::MD)
                .text_color(color::muted_foreground)
                .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
                .focus_visible(ringed_inside)
                .child(icon().glyph(IconGlyph::Close).size(Size::Small));
            state_transition(button)
        };
        appear(view())
            .flex_row()
            .items_center()
            .h(height)
            .max_w(relative(1.0))
            .overflow_hidden()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(raised)
            .text_color(color::foreground)
            .child(state_transition(open))
            .child(named(move || word(1), remove))
    };
    let chips = move || {
        let files = move || props.files.with(|f| f[..shown()].to_vec());
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .style_when(move || !rail(), |s| s.flex_wrap())
            .child(each(files, SharedString::clone, chip))
            .child(when(move || folded() > 0, move || {
                button().label(Prop::bind(move || counted(3, folded()))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || opened.set(true))
            }))
    };
    let clip = move || {
        icon_button()
            .glyph(IconGlyph::Attach)
            .label(Prop::bind(move || word(0)))
            .variant(IconButtonVariant::Outline)
            .size(Size::Small)
            .on_press(move || cx.emit(AttachmentBarEvent::Add))
    };
    let tallied = move || count() > 0 && !word(2).is_empty();
    let tally = move || typeset(text(move || counted(2, count())).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground);
    let line = move || scroll().horizontal().scrollbar(false).fading_edge_length(|| FadingEdge::both(space::S6)).child(chips());
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .flex_row()
        .flex_wrap()
        .gap(space::S2)
        .child(when(move || !word(0).is_empty() || tallied(), move || {
            view().flex_row().items_center().gap(space::S2).h(height).child(named(move || word(0), clip)).child(when(tallied, tally))
        }))
        .child(when(move || count() > 0, move || {
            view()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .basis(BESIDE)
                .max_w(relative(1.0))
                .child(when(rail, line).otherwise(chips))
        }))
}
