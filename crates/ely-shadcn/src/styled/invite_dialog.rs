//! 0278 InviteDialog: addresses that become tags as they are typed, a role for all of them, and a button that counts them.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, TextFieldVariant, button, dialog, segmented_control, tag, text_field,
    motion::animate,
    styled::{
        look::{card, named, says},
        text::{fill, typeset},
    },
    tokens::{color, motion, space, text},
};

/// The look of an [`InviteDialog`]; `dialog` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InviteDialogVariant {
    /// A dialog over the page while `open`.
    #[default]
    Dialog,
    /// The same form in place, on a card of its own.
    Inline,
}

/// The props of [`InviteDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InviteDialogProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// What those invited may do.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// Whether the dialog shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The words: the label and the placeholder of the field, up to three roles and their heading, which show with each other alone, send (`{n}`), cancel, what is wrong with an address that is none or is there already, and what screen readers call the button that removes one (`{email}`). A button without its word is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InviteDialogVariant>,
}

/// What an [`InviteDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InviteDialogEvent {
    /// The invites went out: the addresses joined by commas, and the role index.
    #[args(emails, role)]
    Send(String, u32),
    /// Cancel, Escape or a press on the page asked it to close.
    Cancel,
}

/// How small a tag is as it comes in.
const AWAY: f32 = 0.9;

/// Whether `email` reads as an address: one `@`, no comma, a name before it and a dotted domain after.
fn valid(email: &str) -> bool {
    let mut parts = email.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(name), Some(domain), None) => !name.is_empty() && !email.contains(|c: char| c.is_whitespace() || c == ',') && domain.split('.').count() > 1 && domain.split('.').all(|p| !p.is_empty()),
        _ => false,
    }
}

/// Return or a comma makes the address a tag; one that is no address, or is there already, stays in the field with what is wrong.
#[component]
pub fn InviteDialog(props: InviteDialogProps, cx: Scope<InviteDialogEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (emails, draft, problem, role) = (signal(Vec::<String>::new()), signal(String::new()), signal(None::<usize>), signal(0u32));
    let add = move |raw: String| {
        let email = raw.trim().trim_end_matches(',').to_string();
        if email.is_empty() {
            return;
        }
        if !valid(&email) {
            log::info!(target: "ely::invite", "refused address {email}");
            problem.set(Some(8));
            return;
        }
        if emails.with(|e| e.contains(&email)) {
            problem.set(Some(9));
            return;
        }
        emails.update(|e| e.push(email));
        draft.set(String::new());
    };
    let chip = move |one: ReadSignal<String>, _: ReadSignal<usize>| {
        let email = one.get_untracked();
        let pop = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&pop, 1.0, motion::BASE, motion::OUT);
        let gone = email.clone();
        view().bind_opacity(&pop).bind_transform(TransformKind::Scale, &pop.interpolate(&[0.0, 1.0], &[AWAY, 1.0])).child(
            tag()
                .label(SharedString::from(email))
                .remove(Prop::bind(move || SharedString::from(word(10).replace("{email}", "{label}"))))
                .on_remove(move || emails.update(|e| e.retain(|x| *x != gone))),
        )
    };
    let roles = move || (2..5).map(word).collect::<Vec<_>>();
    // The role in effect: one that lost its name gives way to the first with one, as the control shows.
    let given = move || std::iter::once(role.get()).chain(0..3).find(|at| says(&word(2 + *at as usize)));
    let asked = move || says(&word(5)) && given().is_some();
    let form = move || {
        view()
            .gap(space::S5)
            .child(when(move || props.body.with(|b| says(b)), move || typeset(text(props.body), text::BODY).text_color(color::muted_foreground)))
            .child(
                text_field()
                    .label(Prop::bind(move || if says(&word(0)) { word(0) } else { props.title.get() }))
                    .placeholder(Prop::bind(move || word(1)))
                    .value(Prop::bind(move || SharedString::from(draft.get())))
                    .hint(Prop::bind(move || problem.get().map(word).unwrap_or_default()))
                    .invalid(Prop::bind(move || problem.get().is_some()))
                    .variant(TextFieldVariant::Email)
                    .on_change(move |t: &String| {
                        problem.set(None);
                        if t.ends_with(',') {
                            add(t.clone());
                        } else {
                            draft.set(t.clone());
                        }
                    })
                    .on_submit(move |t: &String| add(t.clone())),
            )
            .child(when(move || emails.with(|e| !e.is_empty()), move || view().flex_row().flex_wrap().gap(space::S1_5).child(each(move || emails.get(), |e: &String| e.clone(), chip))))
            .child(when(
                asked,
                move || segmented_control().label(Prop::bind(move || word(5))).items(Prop::bind(roles)).value(Prop::bind(move || given().unwrap_or_default())).on_change(move |at: &u32| role.set(*at)),
            ))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .gap(space::S2)
                    .child(named(move || word(7), move || button().label(move || word(7)).variant(ButtonVariant::Outline).on_press(move || cx.emit(InviteDialogEvent::Cancel))))
                    .child(named(
                        move || word(6),
                        move || {
                            button().label(move || fill(&word(6), &[("n", &emails.with(Vec::len).to_string())])).disabled(Prop::bind(move || emails.with(Vec::is_empty))).on_press(move || {
                                let sent = emails.get_untracked().join(",");
                                emails.set(Vec::new());
                                cx.emit(InviteDialogEvent::Send(sent, untracked(given).filter(|_| untracked(asked)).unwrap_or_default()));
                            })
                        },
                    )),
            )
    };
    dynamic(move || {
        if props.variant.get() == InviteDialogVariant::Inline {
            card(view())
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.title)
                .w_full()
                .gap(space::S2)
                .p(space::S6)
                .child(typeset(text(props.title), text::TITLE).line_height(text::TITLE.size).role(AccessibilityRole::Header).text_color(color::card_foreground))
                .child(form())
                .into_element()
        } else {
            dialog().open(props.open).title(props.title).on_close(move || cx.emit(InviteDialogEvent::Cancel)).child(form()).into_element()
        }
    })
}
