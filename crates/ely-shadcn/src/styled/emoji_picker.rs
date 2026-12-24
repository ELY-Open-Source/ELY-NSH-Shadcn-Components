//! 0259 EmojiPicker: Unicode's emoji in a grid to search, with a tab for each group, the recent picks first and a skin tone button.

use nsh_base::{EmojiEntry, EmojiGroup, EmojiGroupId, EmojiGroupLabels, EmojiPickerApi, EmojiSkinTone};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        look::{heading, named, ringed, says},
        rich_text_editor::outline,
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, motion, radius, size, space, stroke, text},
};

/// The look of an [`EmojiPicker`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EmojiPickerVariant {
    /// A tab for each group over the grid, the highlighted emoji's name under it.
    #[default]
    Panel,
    /// The search field and the grid alone.
    Compact,
}

/// The props of [`EmojiPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EmojiPickerProps {
    /// The heading above the picker; screen readers name the picker by it.
    pub label: Prop<SharedString>,
    /// Shown in the empty search field.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The names of the ten groups: recent, smileys, people, nature, food, travel, activities, objects, symbols, flags.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The words, in order: the line while nothing matches with `{query}`, the skin tone button, and what stands under the grid while no emoji is highlighted.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EmojiPickerVariant>,
    /// The emoji in a row: 8, 6 or 10, fewer where there is no room for them.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EmojiPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmojiPickerEvent {
    /// An emoji was chosen: the emoji to insert, in the skin tone.
    #[args(emoji)]
    Select(String),
}

/// A group's sign on its tab.
#[derive(Debug, Clone, Copy)]
enum Sign {
    Glyph(IconGlyph),
    Outline(&'static str),
}

/// The groups in the order of `groups`, each with its sign.
const GROUPS: [(EmojiGroupId, Sign); 10] = [
    (EmojiGroupId::Recent, Sign::Glyph(IconGlyph::Clock)),
    (EmojiGroupId::SmileysEmotion, Sign::Glyph(IconGlyph::Smile)),
    (EmojiGroupId::PeopleBody, Sign::Glyph(IconGlyph::User)),
    (EmojiGroupId::AnimalsNature, Sign::Outline("M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.48 19 2c1 2 2 4.18 2 8 0 5.5-4.78 10-10 10ZM2 21c0-3 1.85-5.36 5.08-6C9.5 14.52 12 13 13 12")),
    (EmojiGroupId::FoodDrink, Sign::Outline("M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2M7 2v20M21 15V2a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2h3Zm0 0v7")),
    (EmojiGroupId::TravelPlaces, Sign::Outline("M17.8 19.2 16 11l3.5-3.5C21 6 21.5 4 21 3c-1-.5-3 0-4.5 1.5L13 8 4.8 6.2c-.5-.1-.9.1-1.1.5l-.3.5c-.2.5-.1 1 .3 1.3L9 12l-2 3H4l-1 1 3 2 2 3 1-1v-3l3-2 3.5 5.3c.3.4.8.5 1.3.3l.5-.2c.4-.3.6-.7.5-1.2z")),
    (EmojiGroupId::Activities, Sign::Outline("M6 9H4.5a2.5 2.5 0 0 1 0-5H6M18 9h1.5a2.5 2.5 0 0 0 0-5H18M4 22h16M10 14.66V17c0 .55-.47.98-.97 1.21C7.85 18.75 7 20.24 7 22M14 14.66V17c0 .55.47.98.97 1.21C16.15 18.75 17 20.24 17 22M18 2H6v7a6 6 0 0 0 12 0V2Z")),
    (EmojiGroupId::Objects, Sign::Outline("M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5M9 18h6M10 22h4")),
    (EmojiGroupId::Symbols, Sign::Outline("M4 9h16M4 15h16M10 3 8 21M16 3l-2 18")),
    (EmojiGroupId::Flags, Sign::Outline("M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1zM4 22v-7")),
];

/// The skin tones in the order the button goes through them, each with the hand that shows it.
const TONES: [(EmojiSkinTone, &str); 6] = [
    (EmojiSkinTone::None, "\u{270B}"),
    (EmojiSkinTone::Light, "\u{270B}\u{1F3FB}"),
    (EmojiSkinTone::MediumLight, "\u{270B}\u{1F3FC}"),
    (EmojiSkinTone::Medium, "\u{270B}\u{1F3FD}"),
    (EmojiSkinTone::MediumDark, "\u{270B}\u{1F3FE}"),
    (EmojiSkinTone::Dark, "\u{270B}\u{1F3FF}"),
];

/// The newest Emoji version current systems draw; later emoji would stand as blanks.
const NEWEST: &str = "16.0";

/// The recent picks kept.
const RECENT: usize = 16;

/// How large the emoji under the grid is for a moment as it is chosen.
const CHOSEN: f32 = 1.3;

/// The rows of emoji in view, the last one cut to show that more follow.
const ROWS: f32 = 4.5;

/// The framework's emoji. Its web runtime asks the page for them, and an app's package has them only when its TSX uses NSH's own picker.
#[cfg(any(target_arch = "wasm32", test))]
const EMOJI: &str = include_str!("../../assets/emoji/emoji.tsv");

/// The emoji in a row at `size`.
fn columns(size: Size) -> f32 {
    match size {
        Size::Small => 6.0,
        Size::Default => 8.0,
        Size::Large => 10.0,
    }
}

/// `words` with its first letter raised.
fn sentence(words: &str) -> String {
    let mut words = words.to_string();
    if let Some(first) = words.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    words
}

/// A tab scrolls to its group; the arrow keys walk the grid and Return chooses the highlighted emoji.
#[component]
pub fn EmojiPicker(props: EmojiPickerProps, cx: Scope<EmojiPickerEvent>) -> impl IntoElement {
    #[cfg(target_arch = "wasm32")]
    {
        static GIVEN: std::sync::Once = std::sync::Once::new();
        GIVEN.call_once(|| nsh_core::runtime_data::deliver("emoji", Some(EMOJI.into())));
    }
    let panel = move || props.variant.get() == EmojiPickerVariant::Panel;
    let name = move |at: usize| props.groups.with(|g| g.get(at).filter(|w| says(w)).cloned());
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let target = component_ref::<nsh_base::EmojiPicker>();
    let (recent, tone, query) = (signal(Vec::<SharedString>::new()), signal(0_usize), signal(SharedString::default()));
    let (group, highlighted, room) = (signal(EmojiGroupId::SmileysEmotion), signal(None::<EmojiEntry>), signal(0.0_f32));
    let cell = move || touch_height(size::CONTROL).0;
    let rim = (space::S2.0 + stroke::BORDER.0) * 2.0;
    let across = computed(move || {
        let wanted = columns(props.size.get());
        if room.get() > 0.0 { ((room.get() - rim) / cell()).floor().clamp(1.0, wanted) } else { wanted }
    });
    let shown = computed(move || GROUPS.iter().map(|g| g.0).filter(|id| *id != EmojiGroupId::Recent || recent.with(|r| !r.is_empty())).collect::<Vec<_>>());
    let titled = computed(move || shown.with(|s| s.iter().copied().filter(|id| GROUPS.iter().position(|g| g.0 == *id).and_then(name).is_some()).collect::<Vec<_>>()));
    let names = move || {
        let mut l = EmojiGroupLabels::default();
        (l.recent, l.smileys_emotion, l.people_body, l.animals_nature, l.food_drink) = (name(0), name(1), name(2), name(3), name(4));
        (l.travel_places, l.activities, l.objects, l.symbols, l.flags) = (name(5), name(6), name(7), name(8), name(9));
        l
    };
    let tab = move |id: ReadSignal<EmojiGroupId>, _: ReadSignal<usize>| {
        let id = id.get_untracked();
        let at = GROUPS.iter().position(|g| g.0 == id).unwrap_or_default();
        let on = move || group.get() == id;
        let line = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || spring(&line, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let sign = match GROUPS[at].1 {
            Sign::Glyph(glyph) => icon().glyph(glyph).size(Size::Small).into_element(),
            Sign::Outline(path) => outline(path).into_element(),
        };
        state_transition(nsh_base::tab())
            .selected(on)
            .accessibility_label(move || name(at))
            .on_press(move || match target.api::<EmojiPickerApi>() {
                Some(api) => api.scroll_to_group(id, Some(!reduce_motion())),
                None => log::error!(target: "ely::emoji", "a tab was pressed before the grid mounted"),
            })
            .relative()
            .flex_1()
            .min_w(touch_min())
            .h(touch_height(size::CONTROL))
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(sign)
            .child(view().absolute().left(space::S1).right(space::S1).bottom(-stroke::BORDER * 2.0).h(stroke::LINE).bg(color::foreground).bind_transform(TransformKind::ScaleX, &line))
    };
    let tabs = move || {
        let list = nsh_base::tabs().accessibility_label(move || Some(props.label.get())).flex_row().min_w(relative(1.0)).px(space::S1).child(each(move || titled.get(), |id: &EmojiGroupId| *id, tab));
        view().border_b(stroke::BORDER).border_color(color::border).child(scroll().horizontal().child(list))
    };
    let tones = move || face(nsh_base::button(), || ButtonVariant::Ghost)
        .accessibility_label(move || Some(word(1)))
        .on_press(move || tone.update(|t| *t = (*t + 1) % TONES.len()))
        .size(touch_height(size::CONTROL_SMALL))
        .items_center()
        .justify_center()
        .child(typeset(text(move || TONES[tone.get()].1), text::TITLE));
    let jump = animated_value(1.0);
    let readout = move || {
        let called = move || highlighted.with(|e| e.as_ref().map(|e| SharedString::from(sentence(&e.label)))).unwrap_or_else(|| word(2));
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::CONTROL_LARGE)
            .px(space::S3)
            .border_t(stroke::BORDER)
            .border_color(color::border)
            .child(when(
                move || highlighted.with(Option::is_some),
                move || typeset(text(move || highlighted.with(|e| e.as_ref().map(|e| e.emoji.clone()).unwrap_or_default())), text::H2).bind_transform(TransformKind::Scale, &jump),
            ))
            .child(named(called, move || {
                typeset(text(called).number_of_lines(1), text::BODY)
                    .flex_1()
                    .text_color(move || if highlighted.with(Option::is_some) { color::popover_foreground() } else { color::muted_foreground() })
            }))
    };
    let entry = text::INPUT;
    let picker = nsh_base::emoji_picker()
        .component_ref(&target)
        .query(move || Some(query.get()))
        .skin_tone(move || TONES[tone.get()].0)
        .columns(move || across.get() as u32)
        .groups(move || Some(shown.get()))
        .recent(recent)
        .emoji_version(Some(SharedString::from(NEWEST)))
        .group_labels(names)
        .placeholder(move || Some(props.placeholder.get()))
        .accessibility_label(move || Some(props.label.get()))
        .on_query_change(move |q: &SharedString| query.set(q.clone()))
        .on_group_change(move |g: &EmojiGroupId| group.set(*g))
        .on_highlight_change(move |e: &Option<EmojiEntry>| highlighted.set(e.clone()))
        .on_select(move |e: &nsh_base::EmojiPickerEvent| {
            let nsh_base::EmojiPickerEvent::Select(emoji, base, _, _) = e else { return };
            recent.update(|r| {
                r.retain(|b| b != base);
                r.insert(0, base.clone());
                r.truncate(RECENT);
            });
            jump.set(if reduce_motion() { 1.0 } else { CHOSEN });
            spring(&jump, 1.0, motion::SNAP);
            cx.emit(EmojiPickerEvent::Select(emoji.to_string()));
        })
        .search_bar_style(|s| s.flex_row().items_center().gap(space::S2).h(touch_height(size::CONTROL_LARGE)).pl(space::S3).pr(space::S1).border_b(stroke::BORDER).border_color(color::border))
        .search_style(move |s| s.flex_1().h_full().font_family(entry.font).text_size(entry.size).text_color(color::popover_foreground))
        .search_prefix(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
        .search_suffix(named(move || word(1), tones))
        .list_style(move |s| s.h(px(cell() * ROWS) + space::S6).px(space::S2))
        .item_class(Some(SharedString::from("focus:bg-accent hover:bg-accent")))
        .item_style(move |s| s.flex_1().h(px(cell())).items_center().justify_center().rounded(radius::MD).text_size(text::H2.size))
        .group_style(heading)
        .render_group(|g: &EmojiGroup| {
            let title = g.label.clone();
            let shown = title.clone();
            named(move || title.clone(), move || typeset(text(shown.clone()), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }))
        })
        .empty(named(move || word(0), move || typeset(text(move || word(0).replace("{query}", &query.get())), text::BODY).p(space::S6).text_center().text_color(color::muted_foreground)))
        .header(when(move || panel() && !titled.with(Vec::is_empty), tabs))
        .footer(when(panel, readout))
        .w(move || px(across.get() * cell() + rim))
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::popover)
        .text_color(color::popover_foreground)
        .overflow_hidden();
    view()
        .w_full()
        .items_start()
        .gap(space::S2)
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .child(caption(text(props.label).number_of_lines(1)))
        .child(picker)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_web_has_the_emoji_of_the_framework() {
        assert_eq!(EMOJI, nsh_base::EMOJI_DATA);
    }
}
