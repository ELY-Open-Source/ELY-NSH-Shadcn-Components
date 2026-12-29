//! 0298 KeyboardToolbar: fields with a bar over the keyboard that steps between them and closes it.

use std::sync::atomic::{AtomicU32, Ordering};

use nsh_core::{platform::Os, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    styled::{
        icon::IconGlyph,
        look::says,
        text::typeset,
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of a [`KeyboardToolbar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardToolbarVariant {
    /// A bar from edge to edge under a rule.
    #[default]
    Default,
    /// A raised bar clear of the edges.
    Floating,
}

/// The props of [`KeyboardToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardToolbarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The fields' labels, in order; a field without one is left out.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// What each field shows while it is empty.
    #[prop(default)]
    pub placeholders: Prop<Vec<SharedString>>,
    /// The fields' texts; they keep what is typed until the app sets others.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// What screen readers say for the buttons to the field before and after, and the label of the one that closes the keyboard; a button without one is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardToolbarVariant>,
}

/// What a [`KeyboardToolbar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardToolbarEvent {
    /// A field's text changed: the field's index and its text.
    #[args(field, text)]
    Change(u32, SharedString),
    /// The button that closes the keyboard was pressed.
    Done,
}

const BEFORE: usize = 0;
const AFTER: usize = 1;
const DONE: usize = 2;

/// Each instance's input accessory id.
static NEXT: AtomicU32 = AtomicU32::new(0);

/// On iOS the bar rides the keyboard; elsewhere it stands at the foot of the frame the component fills. Return goes to the next field; the buttons wait while no field has the focus.
#[component]
pub fn KeyboardToolbar(props: KeyboardToolbarProps, cx: Scope<KeyboardToolbarEvent>) -> impl IntoElement {
    let id = SharedString::from(format!("ely-keyboard-toolbar-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let word = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned()).unwrap_or_default());
    let named = move |i: usize| props.labels.with(|l| l.get(i).is_some_and(|l| says(l)));
    let shown = move || props.fields.with(|f| (0..f.len()).filter(|i| says(&f[*i])).collect::<Vec<_>>());
    let typed = signal(props.values.get_untracked());
    effect(move || typed.set(props.values.get()));
    let focused = signal(None::<usize>);
    // The place of the field with the focus among those shown.
    let place = move || focused.get().and_then(|f| shown().iter().position(|i| *i == f));
    let whole = element_ref();
    whole.on_focus_out(move || focused.set(None));
    // The field asked for, numbered so that asking for the same one again is heard.
    let asked = signal((0_usize, 0_u32));
    let step = move |by: isize| {
        let (fields, at) = untracked(|| (shown(), place().unwrap_or_default()));
        if let Some(to) = fields.get(at.saturating_add_signed(by).min(fields.len().saturating_sub(1))) {
            asked.update(|a| *a = (*to, a.1 + 1));
        }
    };
    let accessory = id.clone();
    let field = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let (i, input) = (at.get_untracked(), element_ref());
        effect(move || {
            let (to, times) = asked.get();
            if to == i && times > 0 {
                input.focus();
            }
        });
        let of = move |list: Prop<Vec<SharedString>>| move || list.with(|l| l.get(i).map(ToString::to_string)).unwrap_or_default();
        let medium = Prop::from(Size::Default);
        let text_input = entry(nsh_base::input(), medium, Prop::from(false), Prop::from(false))
            .element_ref(&input)
            .input_accessory(accessory.to_string())
            .label(of(props.fields))
            .placeholder(of(props.placeholders))
            .value(move || typed.with(|t| t.get(i).map(ToString::to_string)).unwrap_or_default())
            .on_change(move |t: &str| {
                let text = SharedString::from(t.to_string());
                typed.update(|all| {
                    all.resize(all.len().max(i + 1), SharedString::default());
                    all[i] = text.clone();
                });
                cx.emit(KeyboardToolbarEvent::Change(i as u32, text));
            })
            .on_focus(move || focused.set(Some(i)))
            .on_submit(move |_: &str| step(1));
        view()
            .gap(space::S2)
            .child(caption(text(of(props.fields)).number_of_lines(1)))
            .child(field_box(view(), medium, Prop::from(false), Prop::from(false)).h(touch_height(field_height(Size::Default))).child(text_input))
    };
    let floating = move || props.variant.get() == KeyboardToolbarVariant::Floating;
    let bar = move || {
        let arrow = move |which: usize, glyph: IconGlyph, by: isize| {
            let end = move || place().is_none_or(|at| if by < 0 { at == 0 } else { at + 1 >= shown().len() });
            when(move || named(which), move || {
                icon_button().glyph(glyph).label(word(which)).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(Prop::bind(end)).on_press(move || step(by))
            })
        };
        let place = view().flex_1().min_w(space::S10).child(dynamic(move || place().map(|at| typeset(text(move || format!("{}/{}", at + 1, shown().len())), text::BODY).tabular_nums().text_color(color::muted_foreground))));
        let done = when(move || named(DONE), move || {
            button().label(word(DONE)).flex_shrink(1.0).variant(ButtonVariant::Ghost).size(Size::Small).disabled(Prop::bind(move || focused.get().is_none())).on_press(move || {
                dismiss_keyboard();
                focused.set(None);
                cx.emit(KeyboardToolbarEvent::Done);
            })
        });
        view()
            .role(AccessibilityRole::Toolbar)
            .label(props.label)
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(size::HEADER)
            .px(space::S2)
            .border_t(stroke::BORDER)
            .border_color(color::border)
            .bg(color::card)
            .style_when(floating, |s| s.m(space::S3).rounded(radius::XL).border(stroke::BORDER).shadow(shadow::MD))
            .child(arrow(BEFORE, IconGlyph::ChevronUp, -1))
            .child(arrow(AFTER, IconGlyph::ChevronDown, 1))
            .child(place)
            .child(done)
    };
    view()
        .element_ref(&whole)
        .size_full()
        .justify_between()
        .child(view().gap(space::S6).p(space::S4).child(each(shown, |i: &usize| *i, field)))
        .child(when(|| os() != Os::Ios, bar))
        .child(input_accessory_view(&id).child(bar()))
}
