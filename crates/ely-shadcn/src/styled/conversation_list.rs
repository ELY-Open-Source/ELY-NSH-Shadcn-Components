//! 0272 ConversationList: an inbox of conversations with a search field, the pinned ones first, and counts of what is unread.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    BadgeVariant, IconGlyph, IconVariant, Size, badge, icon,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        avatar::avatar,
        look::{card, ringed, says, told},
        message_bubble::{aside, joined},
        text::{fill, typeset},
        text_field::{entry, field_box},
    },
    tokens::{TypeStyle, color, motion, radius, size, space, text},
};

/// The look of a [`ConversationList`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ConversationListVariant {
    /// Avatar, name, time and the last message, on two lines.
    #[default]
    Default,
    /// One line for each: a dot while something is unread, the name and the time.
    Compact,
}

/// The props of [`ConversationList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConversationListProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// Each conversation's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each conversation's last message.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// Each conversation's last time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How many messages of each are unread; 0 shows none.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// Each conversation's marks: 1 pinned, 2 muted, 3 both.
    #[prop(default)]
    pub marks: Prop<Vec<u32>>,
    /// The words: the search field, which is left out without them, the heading of the pinned ones, muted, how many are unread (`{n}`), and what shows when nothing matches.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ConversationListVariant>,
}

/// What a [`ConversationList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationListEvent {
    /// A conversation was opened: its index in `names`.
    #[args(index)]
    Select(u32),
}

/// The name of a conversation with something unread stands out by its weight.
const UNREAD: TypeStyle = TypeStyle { weight: text::TITLE.weight, ..text::LABEL };

/// The search narrows the list by names and last messages while it is typed; the opened conversation stays marked.
#[component]
pub fn ConversationList(props: ConversationListProps, cx: Scope<ConversationListEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == ConversationListVariant::Compact;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (query, chosen) = (signal(String::new()), signal(None::<usize>));
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let preview = move |i: usize| props.previews.with(|p| p.get(i).cloned().unwrap_or_default());
    let time = move |i: usize| props.times.with(|t| t.get(i).cloned().unwrap_or_default());
    let mark = move |i: usize| props.marks.with(|m| m.get(i).copied().unwrap_or(0));
    let unread = move |i: usize| props.unread.with(|u| u.get(i).copied().unwrap_or(0));
    let told = told(props.names);
    // What was typed goes with the field.
    effect(move || {
        if !says(&word(0)) {
            query.set(String::new());
        }
    });
    let shown = move |pinned: bool| {
        let q = query.get().to_lowercase();
        told.get().into_iter().filter(|&i| (mark(i) & 1 == 1) == pinned && (q.is_empty() || name(i).to_lowercase().contains(&q) || preview(i).to_lowercase().contains(&q))).collect::<Vec<_>>()
    };
    let row = move |i: usize| {
        let here = move || chosen.get() == Some(i);
        let muted = move || mark(i) & 2 == 2;
        let pop = animated_value(1.0);
        effect(move || {
            if unread(i) > 0 && !reduce_motion() {
                pop.keyframes([Keyframe::new(0.6), Keyframe::new(1.1), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        let said = move || {
            let mut parts = vec![name(i), preview(i), time(i)];
            if unread(i) > 0 {
                parts.push(fill(&word(3), &[("n", &unread(i).to_string())]));
            }
            if muted() {
                parts.push(word(2));
            }
            joined(&parts, ", ")
        };
        let title = dynamic(move || typeset(text(name(i)).number_of_lines(1), if unread(i) > 0 { UNREAD } else { text::LABEL }).flex_1().text_color(color::foreground));
        let count = move || {
            view().bind_transform(TransformKind::Scale, &pop).child(
                badge().label(move || SharedString::from(unread(i).to_string())).variant(move || if muted() { BadgeVariant::Secondary } else { BadgeVariant::Default }).size(Size::Small),
            )
        };
        let last = move || {
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().flex_1().min_w(space::S0).child(when(move || says(&preview(i)), move || typeset(text(move || preview(i)).number_of_lines(1), text::BODY).text_color(color::muted_foreground))))
                .child(when(move || unread(i) > 0, count))
        };
        let lines = view()
            .flex_1()
            .min_w(space::S0)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(title)
                    .child(when(muted, || icon().glyph(IconGlyph::VolumeOff).variant(IconVariant::Muted).size(Size::Small)))
                    .child(when(move || says(&time(i)), move || aside(text(move || time(i)).number_of_lines(1)).max_w(relative(0.5)).tabular_nums())),
            )
            .child(when(move || !compact() && (says(&preview(i)) || unread(i) > 0), last));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(said()))
            .selected(here)
            .on_press(move || {
                chosen.set(Some(i));
                cx.emit(ConversationListEvent::Select(i as u32));
            })
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(move || touch_height(if compact() { size::CONTROL } else { space::S16 - space::S1 }))
            .px(space::S2_5)
            .py(space::S1_5)
            .rounded(radius::MD)
            .border(space::S0)
            .bg(move || if here() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(dynamic(move || {
                if compact() {
                    view().size(space::S2).rounded(radius::FULL).bg(move || if unread(i) > 0 { color::primary() } else { AdaptiveColor::TRANSPARENT }).into_element()
                } else {
                    avatar().name(move || name(i)).into_element()
                }
            }))
            .child(lines)
    };
    let section = move |pinned: bool| {
        dynamic(move || {
            let rows = shown(pinned);
            (!rows.is_empty()).then(|| {
                view()
                    .gap(space::S0_5)
                    .child(when(move || pinned && says(&word(1)), move || aside(text(move || word(1))).px(space::S2_5).py(space::S1)))
                    .children(rows.into_iter().map(row).collect::<Vec<_>>())
            })
        })
    };
    let plain = Prop::from(Size::Default);
    let search = move || {
        let find = nsh_base::input().value(query).label(move || word(0).to_string()).placeholder(move || word(0).to_string()).on_change(move |t: &str| query.set(t.to_string()));
        field_box(view(), plain, Prop::from(false), Prop::from(false))
            .h(touch_height(size::CONTROL))
            .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
            .child(entry(find, plain, Prop::from(false), Prop::from(false)))
    };
    card(view())
        .w_full()
        .gap(space::S2)
        .p(space::S2)
        .child(when(move || says(&word(0)), search))
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::List)
                .label(props.label)
                .gap(space::S2)
                .child(section(true))
                .child(section(false))
                .child(when(move || says(&word(4)) && shown(true).is_empty() && shown(false).is_empty(), move || typeset(text(move || word(4)), text::BODY).px(space::S4).py(space::S6).text_center().text_color(color::muted_foreground))),
        )
}