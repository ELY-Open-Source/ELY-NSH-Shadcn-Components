//! 0269 ChatThread: a conversation that scrolls; own messages on the right, a button down to the newest while reading back.

use std::cmp::Reverse;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, IconGlyph, Size, button,
    motion::animate,
    styled::{
        avatar::{avatar, metrics},
        icon_button::icon_button,
        look::{card, named, says, told},
        message_bubble::{MessageBubbleVariant, aside, joined, marker, message_bubble},
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, text},
};

/// The look of a [`ChatThread`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChatThreadVariant {
    /// Bubbles, others' with their avatars on the left, own ones on the right.
    #[default]
    Default,
    /// One line for each message: its time, its author and its words.
    Compact,
}

/// The props of [`ChatThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChatThreadProps {
    /// What screen readers call the thread.
    pub label: Prop<SharedString>,
    /// Each message's author; an empty one makes a notice from the system.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The messages, oldest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each message's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The author whose messages are own ones.
    #[prop(default)]
    pub me: Prop<SharedString>,
    /// The words: the day over the messages, sent, delivered, read, how many are new (`{n}`), and what screen readers call the button to the newest, which is left out without words.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChatThreadVariant>,
    /// The height: 448, 320 or 576 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 5.0,
        Size::Default => space::S16 * 7.0,
        Size::Large => space::S16 * 9.0,
    }
}

/// The width of a time and of a name in the compact look.
const TIME: Points = space::S12;
const NAME: f32 = 7.0;

/// A message: its author and its words.
type Line = (SharedString, SharedString);

/// How many of the messages `now` are new, when `unseen` at the end of `before` were, by the fewest messages edited, taken back and added; an edit by the same author counts as one. All past the last read one that stayed are new; without one, all from the first that stayed, as what stands before it is older and loaded.
fn fresh(before: &[Line], now: &[Line], unseen: usize) -> usize {
    let seen = before.len() - unseen.min(before.len());
    let (n, m) = (before.len() as isize, now.len() as isize);
    let goal = m - n;
    // Where the new ones start in `now` once message `x` of `before` stayed on diagonal `d`.
    let stay = |x: usize, d: isize, Reverse(from): Reverse<Option<usize>>| {
        let y = (x as isize + d) as usize;
        Reverse(if x < seen { Some(y + 1) } else { from.or(Some(y)) })
    };
    // The messages of `before` passed and where the new ones start on each diagonal, the earliest first, for this many steps off the way to `goal`, one fewer and two fewer.
    let mut far = [(); 3].map(|()| vec![None::<(usize, Reverse<Option<usize>>)>; (n + m + 3) as usize]);
    let at = |d: isize| (d + n + 1) as usize;
    for off in 0.. {
        far.rotate_right(1);
        let [here, one, two] = &mut far;
        let reach = off / 2;
        let (low, high) = ((goal.min(0) - reach).max(-n), (goal.max(0) + reach).min(m));
        for d in (low..goal).chain((goal + 1..=high).rev()).chain([goal]) {
            let added = if d <= goal { here[at(d - 1)] } else { two[at(d - 1)] }.filter(|(x, _)| *x as isize + d <= m);
            let gone = if d >= goal { here[at(d + 1)] } else { two[at(d + 1)] }.filter(|(x, _)| (*x as isize) < n).map(|(x, from)| (x + 1, from));
            let edited = one[at(d)].filter(|(x, _)| before.get(*x).zip(now.get((*x as isize + d) as usize)).is_some_and(|(a, b)| a.0 == b.0)).map(|(x, from)| (x + 1, stay(x, d, from)));
            let start = (off == 0 && d == 0).then_some((0, Reverse(None)));
            here[at(d)] = start.max(added).max(gone).max(edited).map(|(mut x, mut from)| {
                while before.get(x).is_some_and(|line| now.get((x as isize + d) as usize) == Some(line)) {
                    from = stay(x, d, from);
                    x += 1;
                }
                (x, from)
            });
        }
        if let Some((_, Reverse(from))) = here[at(goal)].filter(|(x, _)| *x as isize == n) {
            return now.len() - from.unwrap_or(0);
        }
    }
    unreachable!("taking all back and adding all is a way to `now`")
}

/// Who wrote message `i`, and whether it starts or ends a run by the same author.
#[derive(Clone, PartialEq)]
struct Place {
    author: SharedString,
    first: bool,
    last: bool,
}

/// A thread that stays at its newest message; read back, and new ones are counted on the button that leads down.
#[component]
pub fn ChatThread(props: ChatThreadProps) -> impl IntoElement {
    let compact = move || props.variant.get() == ChatThreadVariant::Compact;
    // Beside each other where there is room, else the name stands over the words.
    let roomy = || horizontal_size_class() != SizeClass::Compact;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let time = move |i: usize| props.times.with(|t| t.get(i).cloned().unwrap_or_default());
    let told = told(props.messages);
    let timed = move || props.times.with(|t| t.iter().any(|t| says(t)));
    let (rows, placed) = (element_ref(), signal(false));
    let lines = move || props.authors.with(|a| props.messages.with(|m| told.with(|t| t.iter().map(|i| (a.get(*i).cloned().unwrap_or_default(), m[*i].clone())).collect::<Vec<_>>())));
    let (at_foot, unseen, seen) = (signal(true), signal(0usize), stored(untracked(lines)));
    effect(move || {
        let now = lines();
        let before = seen.replace(now.clone());
        if !at_foot.get_untracked() {
            unseen.set(fresh(&before, &now, unseen.get_untracked()));
        } else if now != before {
            rows.scroll_to_end(!reduce_motion());
        }
    });
    let jump = move || {
        unseen.set(0);
        rows.scroll_to_end(!reduce_motion());
    };
    let shown = animated_value(0.0);
    effect(move || animate(&shown, if at_foot.get() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let last_own = computed(move || props.authors.with(|a| told.with(|t| t.iter().copied().rfind(|i| a.get(*i).is_some_and(|x| says(x) && *x == props.me.get())))));
    let line = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let body = move || props.messages.with(|m| m.get(i).cloned().unwrap_or_default());
        let place = computed(move || {
            props.authors.with(|a| {
                let of = |i: usize| a.get(i).cloned().unwrap_or_default();
                let (before, after) = told.with(|t| {
                    let at = t.partition_point(|x| *x < i);
                    (at.checked_sub(1).map(|p| of(t[p])), t.get(at + 1).map(|n| of(*n)))
                });
                Place { author: of(i), first: before != Some(of(i)), last: after != Some(of(i)) }
            })
        });
        let author = move || place.with(|p| p.author.clone());
        let own = move || place.with(|p| says(&p.author) && p.author == props.me.get());
        let system = move || place.with(|p| !says(&p.author));
        let bubble = move || {
            let message = message_bubble()
                .text(body)
                .author(move || if own() || !place.with(|p| p.first) { SharedString::default() } else { author() })
                .time(move || time(i))
                .statuses(move || vec![word(1), word(2), word(3)])
                .status(move || if last_own.get() == Some(i) { 2u32 } else { 3 })
                .variant(move || if system() { MessageBubbleVariant::System } else if own() { MessageBubbleVariant::Outgoing } else { MessageBubbleVariant::Incoming });
            let side = metrics(Size::Default).0;
            view()
                .flex_row()
                .items_end()
                .gap(space::S2)
                .pt(move || if place.with(|p| p.first) { space::S5 } else { space::S1 })
                .child(when(move || !own() && !system(), move || view().w(side).accessibility_elements_hidden(true).child(when(move || place.with(|p| p.last), move || avatar().name(author)))))
                .child(view().flex_1().min_w(space::S0).child(message))
        };
        let row = move || {
            view()
                .flex_row()
                .gap(space::S3)
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::SM)
                .hover(|s| s.bg(|| color::muted().opacity(opacity::VEIL)))
                .accessible(true)
                .label(move || joined(&[joined(&[time(i), author()], " "), body()], ": "))
                .child(when(timed, move || view().min_w(TIME).max_w(relative(0.3)).flex_shrink_0().child(when(move || says(&time(i)), move || aside(text(move || time(i)).number_of_lines(1)).tabular_nums().line_height(text::BODY.line_height)))))
                .child(
                    view()
                        .flex_1()
                        .min_w(space::S0)
                        .style_when(roomy, |s| s.flex_row().gap(space::S3))
                        .child(when(move || roomy() || !system(), move || view().style_when(roomy, |s| s.w(space::S16 / 4.0 * NAME)).flex_shrink_0().child(when(move || !system(), move || typeset(text(author).number_of_lines(1), text::LABEL).text_color(color::foreground)))))
                        .child(typeset(text(body), text::BODY).style_when(roomy, |s| s.flex_1()).text_color(move || if system() { color::muted_foreground() } else { color::foreground() })),
                )
        };
        dynamic(move || if compact() { row().into_element() } else { bubble().into_element() })
    };
    card(view())
        .relative()
        .w_full()
        .h(move || height(props.size.get()))
        .overflow_hidden()
        .child(
            scroll()
                .element_ref(&rows)
                .flex_1()
                .on_scroll(move |e: &ScrollEvent| {
                    let foot = e.offset.y.0 + e.size.height.0 >= e.content_size.height.0 - space::S8.0;
                    if foot != at_foot.get_untracked() {
                        at_foot.set(foot);
                    }
                    if foot {
                        unseen.set(0);
                    }
                })
                .on_layout(move |_: &Bounds<Points>| {
                    if !placed.get_untracked() {
                        placed.set(true);
                        rows.scroll_to_end(false);
                    }
                })
                .child(
                    view()
                        .p(space::S4)
                        .accessible(true)
                        .role(AccessibilityRole::List)
                        .label(props.label)
                        .child(when(move || says(&word(0)), move || marker(Prop::bind(move || word(0))).pb(space::S1)))
                        .child(each(move || told.get(), |i: &usize| *i, line)),
                ),
        )
        .child(
            view()
                .absolute()
                .bottom(space::S3)
                .left(space::S0)
                .right(space::S0)
                .items_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(when(
                    move || !at_foot.get(),
                    move || {
                        let label = move || if unseen.get() > 0 { fill(&word(4), &[("n", &unseen.get().to_string())]) } else { SharedString::default() };
                        view().max_w(relative(1.0)).bind_opacity(&shown).bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0])).child(dynamic(move || {
                            if !says(&label()) {
                                named(move || word(5), move || icon_button().glyph(IconGlyph::ChevronDown).label(move || word(5)).variant(IconButtonVariant::Outline).size(Size::Small).rounded(|| radius::FULL).style_when(|| true, |s| s.shadow(shadow::MD)).on_press(jump))
                            } else {
                                button().icon(Some(IconGlyph::ChevronDown)).label(label).variant(ButtonVariant::Outline).size(Size::Small).rounded(|| radius::FULL).style_when(|| true, |s| s.shadow(shadow::MD)).on_press(jump).into_element()
                            }
                        }))
                    },
                )),
        )
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Line, fresh};

    /// Message `i`, by one of two authors in turn.
    fn line(i: usize) -> Line {
        ((i % 2).to_string().into(), i.to_string().into())
    }

    fn lines(ids: impl IntoIterator<Item = usize>) -> Vec<Line> {
        ids.into_iter().map(line).collect()
    }

    /// Every list of up to `most` of four messages.
    fn lists(most: u32) -> Vec<Vec<Line>> {
        (0..=most).flat_map(|n| (0..4_usize.pow(n)).map(move |code| lines((0..n).map(|k| code / 4_usize.pow(k) % 4)))).collect()
    }

    /// Every way to pair messages of `before` with later and later ones of `now` by the same author, by place.
    fn pairings(before: &[Line], now: &[Line], from: (usize, usize)) -> Vec<Vec<(usize, usize)>> {
        let mut all = vec![vec![]];
        for x in from.0..before.len() {
            for y in (from.1..now.len()).filter(|y| now[*y].0 == before[x].0) {
                all.extend(pairings(before, now, (x + 1, y + 1)).into_iter().map(|rest| [vec![(x, y)], rest].concat()));
            }
        }
        all
    }

    /// How many of `now` are new where the `pairs` stayed: those unread that stayed, and those added past what was read; with one that stayed after it and none before, it is an older one that loaded.
    fn told(pairs: &[(usize, usize)], now: usize, seen: usize) -> usize {
        let new = |y: usize| match pairs.iter().find(|(_, at)| *at == y) {
            Some((x, _)) => *x >= seen,
            None => pairs.is_empty() || pairs.iter().any(|(_, at)| *at < y) && !pairs.iter().any(|(x, at)| *at > y && *x < seen),
        };
        (0..now).filter(|y| new(*y)).count()
    }

    /// What each way to come from `before` to `now` by the fewest messages edited, taken back and added leaves new.
    fn ways(before: &[Line], now: &[Line], seen: usize) -> BTreeSet<usize> {
        let changes = |pairs: &[(usize, usize)]| before.len() + now.len() - 2 * pairs.len() + pairs.iter().filter(|(x, y)| before[*x] != now[*y]).count();
        let all = pairings(before, now, (0, 0));
        let fewest = all.iter().map(|p| changes(p)).min().unwrap();
        all.iter().filter(|p| changes(p) == fewest).map(|p| told(p, now.len(), seen)).collect()
    }

    #[test]
    fn any_changes_at_once_count_as_the_fewest_that_explain_them() {
        let after = lists(4);
        for before in lists(3) {
            for now in &after {
                for unseen in 0..=before.len() {
                    let counts = ways(&before, now, before.len() - unseen);
                    let count = fresh(&before, now, unseen);
                    assert!(counts.contains(&count), "{count} is not of {counts:?}: {before:?}, {unseen} new, became {now:?}");
                }
            }
        }
    }

    #[test]
    fn messages_that_load_come_and_go_together_are_told_apart() {
        for older in 0..4 {
            for more in 0..4 {
                for unseen in 0..3 {
                    let before = lines(10..15);
                    assert_eq!(fresh(&before, &lines(10 - older..15 + more), unseen), unseen + more, "{older} loaded and {more} came past {unseen} new");
                    let without = lines((10 - older..15 + more).filter(|i| *i != 11));
                    assert_eq!(fresh(&before, &without, unseen), unseen + more, "a read one went as {older} loaded and {more} came past {unseen} new");
                }
            }
        }
        assert_eq!(fresh(&lines([1]), &lines([2]), 0), 1, "another author's message took the place of the last read one");
        assert_eq!(fresh(&lines([1]), &lines([3]), 0), 0, "the last read message was edited");
        assert_eq!(fresh(&[], &lines(0..3), 0), 3, "the first ones came");
        assert_eq!(fresh(&lines([0, 2, 4]), &lines([1, 2, 4]), 2), 2, "the read one went as another author's older one loaded");
    }
}
