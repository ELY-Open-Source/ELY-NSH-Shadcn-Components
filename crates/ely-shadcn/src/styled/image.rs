//! 0087 Image: a picture in a ruled frame with registration marks; a hatched plate with a scanning rule stands in while it loads, a crossed plate with the fallback word when it fails (reference image 1 frame corners, image 7 SECTORHEATMAP hatch).

use nsh_core::{ResizeMode, TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::{text::typeset, text_field::caption},
    tokens::{color, hatch, motion, radius, space, stroke, text},
};

/// The look of an [`Image`]; `frame` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageVariant {
    /// Hairline frame, crosshair marks off its corners, caption under it.
    #[default]
    Frame,
    /// Ink plate around it, caption on the plate beside a vermilion index tick.
    Plate,
    /// The picture alone, edge to edge.
    Bleed,
}

/// The props of [`Image`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageProps {
    /// A URL, a file path or an `asset:/` URI; empty loads nothing and shows the crossed plate.
    pub src: Prop<SharedString>,
    /// What screen readers say for it.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// The line under it; empty shows none.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// The word on the plate when it fails to load or `src` is empty.
    #[prop(default)]
    pub fallback: Prop<SharedString>,
    /// Width over height.
    #[prop(default = 1.5)]
    pub ratio: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageVariant>,
}

/// Where loading stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Load {
    Waiting,
    Shown,
    Failed,
}

/// `e` centered on a corner of its parent.
fn corner<E: Styled>(e: E, top: bool, left: bool) -> E {
    let off = -space::S3 / 2.0;
    let e = if top { e.top(off) } else { e.bottom(off) };
    if left { e.left(off) } else { e.right(off) }
}

/// A picture; it fades in over `SLOW` once loaded and the plate leaves, the scanning rule crosses the plate every `PULSE` until then.
#[component]
pub fn Image(props: ImageProps) -> impl IntoElement {
    let variant = props.variant;
    let load = signal(Load::Waiting);
    effect(move || {
        load.set(if props.src.with(|s| s.is_empty()) {
            Load::Failed
        } else {
            Load::Waiting
        });
    });
    let (plate, scan) = (animated_value(1.0), animated_value(0.0));
    effect(move || {
        if load.get() == Load::Waiting && !reduce_motion() {
            scan.keyframes(
                [Keyframe::new(0.0), Keyframe::new(1.0)],
                KeyframeTiming::new(motion::PULSE).infinite(),
            );
        } else {
            scan.stop();
        }
    });
    let gone = signal(false);
    effect(move || {
        if load.get() != Load::Shown {
            gone.set(false);
            animate(&plate, 1.0, motion::SLOW, motion::OUT);
        } else if reduce_motion() {
            plate.set(0.0);
            gone.set(true);
        } else {
            let end = plate.timing(0.0, motion::SLOW, motion::OUT);
            spawn(async move {
                if end.await {
                    gone.set(true);
                }
            });
        }
    });
    let area = signal((0.0_f32, 0.0_f32));
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let lines = move || {
        canvas(move || {
            let (w, h) = area.get();
            let failed = load.get() == Load::Failed;
            let mut p = Painter::new()
                .line_width(hatch::STROKE.0)
                .stroke_color(paint(if failed {
                    color::destructive()
                } else {
                    color::hatch()
                }));
            let pitch = hatch::PITCH.0;
            let mut x = -h;
            while x < w {
                p = p.begin_path().move_to(x, h).line_to(x + h, 0.0).stroke();
                x += pitch;
            }
            if failed {
                p = p
                    .line_width(stroke::HAIRLINE.0)
                    .stroke_color(paint(color::foreground()))
                    .begin_path()
                    .move_to(0.0, 0.0)
                    .line_to(w, h)
                    .move_to(w, 0.0)
                    .line_to(0.0, h)
                    .stroke();
            }
            p
        })
        .absolute()
        .inset(space::S0)
    };
    let mark = move |top: bool, left: bool| {
        corner(view().absolute().size(space::S3), top, left)
            .items_center()
            .justify_center()
            .child(
                view()
                    .absolute()
                    .w_full()
                    .h(stroke::HAIRLINE)
                    .bg(color::foreground),
            )
            .child(
                view()
                    .absolute()
                    .h_full()
                    .w(stroke::HAIRLINE)
                    .bg(color::foreground),
            )
    };
    let picture = view()
        .relative()
        .w_full()
        .aspect_ratio(props.ratio)
        .overflow_hidden()
        .rounded(move || {
            if variant.get() == ImageVariant::Bleed {
                radius::MICRO
            } else {
                radius::NONE
            }
        })
        .border(move || {
            if variant.get() == ImageVariant::Frame {
                stroke::HAIRLINE
            } else {
                space::S0
            }
        })
        .border_color(color::foreground)
        .bg(color::muted)
        .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
        .child(when(
            move || props.src.with(|s| !s.is_empty()),
            move || {
                nsh_core::element::image(move || nsh_core::element::ImageSrc::from(props.src.get()))
                    .absolute()
                    .inset(space::S0)
                    .object_fit(ResizeMode::Cover)
                    .fade_duration(motion::SLOW)
                    .on_load(move |_: &nsh_core::Size<DevicePixels>| load.set(Load::Shown))
                    .on_error(move |message: &str| {
                        log::error!("image {} failed: {message}", props.src.get_untracked());
                        load.set(Load::Failed);
                    })
            },
        ))
        .child(dynamic(move || {
            (!gone.get()).then(|| {
                view()
                    .absolute()
                    .inset(space::S0)
                    .items_center()
                    .justify_center()
                    .bind_opacity(&plate)
                    .child(lines())
                    .child(dynamic(move || {
                        (load.get() == Load::Waiting).then(|| {
                            view()
                                .absolute()
                                .top(space::S0)
                                .bottom(space::S0)
                                .w(stroke::BORDER)
                                .bg(color::accent)
                                .bind_transform(
                                    TransformKind::TranslateX,
                                    &scan.interpolate(&[0.0, 1.0], &[0.0, area.get_untracked().0]),
                                )
                        })
                    }))
                    .child(dynamic(move || {
                        (load.get() == Load::Failed).then(|| {
                            typeset(text(props.fallback), text::LABEL)
                                .px(space::S2)
                                .bg(color::card)
                                .text_color(color::destructive)
                        })
                    }))
            })
        }))
        .child(dynamic(move || {
            (variant.get() == ImageVariant::Frame).then(|| {
                view()
                    .absolute()
                    .inset(space::S0)
                    .child(mark(true, true))
                    .child(mark(true, false))
                    .child(mark(false, true))
                    .child(mark(false, false))
            })
        }));
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.alt)
        .w_full()
        .gap(space::S2)
        .p(move || {
            if variant.get() == ImageVariant::Plate {
                space::S2
            } else {
                space::S0
            }
        })
        .rounded(move || {
            if variant.get() == ImageVariant::Plate {
                radius::MICRO
            } else {
                radius::NONE
            }
        })
        .bg(move || {
            if variant.get() == ImageVariant::Plate {
                color::inverse()
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .child(picture)
        .child(dynamic(move || {
            (!props.caption.with(|c| c.is_empty())).then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(dynamic(move || {
                        (variant.get() == ImageVariant::Plate).then(|| {
                            view()
                                .w(space::S2)
                                .h(stroke::BORDER)
                                .bg(color::inverse_accent)
                        })
                    }))
                    .child(dynamic(move || {
                        if variant.get() == ImageVariant::Plate {
                            typeset(text(props.caption), text::BODY)
                                .flex_shrink(1.0)
                                .text_color(color::inverse_foreground)
                                .into_element()
                        } else {
                            caption(text(props.caption)).flex_shrink(1.0).into_element()
                        }
                    }))
            })
        }))
}
