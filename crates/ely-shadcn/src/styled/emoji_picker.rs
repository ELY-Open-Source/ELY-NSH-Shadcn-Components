//! 0259 EmojiPicker: Unicode's emoji in group tabs over a searchable grid, with recent picks and a skin tone key (reference image 10 key rows, image 6 dot matrix panels).

use nsh_base::{EmojiEntry, EmojiGroup, EmojiGroupId, EmojiGroupLabels, EmojiPickerApi, EmojiSkinTone};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{text::typeset, text_field::caption},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`EmojiPicker`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EmojiPickerVariant {
    /// Group tabs above the grid and the lit emoji's name below it.
    #[default]
    Panel,
    /// The grid alone under the search field.
    Compact,
}

/// The props of [`EmojiPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmojiPickerProps {
    /// What screen readers call the picker, shown upper case above it.
    pub label: Prop<SharedString>,
    /// Shown in the empty search field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The ten group names: recent, smileys, people, nature, food, travel, activities, objects, symbols, flags.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The words: the no-match line (`{query}`), the skin tone key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EmojiPickerVariant>,
    /// Cells to a row: 8, 6 or 10.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EmojiPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmojiPickerEvent {
    /// An emoji was chosen: the emoji to insert, with the skin tone.
    #[args(emoji)]
    Select(String),
}

/// The groups in the order of `groups`.
const GROUPS: [EmojiGroupId; 10] = [
    EmojiGroupId::Recent,
    EmojiGroupId::SmileysEmotion,
    EmojiGroupId::PeopleBody,
    EmojiGroupId::AnimalsNature,
    EmojiGroupId::FoodDrink,
    EmojiGroupId::TravelPlaces,
    EmojiGroupId::Activities,
    EmojiGroupId::Objects,
    EmojiGroupId::Symbols,
    EmojiGroupId::Flags,
];

/// The skin tones in the key's turn, each with the raised hand that shows it.
const TONES: [(EmojiSkinTone, &str); 6] = [
    (EmojiSkinTone::None, "\u{270B}"),
    (EmojiSkinTone::Light, "\u{270B}\u{1F3FB}"),
    (EmojiSkinTone::MediumLight, "\u{270B}\u{1F3FC}"),
    (EmojiSkinTone::Medium, "\u{270B}\u{1F3FD}"),
    (EmojiSkinTone::MediumDark, "\u{270B}\u{1F3FE}"),
    (EmojiSkinTone::Dark, "\u{270B}\u{1F3FF}"),
];

/// The recent picks kept.
const RECENT: usize = 16;

/// The highlighted cell's class: ink under the pointer and the keys.
const HOT: &str = "focus:bg-ely-inverse focus:text-ely-inverse-foreground hover:bg-muted";

/// Cells to a row at `size`.
fn columns(size: Size) -> u32 {
    match size {
        Size::Small => 6,
        Size::Default => 8,
        Size::Large => 10,
    }
}

/// An emoji picker: the tab under the group in view carries a vermilion rule, a chosen emoji jumps in the readout and lands first in RECENT, and the tone key turns through the skin tones.
#[component]
pub fn EmojiPicker(props: EmojiPickerProps, cx: Scope<EmojiPickerEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == EmojiPickerVariant::Panel;
    let name = move |at: usize| props.groups.with(|g| g.get(at).cloned());
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let target = component_ref::<nsh_base::EmojiPicker>();
    let (recent, tone, query) = (signal(Vec::<SharedString>::new()), signal(0usize), signal(SharedString::default()));
    let (group, lit) = (signal(EmojiGroupId::SmileysEmotion), signal(None::<EmojiEntry>));
    let jump = animated_value(1.0);
    let shown = move || GROUPS.iter().enumerate().filter(move |(i, _)| *i > 0 || recent.with(|r| !r.is_empty())).map(|(i, g)| (i, *g)).collect::<Vec<_>>();
    let labels = move || {
        let mut l = EmojiGroupLabels::default();
        (l.recent, l.smileys_emotion, l.people_body, l.animals_nature, l.food_drink) = (name(0), name(1), name(2), name(3), name(4));
        (l.travel_places, l.activities, l.objects, l.symbols, l.flags) = (name(5), name(6), name(7), name(8), name(9));
        l
    };
    let tab = move |at: usize, id: EmojiGroupId| {
        let on = move || group.get() == id;
        let rule = animated_value(0.0);
        effect(move || animate(&rule, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        state_transition(
            nsh_base::button()
                .accessibility_label(move || name(at))
                .on_press(move || match target.api::<EmojiPickerApi>() {
                    Some(api) => api.scroll_to_group(id, Some(!reduce_motion())),
                    None => log::error!(target: "ely::emoji", "a tab pressed before the picker mounted"),
                })
                .relative()
                .h(touch_height(size::CONTROL))
                .px(space::S2)
                .items_center()
                .justify_center()
                .hover(|s| s.bg(color::muted))
                .focus(|s| s.bg(color::ring))
                .child(typeset(text(move || name(at).unwrap_or_default()), text::MICRO).text_color(move || if on() { color::foreground() } else { color::muted_foreground() }))
                .child(view().absolute().left(space::S1).right(space::S1).bottom(space::S0).h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &rule)),
        )
    };
    let tabs = move || {
        scroll().horizontal().child(
            view()
                .flex_row()
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .accessible(true)
                .role(AccessibilityRole::Tablist)
                .label(props.label)
                .child(dynamic(move || view().flex_row().children(shown().into_iter().map(|(i, g)| tab(i, g))).into_element())),
        )
    };
    let tone_key = state_transition(
        nsh_base::button()
            .accessibility_label(move || Some(word(1)))
            .on_press(move || tone.update(|t| *t = (*t + 1) % TONES.len()))
            .size(touch_height(size::CONTROL))
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .hover(|s| s.bg(color::muted))
            .focus(|s| s.bg(color::ring))
            .child(typeset(text(move || TONES[tone.get()].1), text::BODY)),
    );
    let readout = move || {
        view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .h(touch_height(size::CONTROL_LARGE))
        .px(space::S3)
        .border_t(stroke::BORDER)
        .border_color(color::foreground)
        .child(typeset(text(move || lit.with(|e| e.as_ref().map(|e| e.emoji.clone()).unwrap_or_default())), text::H2).bind_transform(TransformKind::Scale, &jump))
        .child(typeset(text(move || lit.with(|e| e.as_ref().map(|e| e.label.to_uppercase()).unwrap_or_default())), text::LABEL).flex_1().number_of_lines(1).text_color(color::muted_foreground))
            .child(view().w(space::S2).h(space::S2).bg(color::accent).style_when(move || lit.with(Option::is_none), |s| s.opacity(0.0)))
    };
    let picker = nsh_base::emoji_picker()
        .component_ref(&target)
        .query(move || Some(query.get()))
        .skin_tone(move || TONES[tone.get()].0)
        .columns(move || columns(props.size.get()))
        .groups(move || Some(shown().into_iter().map(|(_, g)| g).collect()))
        .recent(recent)
        .group_labels(labels)
        .placeholder(move || Some(props.placeholder.get()))
        .accessibility_label(move || Some(props.label.get()))
        .on_query_change(move |q: &SharedString| query.set(q.clone()))
        .on_group_change(move |g: &EmojiGroupId| group.set(*g))
        .on_highlight_change(move |e: &Option<EmojiEntry>| lit.set(e.clone()))
        .on_select(move |e: &nsh_base::EmojiPickerEvent| {
            let nsh_base::EmojiPickerEvent::Select(emoji, base, _, _) = e else { return };
            recent.update(|r| {
                r.retain(|b| b != base);
                r.insert(0, base.clone());
                r.truncate(RECENT);
            });
            if !reduce_motion() {
                jump.keyframes([Keyframe::new(1.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            cx.emit(EmojiPickerEvent::Select(emoji.to_string()));
        })
        .search_bar_style(|s| s.flex_row().items_center().gap(space::S2).h(touch_height(size::CONTROL_LARGE)).px(space::S3).border_b(stroke::BORDER).border_color(color::foreground))
        .search_style(|s| s.flex_1().font_family(text::INPUT.font).text_size(text::INPUT.size).text_color(color::foreground))
        .search_prefix(icon().glyph(IconGlyph::Search).size(Size::Small))
        .search_suffix(tone_key)
        .list_style(|s| s.h(space::S9 * 4.0).px(space::S2))
        .item_class(Some(SharedString::from(HOT)))
        .item_style(|s| s.flex_1().h(touch_height(size::CONTROL)).items_center().justify_center().rounded(radius::KEY).text_size(text::H2.size))
        .group_style(|s| s.px(space::S1).pt(space::S3).pb(space::S1).text_color(color::muted_foreground))
        .render_group(|g: &EmojiGroup| typeset(text(g.label.clone()), text::MICRO).uppercase())
        .empty(typeset(text(move || word(0).replace("{query}", &query.get())), text::BODY).p(space::S4).text_center().text_color(color::muted_foreground))
        .header(when(panel, tabs))
        .footer(when(panel, readout))
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden();
    view().w_full().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(picker)
}
