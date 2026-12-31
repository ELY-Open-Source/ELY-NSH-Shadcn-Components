//! What every component is held to as it starts: names, the keyboard, room for a finger and for words; each rule with a view it must find.

use nsh_core::{AccessibilityRole, ApproxTextEngine, AttributedText, EdgeInsets, EventKind, MountItem, NodeId, Size, TextEngine, TextSpan, ViewKind, animation::AnimationProp, platform::Os, prelude::*};
use nsh_testing::Headless;

use crate::{SCREEN, Seen, start};

/// Role, label and reach of the views with a hit slop and of all that take presses, where a touch reaches less than `TOUCH_MIN` of them and of any view inside them.
pub(crate) fn short_targets(items: &[MountItem]) -> Vec<(String, Size<Points>)> {
    let mut ids: Vec<NodeId> = items.iter().filter_map(|item| match item {
        MountItem::ViewProps { id, .. } | MountItem::Events { id, .. } => Some(*id),
        _ => None,
    }).collect();
    ids.sort_unstable();
    ids.dedup();
    let accessibility = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.accessibility.clone()),
        _ => None,
    });
    // A slider's thumb also moves by a touch on the track around it.
    let held = |id: NodeId| match accessibility(id) {
        Some(a) if adjusts(a.role) => std::iter::successors(parent_of(items, id), |&up| parent_of(items, up)).find(|&up| listens(items, up, EventKind::Touch)).unwrap_or(id),
        _ => id,
    };
    let min = ely_nsh_shadcn::tokens::size::TOUCH_MIN;
    // The fold buttons NSH's editor draws in its scrolled gutter, beside the field of many lines it types into, are for the pointer alone.
    let folds = |id: NodeId| {
        let own = items.iter().rev().find_map(|item| match item {
            MountItem::ViewProps { id: of, props } if *of == id => Some(props.focusable == Some(false) && props.accessibility.role == AccessibilityRole::None && props.accessibility.label.is_none()),
            _ => None,
        });
        let scroller = |up: &NodeId| items.iter().any(|item| matches!(item, MountItem::ScrollConfig { id: of, .. } if of == up));
        let written = |up: NodeId| items.iter().any(|item| matches!(item, MountItem::Input { id: of, config } if config.multiline && parent_of(items, *of) == Some(up)));
        own == Some(true) && std::iter::successors(parent_of(items, id), |&up| parent_of(items, up)).find(scroller).and_then(|up| parent_of(items, up)).is_some_and(written)
    };
    ids.into_iter()
        .filter(|&id| (listens(items, id, EventKind::Press) || slop_of(items, id) != EdgeInsets::default()) && attached(items, id) && !folds(id))
        .filter(|&id| frame_of(items, id).is_some_and(|f| f.size.width > px(0.0) && f.size.height > px(0.0)))
        .map(|id| (id, reach(items, held(id))))
        .filter(|(_, size)| size.width > px(0.0) && size.height > px(0.0))
        .filter(|(_, size)| size.width < min - px(0.01) || size.height < min - px(0.01))
        .filter(|&(id, _)| !inside(items, id).into_iter().any(|d| attached(items, d) && frame_of(items, d).is_some() && reach(items, d).width >= min - px(0.01) && reach(items, d).height >= min - px(0.01)))
        .map(|(id, size)| (accessibility(id).map(|a| format!("{:?} {:?}", a.role, a.label)).unwrap_or_default(), size))
        .collect()
}

/// Whether a screen reader steps `role`; a resize handle is a splitter since NSH 0.12.
fn adjusts(role: AccessibilityRole) -> bool {
    matches!(role, AccessibilityRole::Adjustable | AccessibilityRole::Splitter)
}

/// The adjustable views a screen reader cannot read the value of, reads nothing for or cannot step.
pub(crate) fn stuck_adjustables(items: &[MountItem]) -> Vec<String> {
    let mut last = std::collections::BTreeMap::new();
    for item in items {
        if let MountItem::ViewProps { id, props } = item {
            last.insert(*id, props.accessibility.clone());
        }
    }
    last.into_values().filter(|a| adjusts(a.role) && (a.actions.is_empty() || a.value.as_ref().is_none_or(|v| v.text.as_ref().is_some_and(|t| t.trim().is_empty())))).map(|a| format!("{:?}", a.label)).collect()
}

/// Whether view `id` listens to `kind`.
pub(crate) fn listens(items: &[MountItem], id: NodeId, kind: EventKind) -> bool {
    items.iter().rev().find_map(|item| match item {
        MountItem::Events { id: of, events } if *of == id => Some(events.contains(kind)),
        _ => None,
    }).unwrap_or_default()
}

/// The view around view `id`.
pub(crate) fn parent_of(items: &[MountItem], id: NodeId) -> Option<NodeId> {
    items.iter().rev().find_map(|item| match item {
        MountItem::Insert { parent, child, .. } if *child == id => Some(*parent),
        _ => None,
    })
}

/// Views reaching over `S2` past the screen's left or right edge, a scroller or clipper standing for its content, a canvas only with its view, one a bound transform places (layout leaves transforms aside) left out with its content.
pub(crate) fn past_edges(app: &Headless, items: &[MountItem]) -> Vec<String> {
    past_width(app, items, SCREEN.width)
}

/// [`past_edges`] for content `wide` at the left of the screen, without the bar over the keyboard, which keeps to the screen.
pub(crate) fn past_width(app: &Headless, items: &[MountItem], wide: Points) -> Vec<String> {
    let slack = ely_nsh_shadcn::tokens::space::S2.0;
    let (mut held, mut over, mut moved) = (std::collections::HashSet::new(), std::collections::HashSet::new(), std::collections::HashSet::new());
    for item in items {
        if let MountItem::AnimationBindings { id, bindings } = item {
            if bindings.iter().any(|(prop, _)| matches!(prop, AnimationProp::Transform(_))) {
                moved.insert(*id);
            } else {
                moved.remove(id);
            }
        }
    }
    let mut past = vec![];
    for node in app.screen().layout_nodes() {
        if held.contains(&node.parent) || moved.contains(&node.id) {
            held.insert(node.id);
            continue;
        }
        if node.kind == ViewKind::InputAccessory && wide < SCREEN.width {
            held.insert(node.id);
            continue;
        }
        if node.scroll.is_some() || node.clips {
            held.insert(node.id);
        }
        let beyond = !node.hidden && (node.bounds.origin.x.0 < -slack || node.bounds.origin.x.0 + node.bounds.size.width.0 > wide.0 + slack);
        if beyond && (node.kind != ViewKind::Canvas || over.contains(&node.parent)) {
            over.insert(node.id);
            past.push(format!("{:?} {:?} {:?}", node.kind, node.text.map(|t| t.text.text.clone()), node.bounds));
        }
    }
    past
}

/// The words on screen wider than the box their text was laid out in: cut to an ellipsis or broken across lines.
pub(crate) fn broken_words(app: &Headless) -> Vec<String> {
    let mut broken = vec![];
    for node in app.screen().layout_nodes().into_iter().filter(|n| !n.hidden) {
        let Some(laid) = node.text else { continue };
        let Some(span) = laid.text.spans.first() else { continue };
        for word in laid.text.text.split_whitespace() {
            let one = AttributedText { text: word.to_owned(), spans: vec![TextSpan { start: 0, end: word.encode_utf16().count() as u32, style: span.style.clone() }], ..AttributedText::default() };
            let need = ApproxTextEngine.measure(&ApproxTextEngine.prepare(&one), None).width;
            if need.0 > laid.content.size.width.0 + 0.5 {
                broken.push(format!("{word:?} needs {} in {}", need.0, laid.content.size.width.0));
            }
        }
    }
    broken
}

/// The width of a narrow column.
pub(crate) const COLUMN: Points = Points(160.0);

/// More words than a [`COLUMN`] holds on a line.
pub(crate) const LONG_LABEL: &str = "An unusually long line of words that never fits";

/// The texts shown past the right edge of a column `wide` at the left of the screen.
pub(crate) fn past(app: &Headless, wide: Points) -> Vec<String> {
    let nodes = app.screen().layout_nodes().into_iter().filter(|n| !n.hidden);
    let past = nodes.filter(|n| n.bounds.origin.x + n.bounds.size.width > wide + px(0.5));
    past.filter_map(|n| n.text.map(|t| format!("{:?} in {:?}", t.text.text, n.bounds))).collect()
}

/// [`past`] a [`COLUMN`].
pub(crate) fn past_column(app: &Headless) -> Vec<String> {
    past(app, COLUMN)
}

/// How many texts on screen say nothing yet take a line.
pub(crate) fn blanks(app: &Headless) -> usize {
    app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text.trim().is_empty())).count()
}

/// The shown controls without a role or a name, and those the keyboard focus does not stop at itself; a view that takes presses for the pointer alone says so with `focusable(false)`.
pub(crate) fn lacking(app: &Headless, items: &[MountItem]) -> (Vec<String>, Vec<NodeId>) {
    let nodes = app.screen().layout_nodes();
    let node = |id: NodeId| nodes.iter().find(|n| n.id == id);
    let props = |id: NodeId| props_of(items, id);
    let around = |id: NodeId| std::iter::successors(node(id).map(|n| n.parent), |of| node(*of).map(|n| n.parent));
    let worded = |id: NodeId| node(id).and_then(|n| n.text.as_ref()).is_some_and(|t| !t.text.text.trim().is_empty());
    // A view that sent no props has neither a role nor a name.
    let plain = Box::<nsh_core::ViewProps>::default();
    let (mut closed, mut far) = (Vec::new(), Vec::new());
    for n in nodes.iter().filter(|n| !n.hidden && (listens(items, n.id, EventKind::Press) || props(n.id).is_some_and(|p| p.focusable == Some(true)))) {
        let own = props(n.id).unwrap_or(&plain);
        let access = &own.accessibility;
        if around(n.id).any(|of| props(of).is_some_and(|p| p.accessibility.hidden)) || (access.role == AccessibilityRole::None && own.focusable == Some(false)) {
            continue;
        }
        let named = access.label.as_ref().is_some_and(|l| !l.trim().is_empty()) || inside(items, n.id).into_iter().any(worded);
        for (lacks, what) in [(access.role == AccessibilityRole::None && n.kind != ViewKind::Input, "role"), (!named, "name")] {
            if lacks {
                closed.push(format!("{} has no {what}", told(items, n.id)));
            }
        }
        // A phone steps an adjustable by its actions.
        let stepped = adjusts(access.role) && !access.actions.is_empty();
        // A long list mounts options before the keys scroll to them.
        let ahead = access.role == AccessibilityRole::Option && around(n.id).filter(|of| items.iter().any(|item| matches!(item, MountItem::ScrollConfig { id, .. } if id == of))).any(|of| node(of).is_some_and(|list| list.bounds.intersect(&n.bounds).size.height.0 <= 0.0));
        if !access.state.disabled && !stepped && !ahead && n.kind != ViewKind::Input && !own.focus_stop(listens(items, n.id, EventKind::Press)) {
            far.push(n.id);
        }
    }
    (closed, far)
}

/// The role and label of view `id`.
pub(crate) fn told(items: &[MountItem], id: NodeId) -> String {
    let access = props_of(items, id).map(|p| p.accessibility.clone()).unwrap_or_default();
    format!("View {:?} {:?}", access.role, access.label)
}

/// The last props the platforms got for view `id`.
pub(crate) fn props_of(items: &[MountItem], id: NodeId) -> Option<&nsh_core::ViewProps> {
    items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(&**props),
        _ => None,
    })
}

/// A walk of the keyboard through an app: what it shows as the walk starts, and which of that no key has reached yet.
struct Walk<'a> {
    app: &'a mut Headless,
    seen: &'a Seen,
    shown: Vec<(NodeId, String)>,
    far: Vec<NodeId>,
}

impl Walk<'_> {
    /// Presses `key`: which of the shown it focused, highlighted, selected or checked, and whether it only came to others. A turned page has its days again as other views, known by their names.
    fn press(&mut self, key: &str) -> (Vec<NodeId>, bool) {
        let from = self.seen.lock().unwrap().len();
        self.app.clear_commands();
        self.app.press_key(key).unwrap();
        let mut on: Vec<NodeId> = self.app.screen().commands().iter().filter(|(_, c)| matches!(c, nsh_core::Command::Focus)).map(|(id, _)| *id).collect();
        let items = self.seen.lock().unwrap();
        for item in &items[from..] {
            match item {
                MountItem::ViewProps { id, props } => {
                    let state = &props.accessibility.state;
                    on.extend(props.accessibility.active_descendant);
                    on.extend((state.selected || state.checked == Some(nsh_core::Checked::True)).then_some(*id));
                }
                // The item of a list the keys act on is only styled as focused.
                MountItem::ViewStyle { id, .. } if props_of(&items, *id).is_some_and(|p| matches!(p.accessibility.role, AccessibilityRole::Option | AccessibilityRole::TreeItem | AccessibilityRole::Cell)) => on.push(*id),
                _ => {}
            }
        }
        let moved = !on.is_empty();
        let mut landed: Vec<NodeId> = on.into_iter().filter_map(|id| {
            let name = told(&items, id);
            let same = self.shown.iter().find(|(of, called)| *of == id && *called == name);
            same.or_else(|| self.shown.iter().find(|(_, called)| *called == name)).map(|(of, _)| *of)
        }).collect();
        landed.dedup();
        self.far.retain(|id| !landed.contains(id));
        let strayed = moved && landed.is_empty();
        (landed, strayed)
    }

    /// Presses `key` until it comes to nothing new twice, as a list mounts what it scrolls to a frame late, and `back` for each time that left what is shown.
    fn sweep(&mut self, key: &str, back: &str) {
        let (mut been, mut idle, mut out) = (Vec::new(), 0, 0);
        while idle < 2 && !self.far.is_empty() {
            let (landed, strayed) = self.press(key);
            idle = if landed.iter().all(|id| been.contains(id)) { idle + 1 } else { 0 };
            out = if strayed { out + 1 } else { 0 };
            been.extend(landed);
        }
        for _ in 0..out {
            self.press(back);
        }
    }
}

/// Those of the controls `far` that the key `tab` and the arrows never focus, highlight, select or check, by walking `app` with them.
fn unreached(app: &mut Headless, seen: &Seen, far: Vec<NodeId>, tab: &str) -> Vec<NodeId> {
    app.set_environment("a keyboard", |e| e.os = Os::MacOs).unwrap();
    let ids: Vec<NodeId> = app.screen().layout_nodes().iter().map(|n| n.id).collect();
    let stops = {
        let items = seen.lock().unwrap();
        let kinds = app.screen().layout_nodes();
        kinds.iter().filter(|n| n.kind == ViewKind::Input || props_of(&items, n.id).is_some_and(|p| p.focus_stop(listens(&items, n.id, EventKind::Press)))).count()
    };
    let shown = ids.into_iter().filter(|id| props_of(&seen.lock().unwrap(), *id).is_some()).map(|id| (id, told(&seen.lock().unwrap(), id))).collect();
    let mut walk = Walk { app, seen, shown, far };
    for _ in 0..stops {
        walk.press(tab);
        for (key, back) in [("down", "up"), ("up", "down"), ("left", "right")] {
            walk.sweep(key, back);
        }
        let mut rows = Vec::new();
        while !walk.far.is_empty() {
            walk.sweep("right", "left");
            walk.sweep("left", "right");
            let (landed, _) = walk.press("down");
            if landed.iter().all(|id| rows.contains(id)) {
                break;
            }
            rows.extend(landed);
        }
    }
    walk.far
}

/// The shown controls of `app` without a role, a name or a way to them by keyboard, which it is walked with from stop to stop by the key `tab`.
pub(crate) fn closed_controls(app: &mut Headless, seen: &Seen, tab: &str) -> Vec<String> {
    let (mut closed, far) = lacking(app, &seen.lock().unwrap());
    let names: Vec<(NodeId, String)> = far.iter().map(|&id| (id, told(&seen.lock().unwrap(), id))).collect();
    if !far.is_empty() {
        let left = unreached(app, seen, far, tab);
        closed.extend(names.into_iter().filter(|(id, _)| left.contains(id)).map(|(_, name)| format!("{name} has no keyboard")));
    }
    closed
}

#[component]
fn Closed() -> impl IntoElement {
    let target = || view().size(ely_nsh_shadcn::tokens::size::TOUCH_MIN).on_press(|| {});
    view()
        .child(target().label("bare"))
        .child(target().role(AccessibilityRole::Button))
        .child(target().role(AccessibilityRole::Button).label("far").focusable(false))
        .child(target().focusable(false))
        .child(target().role(AccessibilityRole::Option).label("loose").focusable(false))
        .child(view().role(AccessibilityRole::Group).label("pair").child(target().role(AccessibilityRole::Button).label("near")).child(target().role(AccessibilityRole::Button).label("beside").focusable(false)))
}

#[test]
#[should_panic(expected = r#"["View None Some(\"bare\") has no role", "View Button None has no name", "View Button Some(\"far\") has no keyboard", "View Option Some(\"loose\") has no keyboard", "View Button Some(\"beside\") has no keyboard"]"#)]
pub(crate) fn a_control_closed_to_the_keyboard_or_a_reader_is_found() {
    start::<Closed>();
}

/// Two fields, one wholly on the other.
#[component]
fn Stacked() -> impl IntoElement {
    let field = |label: &'static str| view().absolute().left(px(40.0)).top(px(40.0)).w(px(200.0)).child(ely_nsh_shadcn::text_field().label(label));
    view().size_full().child(field("under")).child(field("on"))
}

#[test]
#[should_panic(expected = "touch targets left under")]
fn a_field_on_another_shares_its_touches() {
    start::<Stacked>();
}

/// A small bare button in a list that scrolls.
#[component]
fn Bare() -> impl IntoElement {
    scroll().h(px(200.0)).child(view().size(px(20.0)).focusable(false).on_press(|| {}))
}

#[test]
#[should_panic(expected = "touch targets under")]
fn a_small_bare_button_in_a_list_is_found() {
    start::<Bare>();
}

/// A button at the top of a list as large as the screen, half its touches above it.
#[component]
fn Topmost() -> impl IntoElement {
    scroll().size_full().child(view().w(px(100.0)).h(px(32.0)).hit_slop(EdgeInsets::all(px(6.0))).role(AccessibilityRole::Button).label("top").on_press(|| {}))
}

#[test]
#[should_panic(expected = "touch targets under")]
fn a_list_as_large_as_the_screen_cuts_the_touches_over_it() {
    start::<Topmost>();
}

/// The views inside view `id`, a touch on which goes to it.
pub(crate) fn inside(items: &[MountItem], id: NodeId) -> Vec<NodeId> {
    let mut found = vec![id];
    let mut at = 0;
    while at < found.len() {
        let of = found[at];
        let children: Vec<NodeId> = items.iter().filter_map(|item| match item {
            MountItem::Insert { parent, child, .. } if *parent == of && !found.contains(child) => Some(*child),
            _ => None,
        }).collect();
        for child in children {
            if !found.contains(&child) {
                found.push(child);
            }
        }
        at += 1;
    }
    found.split_off(1)
}

/// Whether view `id` is in the tree: no `Remove` or `Delete` of it or an ancestor after it was last inserted.
pub(crate) fn attached(items: &[MountItem], id: NodeId) -> bool {
    let gone = |id: NodeId, after: usize| items[after..].iter().any(|item| matches!(item, MountItem::Remove { id: of } | MountItem::Delete { id: of } if *of == id));
    let mut at = id;
    loop {
        let last = items.iter().enumerate().rev().find_map(|(i, item)| match item {
            MountItem::Insert { parent, child, .. } if *child == at => Some((i, *parent)),
            _ => None,
        });
        match last {
            Some((i, parent)) if !gone(at, i) => at = parent,
            Some(_) => return false,
            None => return !gone(at, 0),
        }
    }
}

/// The frames of the pressable views without a role that hold other pressable views and are still an element: the web reads each as a button around controls.
pub(crate) fn button_wrappers(items: &[MountItem]) -> Vec<Bounds<Points>> {
    let presses: std::collections::HashMap<NodeId, bool> = items.iter().filter_map(|item| match item {
        MountItem::Events { id, events } => Some((*id, events.contains(EventKind::Press))),
        _ => None,
    }).collect();
    let pressed = |id: &NodeId| presses.get(id) == Some(&true);
    let element = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.accessibility.role == AccessibilityRole::None && props.accessibility.accessible != Some(false)),
        _ => None,
    }).unwrap_or(true);
    presses.keys()
        .filter(|id| pressed(id) && element(**id) && attached(items, **id) && inside(items, **id).iter().any(pressed))
        .filter_map(|id| frame_of(items, *id))
        .collect()
}

/// The last frame the platforms got for view `id`.
pub(crate) fn frame(seen: &Seen, id: NodeId) -> Bounds<Points> {
    frame_of(&seen.lock().unwrap(), id).unwrap()
}

/// The last frame among `items` for view `id`.
pub(crate) fn frame_of(items: &[MountItem], id: NodeId) -> Option<Bounds<Points>> {
    items.iter().rev().find_map(|item| match item {
        MountItem::Frame { id: of, frame } if *of == id => Some(*frame),
        _ => None,
    })
}

/// The hit slop the platforms last got for the pressable view showing `label`.
pub(crate) fn slop(app: &Headless, seen: &Seen, label: &str) -> EdgeInsets {
    slop_of(&seen.lock().unwrap(), app.screen().press_target(label).unwrap().unwrap())
}

/// What a touch on the pressable view showing `label` reaches: [`reach`].
pub(crate) fn touch_target(app: &Headless, seen: &Seen, label: &str) -> Size<Points> {
    reach(&seen.lock().unwrap(), app.screen().press_target(label).unwrap().unwrap())
}

/// The size of the [`area`] a touch reaches view `id` in.
pub(crate) fn reach(items: &[MountItem], id: NodeId) -> Size<Points> {
    area(items, id).size
}

/// The [`shares`], in words.
pub(crate) fn shared_touches(items: &[MountItem]) -> Vec<String> {
    shares(items).into_iter().map(|(a, b, common)| format!("{} and {} share {:?}", called(items, a), called(items, b), common.size)).collect()
}

/// The name of view `id`, a field without one as such.
pub(crate) fn called(items: &[MountItem], id: NodeId) -> String {
    items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role != AccessibilityRole::None => Some(format!("{:?}", props.accessibility.label)),
        _ => None,
    }).unwrap_or_else(|| "a field".into())
}

/// The controls that others drawn over them leave no square of `TOUCH_MIN`; a test's own views may stand as close as only their hit slops meet.
pub(crate) fn crowded_touches(app: &Headless, items: &[MountItem]) -> Vec<String> {
    let nodes = app.screen().layout_nodes();
    let place = |id: NodeId| nodes.iter().position(|n| n.id == id);
    let around = |id: NodeId| std::iter::successors(parent_of(items, id), |&up| parent_of(items, up)).filter(|up| place(*up).is_some()).collect::<Vec<_>>();
    let scroller = |id: &NodeId| items.iter().any(|item| matches!(item, MountItem::ScrollConfig { id: of, .. } if of == id));
    // Layout leaves aside where a bound shift draws a view.
    let slid = |id: NodeId| slides(items, id) != (false, false);
    let mut over: std::collections::BTreeMap<NodeId, Vec<(NodeId, Bounds<Points>)>> = Default::default();
    for (a, b, common) in shares(items) {
        // What a scroller has scrolled away is under nothing.
        let common = around(a).into_iter().chain(around(b)).filter(scroller).fold(common, |c, up| c.intersect(&nodes[place(up).unwrap()].bounds));
        let (Some(first), Some(second)) = (place(a), place(b)) else { continue };
        if slid(a) || slid(b) || common.size.width.0 < 0.01 || common.size.height.0 < 0.01 {
            continue;
        }
        let (under, on) = if first < second { (a, b) } else { (b, a) };
        let (above, beside) = (around(under), around(on));
        let shared = above.iter().find(|up| beside.contains(up));
        let own = shared.is_none_or(|up| Some(up) == above.last() && called(items, *up) == "a field");
        let met = nodes[first].bounds.intersect(&nodes[second].bounds).size;
        if !(own && (met.width.0 < 0.01 || met.height.0 < 0.01)) {
            over.entry(under).or_default().push((on, common));
        }
    }
    let names = |on: &[(NodeId, Bounds<Points>)]| on.iter().map(|(id, _)| called(items, *id)).collect::<Vec<_>>().join(" and ");
    over.iter().filter(|(under, on)| !roomy(area(items, **under), &on.iter().map(|(_, b)| *b).collect::<Vec<_>>())).map(|(under, on)| format!("{} under {}", called(items, *under), names(on))).collect()
}

/// Whether `whole` holds a square of `TOUCH_MIN` clear of all of `over`: one that does can be pushed left and up to an edge of either.
pub(crate) fn roomy(whole: Bounds<Points>, over: &[Bounds<Points>]) -> bool {
    let side = (ely_nsh_shadcn::tokens::size::TOUCH_MIN - px(0.01)).0;
    let ends = |b: &Bounds<Points>| (b.origin.x.0, b.origin.y.0, b.origin.x.0 + b.size.width.0, b.origin.y.0 + b.size.height.0);
    let (left, top, right, bottom) = ends(&whole);
    let over: Vec<_> = over.iter().map(ends).collect();
    let (xs, ys) = (std::iter::once(left).chain(over.iter().map(|o| o.2)), std::iter::once(top).chain(over.iter().map(|o| o.3)).collect::<Vec<_>>());
    xs.into_iter().filter(|x| *x >= left && x + side <= right).any(|x| {
        ys.iter().filter(|y| **y >= top && **y + side <= bottom).any(|y| over.iter().all(|o| x + side <= o.0 + 0.01 || x >= o.2 - 0.01 || y + side <= o.1 + 0.01 || *y >= o.3 - 0.01))
    })
}

/// The buttons, dragged controls and fields of which a touch on one also lands on another, neither inside the other nor wholly on one that is dragged, as a handle on its track; with where.
pub(crate) fn shares(items: &[MountItem]) -> Vec<(NodeId, NodeId, Bounds<Points>)> {
    let label = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role != AccessibilityRole::None => Some(format!("{:?}", props.accessibility.label)),
        _ => None,
    });
    let field = |id: NodeId| items.iter().any(|item| matches!(item, MountItem::Create { id: of, kind: nsh_core::ViewKind::Input, .. } if *of == id));
    let mut ids: Vec<NodeId> = items.iter().filter_map(|item| match item {
        MountItem::Events { id, .. } | MountItem::Create { id, .. } => Some(*id),
        _ => None,
    }).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.retain(|&id| (field(id) || [EventKind::Press, EventKind::PanEnd].iter().any(|&kind| listens(items, id, kind)) && label(id).is_some()) && attached(items, id) && frame_of(items, id).is_some_and(|f| f.size.width > px(0.0) && f.size.height > px(0.0)));
    let mut shared = vec![];
    for (i, &a) in ids.iter().enumerate() {
        for &b in &ids[i + 1..] {
            let (on, under) = (area(items, a), area(items, b));
            let both = on.intersect(&under);
            let common = both.size;
            let whole = |id, size: Size<Points>| listens(items, id, EventKind::PanEnd) && !listens(items, id, EventKind::Press) && (common.width - size.width).0.abs() < 0.01 && (common.height - size.height).0.abs() < 0.01;
            if whole(a, under.size) || whole(b, on.size) {
                continue;
            }
            if common.width.0 > 0.01 && common.height.0 > 0.01 && !inside(items, a).contains(&b) && !inside(items, b).contains(&a) {
                shared.push((a, b, both));
            }
        }
    }
    shared
}

/// The area a touch reaches view `id` in: its frame and hit slop, cut by each ancestor up to a modal or the root; along a scroll view's axis only its content cuts, which can be scrolled into view, and nothing along one a bound transform moves it on (layout leaves transforms aside).
pub(crate) fn area(items: &[MountItem], id: NodeId) -> Bounds<Points> {
    let parent = |id: NodeId| parent_of(items, id);
    let frame_of = |id: NodeId| frame_of(items, id);
    let origin = |mut id: NodeId| {
        let mut at = Point::new(px(0.0), px(0.0));
        while let Some(frame) = frame_of(id) {
            at = at + frame.origin;
            match parent(id) {
                Some(up) => id = up,
                None => break,
            }
        }
        at
    };
    let frame = frame_of(id).unwrap();
    let slop = slop_of(items, id);
    let at = origin(id);
    let (mut left, mut top) = (at.x - slop.left, at.y - slop.top);
    let (mut right, mut bottom) = (at.x + frame.size.width + slop.right, at.y + frame.size.height + slop.bottom);
    let mut up = parent(id);
    let scrolls = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ScrollConfig { id: of, horizontal, .. } if *of == id => Some(*horizontal),
        _ => None,
    });
    let content = |id: NodeId| items.iter().rev().find_map(|item| match item {
        MountItem::ScrollContent { id: of, size } if *of == id => Some(*size),
        _ => None,
    });
    let (mut free_x, mut free_y) = slides(items, id);
    while let Some(view) = up {
        up = parent(view);
        if up.is_none() {
            break;
        }
        let Some(bounds) = frame_of(view) else { break };
        if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
            continue;
        }
        let o = origin(view);
        if items.iter().any(|item| matches!(item, MountItem::Create { id: of, kind: ViewKind::Modal, .. } if *of == view)) {
            break;
        }
        let area = items.iter().rev().find_map(|item| match item {
            MountItem::Overflow { id: of, extent } if *of == view => Some(*extent),
            _ => None,
        }).flatten().unwrap_or(Bounds::new(Point::new(px(0.0), px(0.0)), bounds.size));
        let mut size = area.size;
        let along = scrolls(view);
        if let (Some(horizontal), Some(whole)) = (along, content(view)) {
            if horizontal { size.width = size.width.max(whole.width) } else { size.height = size.height.max(whole.height) }
        }
        if !free_x {
            (left, right) = (left.max(o.x + area.origin.x), right.min(o.x + area.origin.x + size.width));
        }
        if !free_y {
            (top, bottom) = (top.max(o.y + area.origin.y), bottom.min(o.y + area.origin.y + size.height));
        }
        (free_x, free_y) = (free_x || along == Some(true) || slides(items, view).0, free_y || along == Some(false) || slides(items, view).1);
    }
    Bounds::new(Point::new(left, top), Size::new((right - left).max(px(0.0)), (bottom - top).max(px(0.0))))
}

/// The hit slop the platforms last got for view `id`.
pub(crate) fn slop_of(items: &[MountItem], id: NodeId) -> EdgeInsets {
    items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.hit_slop),
        _ => None,
    }).unwrap_or_default()
}

/// Whether a bound transform moves view `id` across or down, which layout leaves aside.
pub(crate) fn slides(items: &[MountItem], id: NodeId) -> (bool, bool) {
    let bound = items.iter().rev().find_map(|item| match item {
        MountItem::AnimationBindings { id: of, bindings } if *of == id => Some(bindings.as_slice()),
        _ => None,
    });
    let steps = items.iter().rev().find_map(|item| match item {
        MountItem::ViewStyle { id: of, style } if *of == id => Some(style.transform),
        _ => None,
    });
    let moves = |kind| bound.zip(steps).is_some_and(|(bound, steps)| bound.iter().any(|(prop, _)| matches!(prop, AnimationProp::Transform(at) if steps.ops().get(usize::from(*at)).is_some_and(|step| step.kind == kind))));
    (moves(nsh_core::TransformKind::TranslateX), moves(nsh_core::TransformKind::TranslateY))
}

/// Two buttons in a list, of which the keyboard reaches one.
#[component]
fn Listed() -> impl IntoElement {
    let target = |label: &'static str| view().size(ely_nsh_shadcn::tokens::size::TOUCH_MIN).role(AccessibilityRole::Button).label(label).on_press(|| {});
    view().role(AccessibilityRole::List).label("list").child(target("near")).child(target("beside").focusable(false))
}

#[test]
#[should_panic(expected = r#"["View Button Some(\"beside\") has no keyboard"]"#)]
fn a_button_in_a_list_is_not_reached_by_the_one_beside_it() {
    start::<Listed>();
}

/// An option in a list deep beside a field that does not lead to it.
#[component]
fn Strayed() -> impl IntoElement {
    let option = view().size(ely_nsh_shadcn::tokens::size::TOUCH_MIN).role(AccessibilityRole::Option).label("stray").focusable(false).on_press(|| {});
    view().child(view().child(view().child(ely_nsh_shadcn::text_field().label("field")))).child(view().role(AccessibilityRole::Listbox).label("list").child(option))
}

#[test]
#[should_panic(expected = r#"["View Option Some(\"stray\") has no keyboard"]"#)]
fn an_option_is_not_reached_by_a_field_that_does_not_lead_to_it() {
    start::<Strayed>();
}

/// A search field over a list with a small bare button.
#[component]
fn Searched() -> impl IntoElement {
    view().child(ely_nsh_shadcn::text_field().label("find")).child(scroll().h(px(200.0)).child(ely_nsh_shadcn::text_field().label("name")).child(view().size(px(20.0)).focusable(false).on_press(|| {})))
}

#[test]
#[should_panic(expected = "touch targets under")]
fn a_small_bare_button_beside_a_field_is_no_fold_button() {
    start::<Searched>();
}

/// [`Topmost`]'s button in one more view as large as the screen.
#[component]
fn Wrapped() -> impl IntoElement {
    scroll().size_full().child(view().w(SCREEN.width).h(SCREEN.height).child(view().w(px(100.0)).h(px(32.0)).hit_slop(EdgeInsets::all(px(6.0))).role(AccessibilityRole::Button).label("top").on_press(|| {})))
}

#[test]
#[should_panic(expected = "touch targets under")]
fn a_view_as_large_as_the_screen_ends_no_cutting() {
    start::<Wrapped>();
}

/// A button `label` of 44 pt height at `left`, `wide`, on whatever is there.
pub(crate) fn laid(label: &'static str, left: f32, wide: f32) -> View {
    view().absolute().left(px(left)).top(px(100.0)).w(px(wide)).h(ely_nsh_shadcn::tokens::size::TOUCH_MIN).role(AccessibilityRole::Button).label(label).on_press(|| {})
}

/// Two buttons in one place, named like the keys of a piano.
#[component]
fn Keyed() -> impl IntoElement {
    view().size_full().child(laid("X1", 40.0, 44.0)).child(laid("X2", 40.0, 44.0))
}

#[test]
#[should_panic(expected = r#"Some(\"X1\") under Some(\"X2\")"#)]
fn a_name_like_a_piano_keys_excuses_no_overlap() {
    start::<Keyed>();
}

/// Two buttons in one place, the upper one scaled by a binding.
#[component]
fn Scaled() -> impl IntoElement {
    let grown = animated_value(1.0);
    view().size_full().child(laid("low", 40.0, 44.0)).child(laid("high", 40.0, 44.0).bind_transform(nsh_core::TransformKind::Scale, &grown))
}

#[test]
#[should_panic(expected = r#"Some(\"low\") under Some(\"high\")"#)]
fn a_bound_scale_excuses_no_overlap() {
    start::<Scaled>();
}

/// A button 100 pt wide with another over each end, 12 pt left between them.
#[component]
fn Flanked() -> impl IntoElement {
    view().size_full().child(laid("long", 40.0, 100.0)).child(laid("one", 40.0, 44.0)).child(laid("two", 96.0, 44.0))
}

#[test]
#[should_panic(expected = r#"Some(\"long\") under Some(\"one\") and Some(\"two\")"#)]
fn what_two_leave_of_one_counts_together() {
    start::<Flanked>();
}
