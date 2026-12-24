//! 0289 Inspector: the settings of what is selected, in sections that fold, each a named field edited in place.

use nsh_core::prelude::*;

use crate::{
    IconGlyph, IconVariant, Size,
    adaptive::touch_height,
    icon,
    motion::state_transition,
    styled::{
        data_table::{TITLE, frame, ringed_inside},
        editable_table::cell_field,
        look::{appear, named, raised, says, told, turn},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of an [`Inspector`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InspectorVariant {
    /// A bordered panel.
    #[default]
    Panel,
    /// The sections alone, for a sidebar.
    Flush,
}

/// The props of [`Inspector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InspectorProps {
    /// What screen readers call the inspector.
    pub label: Prop<SharedString>,
    /// The section names.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many fields each section holds, in order.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The field names, those of the first section first.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The field values; the inspector keeps edits until the app sets others.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Shown while nothing is selected: while there are no fields.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InspectorVariant>,
}

/// What an [`Inspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InspectorEvent {
    /// A field was edited: its index and its new value.
    #[args(index, value)]
    Change(u32, SharedString),
}

/// The narrowest a field gets; as many stand side by side as fit.
const FIELD: f32 = space::S16.0 * 2.0;

/// The least height with nothing selected.
const EMPTY: Points = px(space::S16.0 * 2.5);

/// Sections under buttons that fold them, their chevrons turning; Return or leaving a field keeps it, Escape puts it back.
#[component]
pub fn Inspector(props: InspectorProps, cx: Scope<InspectorEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == InspectorVariant::Panel;
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let shown = told(props.fields);
    let field = move |i: usize| {
        let name = move || props.fields.with(|f| f.get(i).cloned().unwrap_or_default());
        let value = move || values.with(|v| v.get(i).cloned().unwrap_or_default());
        let keep = move |next: String| {
            let next = SharedString::from(next);
            values.update(|v| {
                if v.len() <= i {
                    v.resize(i + 1, SharedString::default());
                }
                v[i] = next.clone();
            });
            cx.emit(InspectorEvent::Change(i as u32, next));
            true
        };
        view()
            .gap(space::S1_5)
            .child(typeset(text(name).number_of_lines(1), TITLE).text_color(color::muted_foreground))
            .child(cell_field(value, name, keep, |i| i).border_color(color::input).bg(raised))
    };
    let section = move |g: usize| {
        let open = signal(true);
        let heading = move || props.sections.with(|s| s.get(g).cloned().unwrap_or_default());
        let range = computed(move || {
            let most = props.fields.with(Vec::len);
            let until = |sections: usize| props.counts.with(|c| c.iter().take(sections).fold(0_usize, |sum, n| sum.saturating_add(*n as usize))).min(most);
            (until(g), until(g + 1))
        });
        let button = move || state_transition(nsh_base::button()
            .accessibility_label(move || Some(heading()))
            .expanded(move || Some(open.get()))
            .on_press(move || open.update(|o| *o = !*o))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S4)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed_inside)
            .child(typeset(text(heading).number_of_lines(1), text::LABEL).flex_1().role(AccessibilityRole::Header).text_color(color::foreground))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small))));
        let fields = move || {
            let tracks = SharedString::from(format!("repeat(auto-fill, minmax({FIELD}px, 1fr))"));
            appear(view()).origin_top().px(space::S4).pt(space::S1).pb(space::S4).child(view().grid().grid_template_columns(tracks).gap(space::S3).child(dynamic(move || {
                let (start, end) = range.get();
                shown.get().into_iter().filter(|i| (start..end).contains(i)).map(field).collect::<Vec<_>>()
            })))
        };
        view()
            .border_t(if g == 0 { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .child(named(heading, button))
            // Without a name to fold them under, the fields stay.
            .child(when(move || open.get() || !says(&heading()), fields))
    };
    let count = computed(move || props.sections.with(Vec::len));
    let nothing = computed(move || shown.with(Vec::is_empty));
    frame(view())
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .style_when(move || !panel(), |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
        .child(dynamic(move || {
            if nothing.get() {
                return vec![view().min_h(EMPTY).items_center().justify_center().p(space::S6).child(named(move || props.empty.get(), move || typeset(text(props.empty), text::BODY).text_center().text_color(color::muted_foreground)))];
            }
            (0..count.get()).map(section).collect()
        }))
}
