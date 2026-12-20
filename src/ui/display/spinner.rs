//! Stepped Unicode, Braille and dot-matrix activity indicators.
//!
//! Every variant occupies the same square indicator frame and inherits the
//! surrounding text color, so light, dark and filled surfaces stay legible.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::BRAILLE_FRAMES;
use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};
use crate::ui::foundation::pixel_motion::{
    PixelMotionPattern, PixelMotionSize, PixelMotionTone, pixel_motion_frame,
    pixel_motion_mask_frame, single_dot_orbit_mask,
};

const BASE: &str = "inline-flex shrink-0 items-center justify-center \
    font-mono font-bold text-current";
const INDICATOR: &str = "inline-flex shrink-0 items-center justify-center";
const FRAME: &str = "tabular-nums leading-none";
const LABEL: &str = "leading-none";
const ASCII_FRAMES: [&str; 4] = ["|", "/", "-", "\\"];

/// The frame sequence of a [`Spinner`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SpinnerVariant {
    /// Classic 10-frame 2x3 Braille spinner: `⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏`.
    #[default]
    Braille,
    /// Dense 5x5 checkerboard flipping diagonally.
    Matrix,
    /// A single lit cell orbiting a 5x5 grid.
    Dots,
    /// A three-cell LED arc orbiting a 5x5 grid.
    Led,
    /// Printable 7-bit ASCII fallback: `|/-\`.
    Ascii,
}

fn glyph_frame(frames: &'static [&'static str], tick: usize, size: SpinnerSize) -> AnyElement {
    text(frames[tick % frames.len()])
        .app_class(Some(cn([FRAME, size.glyph_classes()])))
        .into_element()
}

/// The size of a [`Spinner`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SpinnerSize {
    /// Compact 16px frame.
    Sm,
    /// Standard 24px frame.
    #[default]
    Md,
    /// Prominent 32px frame.
    Lg,
}

impl SpinnerSize {
    fn frame_classes(self) -> &'static str {
        match self {
            SpinnerSize::Sm => "size-4",
            SpinnerSize::Md => "size-6",
            SpinnerSize::Lg => "size-8",
        }
    }

    fn glyph_classes(self) -> &'static str {
        match self {
            SpinnerSize::Sm => "text-base",
            SpinnerSize::Md => "text-2xl",
            SpinnerSize::Lg => "text-[32px]",
        }
    }

    fn label_classes(self) -> &'static str {
        match self {
            SpinnerSize::Sm => "text-xs",
            SpinnerSize::Md => "text-sm",
            SpinnerSize::Lg => "text-base",
        }
    }

    fn pixel_size(self) -> PixelMotionSize {
        match self {
            SpinnerSize::Sm => PixelMotionSize::Xs,
            SpinnerSize::Md => PixelMotionSize::Sm,
            SpinnerSize::Lg => PixelMotionSize::Md,
        }
    }
}

/// Props for [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// The visible and spoken activity label. Drawn beside the spinner.
    pub label: Prop<Option<SharedString>>,
    /// Spoken activity label when no visible text should be drawn, or when
    /// the visible label is not enough. Overrides `label` for assistive
    /// technology without changing what is drawn.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The spinner size.
    #[prop(default)]
    pub size: Prop<SpinnerSize>,
    /// The indicator frame family.
    #[prop(default)]
    pub variant: Prop<SpinnerVariant>,
    /// Advances frames automatically on a stepped interval.
    #[prop(default = true)]
    pub animated: Prop<bool>,
}

fn spoken_label(
    visible: Option<SharedString>,
    accessibility: Option<SharedString>,
) -> SharedString {
    accessibility
        .or(visible)
        .unwrap_or_else(|| SharedString::from("Loading"))
}

/// A stepped dot-matrix activity indicator with an optional label.
#[component]
pub fn Spinner(props: SpinnerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let visible_label = props.label;
    let accessibility_label = props.accessibility_label;
    let tick = signal(0usize);
    effect(move || {
        if !motion_active(props.animated.get()) {
            untracked(|| tick.set(0));
            return;
        }
        let task = set_interval(FRAME_INTERVAL, move || {
            untracked(|| tick.update(|n| *n = n.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });

    view()
        .role(AccessibilityRole::Progressbar)
        .label(move || spoken_label(visible_label.get(), accessibility_label.get()))
        .app_class(Some(SharedString::from(BASE)))
        .child(dynamic(move || {
            let variant = props.variant.get();
            let size = props.size.get();
            let content = visible_label.get();
            let tick = if motion_active(props.animated.get()) {
                tick.get()
            } else {
                0
            };
            let terminal = !Dialect::current().has_pixel();
            let frame = if terminal {
                match variant {
                    SpinnerVariant::Ascii => glyph_frame(&ASCII_FRAMES, tick, size),
                    _ => glyph_frame(&BRAILLE_FRAMES, tick, size),
                }
            } else {
                match variant {
                    SpinnerVariant::Braille => glyph_frame(&BRAILLE_FRAMES, tick, size),
                    SpinnerVariant::Matrix => pixel_motion_frame(
                        PixelMotionPattern::Flip,
                        tick,
                        size.pixel_size(),
                        PixelMotionTone::Inherit,
                    ),
                    SpinnerVariant::Dots => pixel_motion_mask_frame(
                        single_dot_orbit_mask(tick),
                        size.pixel_size(),
                        PixelMotionTone::Inherit,
                    ),
                    SpinnerVariant::Led => pixel_motion_frame(
                        PixelMotionPattern::Orbit,
                        tick,
                        size.pixel_size(),
                        PixelMotionTone::Inherit,
                    ),
                    SpinnerVariant::Ascii => glyph_frame(&ASCII_FRAMES, tick, size),
                }
            };
            let indicator_class = if terminal {
                cn([INDICATOR])
            } else {
                cn([INDICATOR, size.frame_classes()])
            };
            let label_class = if terminal {
                cn([LABEL])
            } else {
                cn([LABEL, size.label_classes()])
            };
            let mut row = view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(view().app_class(Some(indicator_class)).child(frame));
            if let Some(val) = content {
                row = row.child(text(val).app_class(Some(label_class)).into_element());
            }
            row.into_element()
        }))
}

impl SpinnerElement {
    /// `.size(SpinnerSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(SpinnerSize::Sm)
    }

    /// `.size(SpinnerSize::Lg)`.
    pub fn lg(self) -> Self {
        self.size(SpinnerSize::Lg)
    }

    /// `.variant(SpinnerVariant::Matrix)`.
    pub fn matrix(self) -> Self {
        self.variant(SpinnerVariant::Matrix)
    }

    /// `.variant(SpinnerVariant::Dots)`.
    pub fn dots(self) -> Self {
        self.variant(SpinnerVariant::Dots)
    }

    /// `.variant(SpinnerVariant::Led)`.
    pub fn led(self) -> Self {
        self.variant(SpinnerVariant::Led)
    }

    /// `.variant(SpinnerVariant::Ascii)`.
    pub fn ascii(self) -> Self {
        self.variant(SpinnerVariant::Ascii)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Spinner>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = cn([BASE, INDICATOR, FRAME, LABEL]).to_string();
        for size in [SpinnerSize::Sm, SpinnerSize::Md, SpinnerSize::Lg] {
            all.push(' ');
            all.push_str(&cn([
                size.frame_classes(),
                size.glyph_classes(),
                size.label_classes(),
            ]));
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn every_variant_has_frames() {
        for variant in [
            SpinnerVariant::Braille,
            SpinnerVariant::Matrix,
            SpinnerVariant::Dots,
            SpinnerVariant::Led,
            SpinnerVariant::Ascii,
        ] {
            let has_frames = match variant {
                SpinnerVariant::Braille => !BRAILLE_FRAMES.is_empty(),
                SpinnerVariant::Matrix => PixelMotionPattern::Flip.frame_count() > 1,
                SpinnerVariant::Dots => PixelMotionPattern::Orbit.frame_count() > 1,
                SpinnerVariant::Led => PixelMotionPattern::Orbit.frame_count() > 1,
                SpinnerVariant::Ascii => !ASCII_FRAMES.is_empty(),
            };
            assert!(has_frames, "{variant:?} has no animation frames");
        }
    }

    #[test]
    fn accessibility_label_overrides_the_spoken_name() {
        let visible = SharedString::from("syncing");
        let spoken = SharedString::from("Uploading build artifacts");
        assert_eq!(
            spoken_label(Some(visible.clone()), Some(spoken.clone())),
            spoken
        );
        assert_eq!(spoken_label(Some(visible.clone()), None), visible);
        assert_eq!(spoken_label(None, None), SharedString::from("Loading"));
    }
}
