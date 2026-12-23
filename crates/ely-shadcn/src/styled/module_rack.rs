//! 0354 ModuleRack: modules side by side on a track, each as wide as its HP; a dragged one lifts and the others make room.

use nsh_core::{PanActivation, PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, spring, state_transition},
    styled::{
        look::ringed,
        text::{fill, fill_or, measure, typeset},
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ModuleRack`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ModuleRackVariant {
    /// Modules with a border on a muted track.
    #[default]
    Outline,
    /// Modules with a quiet fill in a bordered track.
    Secondary,
}

/// The props of [`ModuleRack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModuleRackProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The module names, left to right.
    #[prop(default)]
    pub modules: Prop<Vec<SharedString>>,
    /// Each module's width in HP, in the same order.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The rack's width in HP.
    #[prop(default = 84)]
    pub total: Prop<u32>,
    /// The width readout with `{n}`, the free readout with `{n}`, and the module name with `{name}` and `{hp}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ModuleRackVariant>,
    /// The row height: 96, 128 or 160 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ModuleRack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModuleRackEvent {
    /// A module moved from one slot to another.
    #[args(from, to)]
    Move(u32, u32),
}

/// The room between modules and around them.
const GAP: Points = space::S1;

/// The type of a module's name.
const NAME: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// A quarter turn to the left: names read upwards where one of them has no room across.
const UPWARDS: Radians = Radians(-std::f32::consts::FRAC_PI_2);

/// Drag a module, or focus it and use the arrows to move it a slot; where fingers need more room than the rack has it scrolls, and a module is pulled up to drag it.
#[component]
pub fn ModuleRack(props: ModuleRackProps, cx: Scope<ModuleRackEvent>) -> impl IntoElement {
    let tall = move || {
        touch_height(match props.size.get() {
            Size::Small => space::S16 + space::S8,
            Size::Default => space::S16 * 2.0,
            Size::Large => space::S16 * 2.0 + space::S8,
        })
    };
    let quiet = move || props.variant.get() == ModuleRackVariant::Secondary;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.modules.with(Vec::len).min(props.values.with(Vec::len));
    let (order, seen) = (signal(Vec::<usize>::new()), signal(0.0f32));
    effect(move || order.set((0..count()).collect()));
    let total = move || props.total.get().max(1);
    let hp = move |m: usize| props.values.with(|v| v.get(m).copied().unwrap_or(1)).max(1);
    let name = move |m: usize| props.modules.with(|n| n.get(m).cloned().unwrap_or_default());
    let unit = move || (seen.get() - GAP.0).max(0.0) / total() as f32;
    // A module and the gap after it.
    let pitch = move |m: usize| (hp(m) as f32 * unit()).max(if is_desktop() { 0.0 } else { (size::TOUCH_MIN + GAP).0 });
    let filled = move || (0..count()).map(pitch).sum::<f32>() + GAP.0;
    let scrolls = computed(move || !is_desktop() && seen.get() > 0.0 && filled() > seen.get().ceil());
    let across = move |m: usize| (pitch(m) - GAP.0).max(0.0);
    let room = move |m: usize| across(m) - (space::S2.0 + stroke::BORDER.0) * 2.0;
    let turned = computed(move || (0..count()).any(|m| measure(&name(m), NAME) > room(m)));
    let width = move |m: usize| fill(&word(0), &[("n", &hp(m).to_string())]);
    let sized = computed(move || (0..count()).all(|m| measure(&width(m), text::CAPTION) <= room(m)));
    let used = move || (0..count()).map(hp).sum::<u32>();
    let start_of = move |m: usize| order.with(|o| o.iter().take_while(|&&k| k != m).map(|&k| pitch(k)).sum::<f32>());
    let reorder = move |from: usize, to: usize| {
        let mut o = order.get_untracked();
        let to = to.min(o.len().saturating_sub(1));
        if from == to || from >= o.len() {
            return;
        }
        let m = o.remove(from);
        o.insert(to, m);
        order.set(o);
        cx.emit(ModuleRackEvent::Move(from as u32, to as u32));
    };
    let (focus, held) = (signal(None::<usize>), signal(None::<usize>));
    effect(move || {
        let Some(m) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let slot = move || order.with(|o| o.iter().position(|&k| k == m).unwrap_or(0));
        on_key_with("right", keys.clone(), move |_| reorder(slot(), slot() + 1));
        on_key_with("left", keys.clone(), move |_| reorder(slot(), slot().saturating_sub(1)));
    });
    let module = move |m: usize| {
        let (x, lift) = (animated_value(untracked(move || start_of(m))), animated_value(0.0));
        let scale = signal(untracked(unit));
        // A new width of the track lands at once; only a new order moves.
        effect(move || {
            let (to, now) = (start_of(m), unit());
            if scale.get_untracked() == now {
                spring(&x, to, motion::GENTLE);
            } else {
                scale.set(now);
                x.set(to);
            }
        });
        let title = move || typeset(text(move || name(m)).whitespace_nowrap(), NAME).text_color(color::foreground);
        let heading = move || {
            if turned.get() {
                let long = move || px(measure(&name(m), NAME).ceil());
                view().flex_1().items_center().justify_center().child(title().w(long).flex_shrink_0().rotate(UPWARDS)).into_element()
            } else {
                view().flex_1().child(title()).into_element()
            }
        };
        state_transition(view())
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || fill_or(name(m), &word(2), &[("name", &name(m)), ("hp", &hp(m).to_string())]))
            .on_focus(move || focus.set(Some(m)))
            .on_blur(move || focus.set(None))
            .absolute()
            .left(GAP)
            .top(GAP)
            .w(move || px(across(m)))
            .h(move || tall() - GAP * 2.0)
            .p(space::S2)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if quiet() { AdaptiveColor::TRANSPARENT } else { color::border() })
            .bg(move || if quiet() { color::secondary() } else { color::card() })
            .style_when(move || !quiet(), |s| s.shadow(shadow::XS))
            .style_when(move || held.get() == Some(m), |s| s.shadow(shadow::MD))
            .focus_visible(ringed)
            .cursor(Cursor::Grab)
            .z_index(move || if held.get() == Some(m) || focus.get() == Some(m) { 1 } else { 0 })
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &lift)
            .pan_activation(if scrolls.get() { PanActivation::vertical(space::S2, space::S2) } else { PanActivation::default() })
            .pan_values(Some(&x), None)
            .on_pan_start(move |_: &PanEvent| {
                held.set(Some(m));
                animate(&lift, -space::S0_5.0, motion::FAST, motion::OUT);
            })
            .on_pan_end(move |e: &PanEvent| {
                held.set(None);
                animate(&lift, 0.0, motion::FAST, motion::OUT);
                let center = e.value_x.expect("a module's pan binds X") + pitch(m) / 2.0;
                let from = order.with(|o| o.iter().position(|&k| k == m).unwrap_or(0));
                let to = order.with(|o| {
                    let mut edge = 0.0;
                    o.iter().position(|&k| {
                        edge += pitch(k);
                        center < edge
                    })
                    .unwrap_or(o.len() - 1)
                });
                if from == to {
                    spring(&x, start_of(m), motion::GENTLE);
                }
                reorder(from, to);
            })
            .child(dynamic(heading))
            .child(
                typeset(text(move || width(m)).whitespace_nowrap(), text::CAPTION)
                    .tabular_nums()
                    .text_color(color::muted_foreground)
                    .style_when(turned, |s| s.self_center())
                    .style_when(move || !sized.get(), |s| s.hidden()),
            )
    };
    let free = move || fill(&word(1), &[("n", &total().saturating_sub(used()).to_string())]);
    let track = view()
        .relative()
        .w_full()
        .h(move || tall() + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if quiet() { color::border() } else { AdaptiveColor::TRANSPARENT })
        .bg(move || if quiet() { AdaptiveColor::TRANSPARENT } else { color::muted() })
        .on_layout(move |b: &Bounds<Points>| seen.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(
            scroll()
                .horizontal()
                .scrollbar(false)
                .size_full()
                .child(view().h(tall).w(move || px(if scrolls.get() { filled() } else { seen.get() })).child(dynamic(move || view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).children((0..count()).map(module)).into_element()))),
        );
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .child(track)
        .child(typeset(text(free), text::CAPTION).self_end().tabular_nums().text_color(move || if used() > total() { color::destructive() } else { color::muted_foreground() }))
}
