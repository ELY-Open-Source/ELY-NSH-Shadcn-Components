//! 0312 PushEncoder: a dial that scrolls a list in the window beside it and loads the item it is pushed on.

use nsh_core::{TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        knob::{cap, face, paint, spot},
        look::{card, nearest, says, told},
        text::typeset,
    },
    tokens::{color, dial, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`PushEncoder`]; `window` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PushEncoderVariant {
    /// The list in a bordered window.
    #[default]
    Window,
    /// The list straight on the page.
    Plain,
}

/// The props of [`PushEncoder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PushEncoderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The items it scrolls through, in order.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The line under the window before anything is loaded, then the one after: `{value}` is the loaded item.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The index of the item in the window; the dial keeps what was turned to until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PushEncoderVariant>,
    /// The cap: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PushEncoder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PushEncoderEvent {
    /// A drag ended or a key stepped on an item: its index.
    #[args(index)]
    Change(u32),
    /// The dial was pushed on an item: its index.
    #[args(index)]
    Push(u32),
}

/// The height of a row of the window, which shows three.
const ROW: f32 = space::S8.0;

/// The width of the window where there is room.
const WINDOW: f32 = space::S16.0 * 3.0;

/// The least drag from one item to the next; a short list takes the travel of a knob.
const DETENT: f32 = space::S2.0;

/// The marks around the cap; the cap turns by one an item.
const MARKS: usize = 16;

/// The rows kept above and below the ones that show.
const SPARE: usize = 6;

/// The side of the button in the cap, as a share of the cap.
const BUTTON: f32 = 0.56;

/// How far the button in the cap sinks as it is pushed.
const PUSHED: f32 = 0.92;

/// A drag or the arrow keys scroll the list, the item under the band being the one it points at; a press or Return loads it.
#[component]
pub fn PushEncoder(props: PushEncoderProps, cx: Scope<PushEncoderEvent>) -> impl IntoElement {
    let at = linked_signal(move || props.value.get());
    let loaded = signal(None::<usize>);
    let offered = told(props.options);
    let count = move || offered.with(Vec::len);
    let called = move |i: usize| props.options.with(|o| o.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    // The list scrolls over the items with a name; the app hears their places among all.
    let item = move |k: usize| offered.with(|o| o.get(k).copied().unwrap_or_default());
    let option = move |k: usize| called(item(k));
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let last = move || count().saturating_sub(1) as f32;
    let span = move || dial::TRAVEL.0.max(last() * DETENT);
    let dial = Dial::new(Prop::bind(move || offered.with(|o| nearest(o, at.get() as usize)) as f32), Prop::from(0.0), Prop::bind(last), Prop::from(1.0), Prop::bind(span), true);
    let shown = computed(move || dial.shown() as usize);
    let push = move || {
        if count() > 0 {
            loaded.set(Some(item(shown.get())));
            cx.emit(PushEncoderEvent::Push(item(shown.get()) as u32));
        }
    };
    let focused = signal(false);
    effect(move || {
        if focused.get() {
            on_key_with("enter", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| push());
        }
    });
    let side = move || face(props.size.get());
    let grip = dynamic(move || {
        let turn = dial.travel.interpolate(&[0.0, span()], &[last() * 360.0 / MARKS as f32, 0.0]);
        let marks = canvas(move || {
            let (mid, rim) = (side().0 / 2.0 - stroke::BORDER.0, side().0 / 2.0 - space::S1.0);
            (0..MARKS).fold(Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::input())), |p, i| {
                let at = i as f32 * 360.0 / MARKS as f32;
                let ((x, y), (to_x, to_y)) = (spot(mid, rim, at), spot(mid, rim - space::S1.0, at));
                p.begin_path().move_to(x, y).line_to(to_x, to_y).stroke()
            })
        });
        let mark = view().w(stroke::RING).h(space::S1_5).rounded(radius::FULL).bg(color::primary);
        view().absolute().inset(space::S0).items_center().pt(stroke::RING).bind_transform(TransformKind::Rotate, &turn).child(marks.absolute().inset(space::S0)).child(mark)
    });
    let button = view()
        .size(relative(BUTTON))
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .shadow(shadow::SM)
        .group_active(|s| s.scale(PUSHED).shadow_none())
        .transition_transform()
        .ease_spring(motion::SNAP);
    let knob = view()
        .group()
        .min_w(touch_min())
        .flex_shrink_0()
        .rounded(radius::FULL)
        .cursor(Cursor::NsResize)
        .on_press(push)
        .on_pan_start(move |_: &PanEvent| dial.follow())
        .child(cap(side, || false).items_center().justify_center().child(grip).child(button));
    let spoken = move |v: f32| option(v as usize).to_string();
    let changed = move |v: f32| {
        if count() > 0 {
            let to = item(v as usize) as u32;
            at.set(to);
            cx.emit(PushEncoderEvent::Change(to));
        }
    };
    let knob = dial.control(knob, props.label, Prop::from(false), spoken, changed).on_focus(move || focused.set(true)).on_blur(move || focused.set(false));
    let row = move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
        let on = move || shown.get() == i.get();
        let name = state_transition(typeset(text(move || option(i.get())).number_of_lines(1), text::BODY))
            .flex_1()
            .style_when(on, |s| s.font_weight(FontWeight(text::LABEL.weight)))
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() });
        view()
            .absolute()
            .top(move || px(i.get() as f32 * ROW))
            .left(space::S0)
            .right(space::S0)
            .h(px(ROW))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .px(space::S3)
            .child(name)
            .child(dynamic(move || (loaded.get() == Some(item(i.get()))).then(|| view().text_color(color::foreground).child(icon().glyph(IconGlyph::Check).size(Size::Small)))))
    };
    let near = move || {
        let end = (shown.get() + SPARE + 1).min(count());
        (shown.get().saturating_sub(SPARE)..end).collect::<Vec<usize>>()
    };
    let soft = || {
        let stop = |alpha: f32, at: f32| ColorStop::from((paint(color::foreground().opacity(alpha)), percentage(at)));
        vec![stop(0.0, 0.0), stop(1.0, 0.25), stop(1.0, 0.75), stop(0.0, 1.0)]
    };
    let list = dynamic(move || {
        let scrolled = dial.travel.interpolate(&[0.0, span()], &[ROW * (1.0 - last()), ROW]);
        view().absolute().inset(space::S0).bind_translate_y(&scrolled).child(each(near, |i: &usize| *i, row))
    });
    let band = view().absolute().top(px(ROW)).left(space::S1).right(space::S1).h(px(ROW)).rounded(radius::MD).bg(color::accent);
    let screen = view().h(px(ROW * 3.0)).overflow_hidden().child(band).child(view().absolute().inset(space::S0).mask_linear(deg(180.0), soft).child(list));
    let window = dynamic(move || (props.variant.get() == PushEncoderVariant::Window).then(|| card(view()).absolute().inset(space::S0).rounded(radius::LG)));
    let line = move || match loaded.get().map(called).filter(|name| says(name)) {
        Some(name) => SharedString::from(word(1).replace("{value}", &name)),
        None => word(0),
    };
    let readout = view()
        .px(space::S3)
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .style_when(move || line().is_empty(), |s| s.hidden())
        .child(typeset(text(line).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground));
    let beside = view()
        .w(px(WINDOW))
        .flex_shrink(1.0)
        .min_w(space::S16)
        .style_when(move || count() == 0, |s| s.hidden())
        .gap(space::S2)
        .child(view().py(space::S1).accessibility_elements_hidden(true).child(window).child(screen))
        .child(readout);
    view().flex_row().items_center().gap(space::S4).flex_shrink(1.0).min_h(auto()).child(knob).child(beside)
}
