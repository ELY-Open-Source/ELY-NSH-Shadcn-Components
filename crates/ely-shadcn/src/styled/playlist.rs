//! 0234 Playlist: a queue of tracks with their lengths, the current one marked by bars that move while it plays.

use nsh_core::{AccessibilityCurrent, TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{ringed, says, told},
        scrubber::clock,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Playlist`]; `list` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PlaylistVariant {
    /// Rows, the current one shaded.
    #[default]
    List,
    /// Each track a bordered card.
    Card,
}

/// The props of [`Playlist`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlaylistProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The tracks' titles, in order.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// Each track's length as `m:ss` or `h:mm:ss`, in the same order.
    #[prop(default)]
    pub durations: Prop<Vec<SharedString>>,
    /// The index of the current track; the list keeps the one chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The current track plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The heading, across from the length of all tracks: `{n}` is their number.
    #[prop(default)]
    pub count: Prop<SharedString>,
    /// What screen readers say after the title of the current track.
    #[prop(default)]
    pub current_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PlaylistVariant>,
}

/// What a [`Playlist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaylistEvent {
    /// A track was chosen: its index.
    #[args(index)]
    Select(u32),
}

/// How high the bars of the current track stand while it is paused, and what they go through while it plays.
const REST: [f32; 3] = [0.5, 0.9, 0.7];
const BEAT: [f32; 4] = [0.3, 1.0, 0.5, 0.3];

/// `h:mm:ss`, `m:ss` or `ss` as seconds; what is not a number of them counts as 0.
fn seconds(length: &str) -> f64 {
    length.split(':').fold(0.0, |sum, part| sum * 60.0 + part.trim().parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0).unwrap_or(0.0))
}

/// The bars beside the current track.
fn bars(playing: Prop<bool>) -> View {
    let bar = move |(i, rest): (usize, f32)| {
        let high = animated_value(rest);
        effect(move || {
            if playing.get() && !reduce_motion() {
                high.keyframes(BEAT.map(Keyframe::new), KeyframeTiming::new(motion::EMPHASIS + motion::FAST * i as f32).infinite());
            } else {
                high.set(rest);
            }
        });
        view().w(stroke::LINE).h_full().rounded(radius::FULL).bg(color::primary).origin_bottom().bind_transform(TransformKind::ScaleY, &high)
    };
    view().flex_row().gap(stroke::LINE).h(space::S3).children(REST.into_iter().enumerate().map(bar))
}

/// A press, Return or Space chooses a track.
#[component]
pub fn Playlist(props: PlaylistProps, cx: Scope<PlaylistEvent>) -> impl IntoElement {
    let chosen = linked_signal(move || props.value.get() as usize);
    let card = move || props.variant.get() == PlaylistVariant::Card;
    let told = told(props.tracks);
    let total = move || props.durations.with(|d| told.with(|t| t.iter().filter_map(|i| d.get(*i)).map(|t| seconds(t)).sum::<f64>()));
    let head = view()
        .flex_row()
        .justify_between()
        .gap(space::S4)
        .px(move || if card() { space::S0 } else { space::S3 })
        .child(view().flex_1().child(when(move || props.count.with(|c| says(c)), move || {
            typeset(text(move || SharedString::from(props.count.with(|c| c.replace("{n}", &told.with(Vec::len).to_string())))).number_of_lines(1), text::LABEL).text_color(color::foreground)
        })))
        .child(typeset(text(move || SharedString::from(clock(total()))).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground));
    // It keeps the index the app gave it, whatever is empty before it, and shows its place among those that are there.
    let row = move |(place, i): (usize, usize)| {
        let here = move || chosen.get() == i;
        let title = move || props.tracks.with(|t| t.get(i).cloned().unwrap_or_default());
        let length = move || props.durations.with(|d| d.get(i).cloned().unwrap_or_default());
        let lead = dynamic(move || {
            if here() {
                return bars(props.playing).into_element();
            }
            // Under a pointer the number gives way to what a press does.
            let number = typeset(text((place + 1).to_string()), text::BODY).tabular_nums().text_color(color::muted_foreground).group_hover(|s| s.opacity(0.0));
            let glyph = view().absolute().inset(space::S0).items_center().justify_center().opacity(0.0).group_hover(|s| s.opacity(1.0)).child(icon().glyph(IconGlyph::Play).size(Size::Small));
            view().relative().w_full().items_center().child(number).child(glyph).into_element()
        });
        let button = nsh_base::button()
            .accessibility_label(move || Some(if here() && props.current_label.with(|l| says(l)) { SharedString::from(format!("{}, {}", title(), props.current_label.get())) } else { title() }))
            .accessibility_state(move || AccessibilityState { current: here().then_some(AccessibilityCurrent::True), ..AccessibilityState::default() })
            .on_press(move || {
                chosen.set(i);
                cx.emit(PlaylistEvent::Select(i as u32));
            })
            .group()
            .min_h(touch_height(size::CONTROL_LARGE))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .px(space::S3)
            .rounded(move || if card() { radius::LG } else { radius::MD })
            .bg(move || if here() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .style_when(card, move |s| s.min_h(size::HEADER).px(space::S4).border(stroke::BORDER).border_color(move || if here() { color::primary() } else { color::border() }))
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(view().w(space::S4).items_center().child(lead))
            .child(typeset(text(title).number_of_lines(1), text::BODY).flex_1().text_color(color::foreground).style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight))))
            .child(when(move || says(&length()), move || typeset(text(length).number_of_lines(1), text::BODY).max_w(relative(0.5)).tabular_nums().text_color(color::muted_foreground)));
        state_transition(button)
    };
    let rows = dynamic(move || view().role(AccessibilityRole::List).label(props.label).gap(move || if card() { space::S2 } else { space::S0_5 }).children(told.get().into_iter().enumerate().map(row)));
    view().w_full().gap(space::S3).child(head).child(rows)
}

#[cfg(test)]
mod tests {
    use super::seconds;

    #[test]
    fn a_length_is_a_number_of_seconds() {
        for (length, found) in [("1:02:03", 3723.0), ("3:05", 185.0), ("42", 42.0), ("", 0.0), ("inf", 0.0), ("NaN", 0.0), ("-3:05", 5.0), ("live", 0.0)] {
            assert_eq!(seconds(length), found, "{length}");
        }
    }
}
