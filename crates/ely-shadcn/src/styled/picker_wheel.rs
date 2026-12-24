//! 0297 PickerWheel: columns of options on a wheel that turns under the finger and rests on one of each.

use nsh_core::{AccessibilityActionDef, AccessibilityValue, FadingEdge, ScrollbarSetting, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    styled::{look::{named, says}, text::typeset},
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The look of a [`PickerWheel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PickerWheelVariant {
    /// The options curve away from the chosen one.
    #[default]
    Default,
    /// The options stay flat.
    Flat,
}

/// The props of [`PickerWheel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PickerWheelProps {
    /// What screen readers call the picker.
    pub label: Prop<SharedString>,
    /// The headings over the columns; none shows no headings, and screen readers call a column without one by `label`.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each column's options.
    #[prop(default)]
    pub columns: Prop<Vec<Vec<SharedString>>>,
    /// The index of the chosen option of each column, the last one's for any past it; the wheel keeps where it was turned until the app sets others.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The height of an option: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PickerWheelVariant>,
}

/// What a [`PickerWheel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickerWheelEvent {
    /// A column came to rest on another option, also when its options got too few for the chosen one: the column and the option's index.
    #[args(column, index)]
    Change(u32, u32),
}

/// The options a column shows, the chosen one in the middle.
const SHOWN: f32 = 5.0;

/// The options over and under the chosen one.
const AROUND: f32 = 2.0;

/// The degrees an option takes on the wheel.
const ARC: f32 = 22.0;

/// How many options away from the chosen one the wheel's back begins.
const BACK: i32 = 4;

/// How far an option `rows` over the chosen one moves towards it, in options, and how far it leans back, in degrees.
fn lean(rows: f32) -> (f32, f32) {
    let angle = rows * ARC;
    (rows - angle.to_radians().sin() / ARC.to_radians(), angle)
}

/// A fling glides and snaps natively; Up, Down, Home and End, or a screen reader's swipes, step the focused column.
#[component]
pub fn PickerWheel(props: PickerWheelProps, cx: Scope<PickerWheelEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    // The columns with an option that says something.
    let columns = computed(move || props.columns.with(|o| (0..o.len()).filter(|c| o[*c].iter().any(|o| says(o))).collect::<Vec<_>>()));
    let headed = computed(move || columns.with(|all| props.names.with(|n| all.iter().any(|c| n.get(*c).is_some_and(|n| says(n))))));
    let column = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let c = at.get_untracked();
        // The wheel holds the options that say something, each by its index among all.
        let kept = computed(move || props.columns.with(|o| o.get(c).map(|o| (0..o.len()).filter(|i| says(&o[*i])).collect::<Vec<_>>())).unwrap_or_default());
        let last = move || kept.with(|k| k.len().saturating_sub(1)) as u32;
        let index = move |at: u32| kept.with(|k| k.get(at as usize).map(|i| *i as u32));
        let place = move |index: u32| kept.with(|k| k.iter().rposition(|i| *i <= index as usize)).unwrap_or_default() as u32;
        let nearest = move |of: u32| index(place(of)).unwrap_or(of);
        let option = move |at: usize| kept.with(|k| k.get(at).copied()).and_then(|i| props.columns.with(|o| o.get(c).and_then(|o| o.get(i)).cloned())).unwrap_or_default();
        let name = move || props.names.with(|n| n.get(c).cloned()).unwrap_or_default();
        let asked = computed(move || props.values.with(|v| v.get(c).copied().unwrap_or_default()));
        // The index of the option the wheel shows, and the one the app knows of: what it asked for or was told last.
        let (shown, known) = (signal(untracked(|| nearest(asked.get()))), stored(asked.get_untracked()));
        let chosen = computed(move || place(shown.get()));
        let (y, wheel) = (animated_value(0.0), element_ref());
        let turn = move |i: u32, animated: bool| wheel.scroll_to_offset(pitch() * i as f32, animated && !reduce_motion());
        let show = move |index: u32| {
            shown.set(index);
            if known.replace(index) != index {
                cx.emit(PickerWheelEvent::Change(c as u32, index));
            }
        };
        let land = move |at: u32| {
            if let Some(index) = untracked(|| index(at.min(last()))).filter(|index| *index != shown.get_untracked()) {
                show(index);
            }
        };
        let step = move |by: i32| {
            let i = chosen.get_untracked().saturating_add_signed(by).min(untracked(last));
            untracked(|| turn(i, true));
            land(i);
        };
        let (tall, set, stood) = (stored(untracked(pitch)), stored(asked.get_untracked()), stored(chosen.get_untracked()));
        effect(move || {
            let resized = tall.replace(pitch()) != pitch();
            let at = chosen.get();
            if stood.replace(at) != at || resized {
                turn(at, !resized);
            }
        });
        // An option that goes hands over to the one before it, which the app hears of; what the app asks for it knows.
        effect(move || {
            let new = asked.get();
            let told = set.replace(new) != new;
            if told {
                known.replace(new);
            }
            let to = nearest(known.get());
            if to != shown.get_untracked() {
                if told { shown.set(to) } else { show(to) }
            }
        });
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() };
            on_key_with("down", keys.clone(), move |_| step(1));
            on_key_with("up", keys.clone(), move |_| step(-1));
            on_key_with("home", keys.clone(), move |_| step(i32::MIN));
            on_key_with("end", keys, move |_| step(i32::MAX));
        });
        let options = dynamic(move || {
            let (h, flat) = (pitch(), props.variant.get() == PickerWheelVariant::Flat);
            let row = move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
                let i = i.get_untracked();
                let away = (-BACK..=BACK).map(|n| n as f32);
                let near = away.clone().map(|n| h.0 * (i as f32 + n)).collect::<Vec<_>>();
                let dim = away.clone().map(|n| if n == 0.0 { 1.0 } else { opacity::DISABLED }).collect::<Vec<_>>();
                let row = typeset(text(move || option(i)).number_of_lines(1), text::BODY)
                    .h(h)
                    .line_height(h)
                    .px(space::S1)
                    .text_center()
                    .tabular_nums()
                    .text_color(color::foreground)
                    .bind_opacity(&y.interpolate(&near, &dim));
                if flat {
                    return row;
                }
                let (shift, tilt): (Vec<f32>, Vec<f32>) = away.map(|n| (lean(n).0 * h.0, lean(n).1)).unzip();
                row.bind_transform(TransformKind::TranslateY, &y.interpolate(&near, &shift)).bind_transform(TransformKind::RotateX, &y.interpolate(&near, &tilt))
            };
            view().py(h * AROUND).child(each(move || (0..kept.with(Vec::len)).collect::<Vec<_>>(), |i: &usize| *i, row))
        });
        let middle = move || view().absolute().left(space::S0).right(space::S0).top(move || pitch() * AROUND).h(pitch);
        // The bands of the columns join into one, rounded at its ends.
        let band = middle()
            .bg(color::accent)
            .style_when(move || columns.with(|all| all.first() == Some(&c)), |s| s.rounded_l(radius::LG))
            .style_when(move || columns.with(|all| all.last() == Some(&c)), |s| s.rounded_r(radius::LG));
        let ring = middle().rounded(radius::LG).pointer_events(PointerEvents::None).group_focus_visible(|s| s.border(stroke::LINE).border_color(color::ring));
        let turning = scroll()
            .element_ref(&wheel)
            .scroll_value(&y)
            .scrollbar(ScrollbarSetting::Hidden)
            .snap_interval(pitch)
            .fading_edge_length(move || FadingEdge::both(pitch() * AROUND))
            .content_offset(point(space::S0, untracked(move || pitch() * chosen.get() as f32)))
            .on_scroll_end(move |at: &Point<Points>| land((at.y.0 / untracked(pitch).0).round().max(0.0) as u32))
            .h(move || pitch() * SHOWN)
            .child(options);
        view()
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(move || Some(name()).filter(|n| says(n)).unwrap_or_else(|| props.label.get()))
            .accessibility_value(move || {
                let now = chosen.get();
                Some(AccessibilityValue { min: Some(0.0), max: Some(last() as f32), now: Some(now as f32), text: Some(option(now as usize).to_string().into()), ..AccessibilityValue::default() })
            })
            .accessibility_actions(vec![AccessibilityActionDef { name: "increment".into(), label: None }, AccessibilityActionDef { name: "decrement".into(), label: None }])
            .on_accessibility_action(move |action: &str| match action {
                "increment" => step(1),
                "decrement" => step(-1),
                _ => {}
            })
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .group()
            .flex_1()
            .min_w(touch_min())
            .gap(space::S1)
            .child(when(move || headed.get(), move || {
                view().h(text::CAPTION.line_height).child(named(name, move || typeset(text(name).number_of_lines(1), text::CAPTION).text_center().text_color(color::muted_foreground)))
            }))
            .child(view().child(band).child(turning).child(ring))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .style_when(move || columns.with(Vec::is_empty), |s| s.hidden())
        .child(scroll().horizontal().scrollbar(ScrollbarSetting::Hidden).child(view().flex_row().min_w(relative(1.0)).child(each(columns, |c: &usize| *c, column))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_gather_towards_the_ends_of_the_wheel() {
        let place = |rows: f32| rows - lean(rows).0;
        assert_eq!(place(0.0), 0.0);
        let gaps = [1.0, 2.0, 3.0, 4.0].map(|n| place(n) - place(n - 1.0));
        assert!(gaps.windows(2).all(|g| g[1] < g[0]) && gaps[3] > 0.0, "{gaps:?}");
        assert!(lean(BACK as f32).1 < 90.0);
    }
}
