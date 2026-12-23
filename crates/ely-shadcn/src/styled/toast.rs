//! 0082 Toast: a short notice that slides in at the bottom of the screen, stacks with the others and goes by itself.

use std::time::Duration;

use nsh_base::ToastTransitionStatus;
use nsh_core::{TouchEvent, TouchPhase, TransformKind, prelude::*, time::now};

use crate::{
    Size,
    motion::{animate, duration, spring},
    styled::{
        alert::{AlertVariant, dismisser, severity_mark, words},
        button::button,
    },
    tokens::{color, motion, radius, shadow, space, stroke},
};

/// The look of a [`Toast`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToastVariant {
    /// The words alone.
    #[default]
    Default,
    /// Something to know: an information icon.
    Info,
    /// Something that worked: a check.
    Success,
    /// Something to look at soon: a warning triangle.
    Warning,
    /// Something that failed: an error icon.
    Destructive,
    /// Alias 0193 Snackbar: one line at the bottom center: the message in `title` and its action, without a dismiss button. Where it would cover a toast, the two share one stack.
    Snack,
}

/// The props of [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// Shown: the app sets it to raise the toast, which closes by itself after about five seconds.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title.
    pub title: Prop<SharedString>,
    /// The description under it; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The action button's label; empty shows no button.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the dismiss button; empty shows no button.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToastVariant>,
}

/// What a [`Toast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// The action button was pressed; the toast closes.
    Action,
    /// It closed: its time ran out, or a press, a swipe or Escape dismissed it. The app sets `open` to false.
    Close,
}

/// How long a toast stays while nothing holds it, in milliseconds.
const LIFE: f32 = motion::HOLD * 4.0;

/// The widest a toast and a snackbar get.
const WIDTH: f32 = space::S16.0 * 5.5;
const SNACK_WIDTH: f32 = space::S16.0 * 7.0;

/// How far below its place a toast comes in and goes.
const BELOW: f32 = space::S16.0;

/// The gap between the toasts of a fanned out stack, and how much of one shows over the next in a folded one.
const GAP: f32 = space::S3.0;

/// How much narrower each toast of a folded stack is than the one in front of it.
const NARROWER: f32 = 0.05;

/// The toasts of a folded stack that show.
const VISIBLE: usize = 3;

/// A toast on screen, as the others see it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layer {
    id: u32,
    snack: bool,
    height: f32,
    held: bool,
}

/// The toasts on screen, oldest first, the id of the next one, and whether a stack that toasts and snackbars share stands in the middle.
#[derive(Debug, Clone, Default)]
struct Shelf {
    layers: Vec<Layer>,
    next: u32,
    center: bool,
}

/// Where a toast stands: in the middle or at the right, among snackbars alone, how many are in front of it, how high they are together, how high the first one is, and whether the stack is fanned out.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Spot {
    center: bool,
    snacks: bool,
    behind: usize,
    over: f32,
    front: f32,
    fanned: bool,
}

impl Spot {
    /// Whether only its edge shows, over the one in front.
    fn tucked(&self) -> bool {
        self.behind > 0 && !self.fanned
    }
}

impl Shelf {
    /// Puts `layer` on the shelf or in place of its former self; the first one there decides where a shared stack stands.
    fn put(&mut self, layer: Layer) {
        let former = self.layers.iter().position(|l| l.id == layer.id);
        let arrives = former.is_none_or(|at| self.layers[at].snack != layer.snack);
        match former {
            Some(at) => self.layers[at] = layer,
            None => self.layers.push(layer),
        }
        if arrives && self.layers.len() == 1 {
            self.center = layer.snack;
        }
    }

    /// Where toast `id` stands among its kind, or among all of them while they share one stack.
    fn spot(&self, id: u32, shared: bool) -> Option<Spot> {
        let own = self.layers.iter().find(|l| l.id == id)?;
        let stack: Vec<&Layer> = self.layers.iter().filter(|l| shared || l.snack == own.snack).collect();
        let newer = stack.iter().filter(|l| l.id > id);
        Some(Spot {
            center: if shared { self.center } else { own.snack },
            snacks: stack.iter().all(|l| l.snack),
            behind: newer.clone().count(),
            over: newer.map(|l| l.height + GAP).sum(),
            front: stack.last().map_or(0.0, |l| l.height),
            fanned: stack.iter().any(|l| l.held),
        })
    }
}

/// Whether the screen is too narrow for a snackbar in the middle beside a toast at the right.
fn shared() -> bool {
    let room = window().width - safe_area().left - safe_area().right - space::S4 * 2.0;
    room.0 / 2.0 < SNACK_WIDTH / 2.0 + GAP + WIDTH
}

/// A notice read out as it shows; a pointer, a finger or the keyboard focus on a stack fans it out and stops its clocks, a swipe to the right sends a toast away.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let snack = move || props.variant.get() == ToastVariant::Snack;
    let compact = || horizontal_size_class() == SizeClass::Compact;
    let (shelf, own) = (global::<Shelf>(), Owner::current());
    let (id, leaving, again) = (signal(None::<u32>), signal(false), stored(false));
    let left = stored(LIFE);
    let (height, pointed, focused, folded) = (signal(0.0), signal(false), signal(false), signal(false));
    let area = element_ref();
    area.on_focus_in(move || focused.set(true));
    area.on_focus_out(move || focused.set(false));
    let (sunk, seen) = (animated_value(1.0), animated_value(0.0));
    let (lift, stretch, legible) = (animated_value(0.0), animated_value(1.0), animated_value(1.0));
    let raise = move || {
        let this = shelf.with_untracked(|s| s.next);
        shelf.update(|s| s.next += 1);
        left.replace(LIFE);
        lift.set(0.0);
        stretch.set(1.0);
        legible.set(1.0);
        pointed.set(false);
        focused.set(false);
        leaving.set(false);
        id.set(Some(this));
        spring(&sunk, 0.0, motion::GENTLE);
    };
    let go = move |sinks: bool, report: bool| {
        if id.get_untracked().is_none() || leaving.get_untracked() {
            return;
        }
        let gone = move || {
            let again = again.replace(false);
            if report && !again {
                cx.emit(ToastEvent::Close);
            }
            sunk.set(1.0);
            id.set(None);
            if again {
                raise();
            }
        };
        // Under the toast itself: the clock that sends it away ends as it leaves.
        own.run(|| set_timeout(Duration::from_millis(duration(motion::BASE)() as u64), gone));
        leaving.set(true);
        if sinks {
            animate(&sunk, 1.0, motion::BASE, motion::IN);
        }
        animate(&seen, 0.0, motion::BASE, motion::IN);
    };
    effect(move || {
        let open = props.open.get();
        untracked(|| match (open, id.get().is_some()) {
            (true, false) => raise(),
            // Raised again before it was gone.
            (true, true) => _ = again.replace(true),
            (false, _) => {
                again.replace(false);
                go(true, false);
            }
        });
    });
    let place = computed(move || id.get().filter(|_| !leaving.get()));
    effect(move || {
        let Some(this) = place.get() else { return };
        cleanup(move || {
            // Nothing is left to make room once the app itself goes.
            if let Some(shelf) = try_global::<Shelf>() {
                shelf.update(|s| s.layers.retain(|l| l.id != this));
            }
        });
    });
    effect(move || {
        let Some(this) = place.get() else { return };
        let layer = Layer { id: this, snack: snack(), height: height.get(), held: pointed.get() || focused.get() };
        shelf.update(|s| s.put(layer));
    });
    let spot = computed(move || place.get().and_then(|this| shelf.with(|s| s.spot(this, shared()))));
    // Where it stands, or stood last while it goes.
    let stood = signal(Spot::default());
    effect(move || {
        let Some(spot) = spot.get() else { return };
        stood.set(spot);
        // One too many to show stands right behind the last that does.
        let depth = if spot.fanned { 0 } else { spot.behind.min(VISIBLE - 1) };
        spring(&lift, if spot.fanned { -spot.over } else { -GAP * depth as f32 }, motion::GENTLE);
        spring(&stretch, 1.0 - NARROWER * depth as f32, motion::GENTLE);
        animate(&seen, if spot.fanned || spot.behind < VISIBLE { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
        animate(&legible, if spot.tucked() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT);
    });
    let tucked = computed(move || stood.with(Spot::tucked));
    effect(move || {
        if !tucked.get() {
            folded.set(false);
            return;
        }
        let fade = set_timeout(Duration::from_millis(duration(motion::BASE)() as u64), move || folded.set(true));
        cleanup(move || fade.cancel());
    });
    let ticking = computed(move || spot.get().is_some_and(|s| !s.fanned));
    effect(move || {
        if !ticking.get() {
            return;
        }
        let from = now();
        let clock = set_timeout(Duration::from_millis(left.get() as u64), move || go(true, true));
        cleanup(move || {
            clock.cancel();
            left.try_with(|left| *left = (*left - now().saturating_duration_since(from).as_secs_f32() * 1000.0).max(0.0));
        });
    });
    let severity = move || match props.variant.get() {
        ToastVariant::Default | ToastVariant::Snack => None,
        ToastVariant::Info => Some(AlertVariant::Info),
        ToastVariant::Success => Some(AlertVariant::Success),
        ToastVariant::Warning => Some(AlertVariant::Warning),
        ToastVariant::Destructive => Some(AlertVariant::Destructive),
    };
    let content = move || {
        view()
            .flex_row()
            .items_start()
            .gap(space::S3)
            .flex_shrink(0.0)
            .px(space::S4)
            .py(space::S1_5)
            .bind_opacity(&legible)
            // Faded out, it also leaves the pointer, the keyboard and screen readers.
            .style_when(folded, |s| s.invisible())
            .on_layout(move |frame: &Bounds<Points>| height.set((frame.size.height + stroke::BORDER * 2.0).0))
            .child(dynamic(move || severity().is_some().then(|| severity_mark(move || severity().unwrap_or_default()))))
            .child(words(props.title, props.body).flex_shrink(1.0).style_when(move || compact() || !stood.get().snacks, |s| s.flex_1()))
            .child(dynamic(move || {
                (!props.action.with(|a| a.trim().is_empty())).then(|| {
                    let last = snack() || props.dismiss.with(|d| d.trim().is_empty());
                    // On its own it stands as far from the end as from the top; beside the dismiss button touches need the gap.
                    button().label(props.action).size(Size::Small).mr(if last { -space::S2 } else { -space::S1 }).on_press(move || {
                        cx.emit(ToastEvent::Action);
                        go(true, true);
                    })
                })
            }))
            .child(dynamic(move || (!snack()).then(|| dismisser(props.dismiss, move || go(true, true)))))
    };
    let surface = move || {
        nsh_base::toast()
            .transition_status(move || if leaving.get() { ToastTransitionStatus::Ending } else { ToastTransitionStatus::Present })
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.title.get(), props.body.get()).trim().to_string())))
            // The swipe has moved it off already.
            .on_dismiss_request(move || go(false, true))
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::popover)
            .text_color(color::popover_foreground)
            .shadow(shadow::LG)
            // A toast behind another is as high as the one in front, so that only its empty edge shows.
            .style_with(move |s| if tucked.get() { s.h(px(stood.get().front)).overflow_hidden() } else { s })
            .child(content())
    };
    let layer = move || {
        overlay()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .bottom(space::S0)
            .pl_safe_area_plus(space::S4)
            .pr_safe_area_plus(space::S4)
            .pb_safe_area_plus(space::S4)
            .style_with(move |s| if stood.get().center { s.items_center() } else { s.items_end() })
            .pointer_events(PointerEvents::BoxNone)
            .escape_only(true)
            .closing(leaving)
            .on_cancel(move || go(true, true))
            .child(
                view()
                    .element_ref(&area)
                    .accessibility_elements_hidden(folded)
                    .style_with(move |s| match stood.get() {
                        _ if compact() => s.w_full(),
                        spot if spot.snacks => s.max_w(px(SNACK_WIDTH)),
                        _ => s.w(px(WIDTH)),
                    })
                    // The gap over it belongs to it, so that a pointer moves up the stack without leaving it.
                    .pt(px(GAP))
                    .bind_opacity(&seen)
                    .bind_transform(TransformKind::TranslateY, &lift.add(&sunk.mul(BELOW)))
                    .bind_transform(TransformKind::ScaleX, &stretch)
                    .on_mouse_enter(move |_: &MouseEvent| pointed.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| pointed.set(false))
                    .on_touch(move |e: &TouchEvent| match e.phase {
                        TouchPhase::Start => pointed.set(true),
                        TouchPhase::End | TouchPhase::Cancel => pointed.set(false),
                        TouchPhase::Move => {}
                    })
                    .child(surface()),
            )
    };
    let shown = computed(move || id.get().is_some());
    dynamic(move || shown.get().then(layer))
}
