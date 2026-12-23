//! 0278 InviteDialog: addresses typed into chips, a role for all of them, and a send key that counts them (reference image 2 CONFIRM ACTION panel, image 3 EMAIL ADDRESS field).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, DialogVariant, SegmentedControlVariant, Size, TextFieldVariant, button, dialog, segmented_control, tag, text_field,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The look of an [`InviteDialog`]; `dialog` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InviteDialogVariant {
    /// A modal panel over the page while `open`.
    #[default]
    Dialog,
    /// The same form in place, framed, always shown.
    Inline,
}

/// The props of [`InviteDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InviteDialogProps {
    /// The heading, shown upper case.
    pub title: Prop<SharedString>,
    /// What the invite grants.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// Shown while true; the dialog look only.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The words: the field label, its placeholder, three roles, the role heading, send (`{n}`), cancel, invalid, duplicate, remove (`{email}`).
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
    /// Cancel, Escape or the backdrop asked it to close.
    Cancel,
}

/// Whether `email` reads as an address: one `@`, a name before it and a dotted domain after.
fn valid(email: &str) -> bool {
    let mut parts = email.split('@');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(name), Some(domain), None) => !name.is_empty() && !email.contains(char::is_whitespace) && domain.split('.').count() > 1 && domain.split('.').all(|p| !p.is_empty()),
        _ => false,
    }
}

/// An invite dialog: return or a comma turns the address into a chip that pops in, a bad or repeated address shakes the field red, and the send key's count rolls as chips come and go.
#[component]
pub fn InviteDialog(props: InviteDialogProps, cx: Scope<InviteDialogEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (emails, draft, problem, role) = (signal(Vec::<String>::new()), signal(String::new()), signal(None::<usize>), signal(0u32));
    let roll = animated_value(0.0);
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
        roll.set(1.0);
        animate(&roll, 0.0, motion::BASE, motion::OUT);
    };
    let chip = move |address: ReadSignal<String>, _: ReadSignal<usize>| {
        let email = address.get_untracked();
        let pop = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&pop, 1.0, motion::BASE, motion::OUT);
        let gone = email.clone();
        let named = email.clone();
        view().bind_transform(TransformKind::Scale, &pop.interpolate(&[0.0, 0.7, 1.0], &[0.6, 1.1, 1.0])).child(
            tag()
                .label(SharedString::from(email))
                .remove(Prop::bind(move || SharedString::from(word(10).replace("{email}", &named))))
                .size(Size::Small)
                .on_remove(move || {
                    emails.update(|e| e.retain(|x| *x != gone));
                    roll.set(-1.0);
                    animate(&roll, 0.0, motion::BASE, motion::OUT);
                }),
        )
    };
    let form = move || {
        view()
            .gap(space::S4)
            .child(typeset(text(props.body), text::BODY).text_color(color::card_foreground))
            .child(
                text_field()
                    .label(Prop::bind(move || word(0)))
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
            .child(view().flex_row().flex_wrap().gap(space::S1).child(each(move || emails.get(), |e: &String| e.clone(), chip)))
            .child(
                segmented_control()
                    .label(Prop::bind(move || word(5)))
                    .items(Prop::bind(move || vec![word(2), word(3), word(4)]))
                    .value(Prop::bind(move || role.get()))
                    .variant(SegmentedControlVariant::Outline)
                    .size(Size::Small)
                    .on_change(move |at: &u32| role.set(*at)),
            )
            .child(
                view()
                    .flex_row()
                    .justify_end()
                    .gap(space::S2)
                    .pt(space::S3)
                    .border_t(stroke::HAIRLINE)
                    .border_color(color::border)
                    .child(button().label(Prop::bind(move || word(7))).variant(ButtonVariant::Quiet).on_press(move || cx.emit(InviteDialogEvent::Cancel)))
                    .child(
                        view().bind_transform(TransformKind::TranslateY, &roll.interpolate(&[-1.0, 0.0, 1.0], &[space::S1.0, 0.0, -space::S1.0])).child(
                            button()
                                .label(Prop::bind(move || SharedString::from(word(6).replace("{n}", &emails.with(Vec::len).to_string()))))
                                .variant(ButtonVariant::Accent)
                                .disabled(Prop::bind(move || emails.with(Vec::is_empty)))
                                .on_press(move || {
                                    let sent = emails.get_untracked().join(",");
                                    emails.set(Vec::new());
                                    cx.emit(InviteDialogEvent::Send(sent, role.get_untracked()));
                                }),
                        ),
                    ),
            )
    };
    dynamic(move || {
        if props.variant.get() == InviteDialogVariant::Inline {
            view()
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.title)
                .w_full()
                .gap(space::S3)
                .p(space::S4)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::card)
                .child(typeset(text(props.title), text::LABEL).uppercase().text_color(color::foreground))
                .child(form())
                .into_element()
        } else {
            dialog().open(props.open).title(props.title).variant(DialogVariant::Outline).size(Size::Default).on_close(move || cx.emit(InviteDialogEvent::Cancel)).child(form()).into_element()
        }
    })
}
