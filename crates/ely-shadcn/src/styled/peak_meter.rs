//! 0321 PeakMeter: a column for each channel that rises at once and falls slowly, a line that holds its peak, and a lamp that stays lit once it clipped.

use std::time::Duration;

use nsh_core::{TransformKind, element::Owner, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::animate,
    styled::{
        button::{ButtonVariant, face, height},
        fader_bank::{heard, over, signed},
        look::{card, named, says},
        stat_card::spoken,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`PeakMeter`]; `zones` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PeakMeterVariant {
    /// Columns in three colors, parted at -18 and -6 dBFS.
    #[default]
    Zones,
    /// Columns in the primary color, in the error color over -6 dBFS only.
    Mono,
}

/// The props of [`PeakMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PeakMeterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The channels' names, under their columns.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's level in dBFS; the columns run from -60 to 0, which clips.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The words over the peak and beside the clip lamp, what screen readers call the button that resets both (empty: no button), then the peak: `{value}` is the highest level since the last reset.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PeakMeterVariant>,
    /// The columns' height: 96, 160 or 240 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PeakMeter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PeakMeterEvent {
    /// The peak and the clip lamp were reset.
    Reset,
}

/// The lowest level of the scale, in dBFS.
const FLOOR: f32 = -60.0;

/// The levels where a louder zone begins, in dBFS.
const ZONES: [f32; 2] = [-18.0, -6.0];

/// The levels with a number beside the columns, in dBFS; low columns have no room for the second.
const NUMBERS: [f32; 5] = [0.0, ZONES[1], ZONES[0], -36.0, FLOOR];

/// The widest the name under a column gets.
const NAME: Points = space::S16;

/// The height of the columns at `size`.
fn tall(size: Size) -> f32 {
    match size {
        Size::Small => space::S16.0 * 1.5,
        Size::Default => space::S16.0 * 2.5,
        Size::Large => space::S16.0 * 3.75,
    }
}

/// How far up the scale `db` stands, 0 to 1.
fn share(db: f32) -> f32 {
    (db.max(FLOOR).min(0.0) - FLOOR) / -FLOOR
}

/// The highest level and whether one clipped, since `round` last changed; a level that is no number, endless ones too, is none.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Held {
    round: u32,
    peak: f32,
    clipped: bool,
}

/// Columns over their names, the peak and the reset button beside them; screen readers hear the label, the peak and whether it clipped.
#[component]
pub fn PeakMeter(props: PeakMeterProps, cx: Scope<PeakMeterEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let level = move |i: usize| props.values.with(|v| v.get(i).copied().filter(|db| db.is_finite()).unwrap_or(FLOOR));
    let round = signal(0_u32);
    let since = stored(Held { round: 0, peak: f32::NEG_INFINITY, clipped: false });
    let held = computed(move || {
        let round = round.get();
        props.values.with(|levels| {
            since.with(|held| {
                *held = if held.round == round {
                    levels.iter().filter(|db| db.is_finite()).fold(*held, |h, &db| Held { round, peak: h.peak.max(db), clipped: h.clipped || db >= 0.0 })
                } else {
                    Held { round, peak: if levels.iter().any(|db| db.is_finite()) { FLOOR } else { f32::NEG_INFINITY }, clipped: false }
                };
                *held
            })
        })
    });
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let column = move |i: usize| {
        let high = tall(props.size.get());
        let now = move || share(level(i));
        let start = untracked(now);
        let (fill, line) = (animated_value(start), animated_value(start));
        let (last, peak, wait) = (stored(start), stored(start), stored(None::<Spawned<()>>));
        // The timer is the column's: one of the effect's would end with the next level.
        let own = Owner::current();
        effect(move || {
            let to = now();
            let rises = to > last.replace(to);
            animate(&fill, to, if rises { motion::FAST } else { motion::EMPHASIS }, motion::OUT);
            if to < peak.get() {
                return;
            }
            peak.replace(to);
            line.set(to);
            let drop = own.run(|| {
                set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
                    peak.replace(0.0);
                    animate(&line, last.get(), motion::EMPHASIS, motion::IN);
                })
            });
            if let Some(before) = wait.replace(Some(drop)) {
                before.cancel();
            }
        });
        effect(move || {
            if round.get() > 0 {
                peak.replace(0.0);
                animate(&line, last.get(), motion::FAST, motion::OUT);
            }
        });
        let zone = move |from: f32, to: f32, tone: fn() -> AdaptiveColor| view().absolute().left(space::S0).right(space::S0).bottom(px(high * share(from))).h(px(high * (share(to) - share(from)))).bg(tone);
        let zones = dynamic(move || {
            let mono = props.variant.get() == PeakMeterVariant::Mono;
            let (low, middle): (fn() -> AdaptiveColor, fn() -> AdaptiveColor) = if mono { (color::primary, color::primary) } else { (color::success, color::warning) };
            [zone(FLOOR, ZONES[0], low), zone(ZONES[0], ZONES[1], middle), zone(ZONES[1], 0.0, color::destructive)]
        });
        // A window that slides up over zones that stand still.
        let lit = view()
            .absolute()
            .inset(space::S0)
            .overflow_hidden()
            .bind_transform(TransformKind::TranslateY, &fill.interpolate(&[0.0, 1.0], &[high, 0.0]))
            .child(view().absolute().inset(space::S0).bind_transform(TransformKind::TranslateY, &fill.interpolate(&[0.0, 1.0], &[-high, 0.0])).child(zones));
        let seam = |db: f32| view().absolute().left(space::S0).right(space::S0).bottom(px(high * share(db))).h(stroke::LINE).bg(color::card);
        let bar = view()
            .w(space::S3)
            .h(px(high))
            .rounded(radius::SM)
            .overflow_hidden()
            .bg(color::muted)
            .child(lit)
            .children(ZONES.map(seam))
            .child(view().absolute().top(space::S0).left(space::S0).right(space::S0).h(stroke::LINE).bg(color::foreground).bind_transform(TransformKind::TranslateY, &line.interpolate(&[0.0, 1.0], &[high - stroke::LINE.0, 0.0])));
        let title = move || props.channels.with(|c| c.get(i).cloned().unwrap_or_default());
        let name = named(title, move || typeset(text(title).number_of_lines(1), caption).max_w(NAME).text_color(color::muted_foreground));
        view().items_center().gap(space::S2).child(bar).child(name)
    };
    let count = computed(move || props.values.with(Vec::len).max(props.channels.with(Vec::len)));
    let columns = dynamic(move || {
        view().flex_row().gap(space::S2).children((0..count.get()).map(column))
    });
    let scale = dynamic(move || {
        let high = tall(props.size.get());
        let number = move |db: f32| {
            let words = typeset(text(signed(db, 0)).whitespace_nowrap(), text::CAPTION).tabular_nums().text_color(color::muted_foreground);
            view().absolute().right(space::S0).bottom(px(high * share(db))).h(space::S0).justify_center().child(words)
        };
        let low = props.size.get() == Size::Small;
        view().w(space::S6).flex_shrink_0().h(px(high)).children(NUMBERS.into_iter().filter(|&db| !low || db != ZONES[1]).map(number).collect::<Vec<_>>())
    });
    let readout = move || SharedString::from(word(3).replace("{value}", &signed(heard(held.get().peak, FLOOR), 1)));
    let clipped = move || held.get().clipped;
    let meter = view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(spoken([props.label.get(), readout(), if clipped() { word(1) } else { SharedString::default() }])))
        .flex_row()
        .gap(space::S2)
        .max_w(relative(1.0))
        .child(scale)
        .child(view().flex_shrink(1.0).min_w(space::S0).child(scroll().horizontal().child(columns)));
    let reset = move || {
        let reset = nsh_base::button()
            .accessibility_label(move || Some(word(2)))
            .on_press(move || {
                round.update(|r| *r += 1);
                cx.emit(PeakMeterEvent::Reset);
            })
            .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(Size::Small))))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S1_5)
            .h(height(Size::Small))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .px(space::S3);
        face(reset, || ButtonVariant::Outline)
            .style_when(clipped, |s| s.bg(|| color::destructive().opacity(opacity::TINT)).border_color(color::destructive).text_color(color::destructive))
            .child(over(clipped, color::input))
            .child(named(move || word(1), move || typeset(text(move || word(1)).number_of_lines(1), text::LABEL).flex_shrink(1.0)))
    };
    let peak = view()
        .max_w(relative(1.0))
        .child(typeset(text(move || word(0)).number_of_lines(1), text::BODY).text_color(color::muted_foreground).style_when(move || word(0).is_empty(), |s| s.hidden()))
        .child(typeset(text(readout).number_of_lines(1), text::H3).tabular_nums().text_color(color::card_foreground).style_when(move || word(3).is_empty(), |s| s.hidden()));
    let body = card(view()).max_w(relative(1.0)).flex_row().flex_wrap().gap(space::S6).p(space::S5).child(meter).child(view().max_w(relative(1.0)).justify_between().items_start().gap(space::S4).style_when(move || [0, 2, 3].iter().all(|&i| word(i).is_empty()), |s| s.hidden()).child(peak).child(named(move || word(2), reset)));
    // Hugs the meter in a column without leaving the middle of a row.
    view().items_start().child(body)
}
