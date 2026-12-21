//! A pull-to-refresh chip drawn over the top of a scroll view.
//!
//! The reference component reads an `AnimatedValue` the scroll view feeds it
//! and moves the chip in, fades and grows it with the pull. That motion value
//! is not reproduced here: the Rust component is stateless and takes the two
//! states the scroll view already knows — whether it is being pulled and
//! whether a refresh is running. The chip still shows a down arrow while
//! pulling, a stepped orbit bracket while refreshing, and stays out of the way of
//! presses otherwise.

use nsh_core::prelude::*;

#[cfg(test)]
use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::BRAILLE_FRAMES;
use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::foundation::pixel_motion::{
    PixelMotionPattern, PixelMotionSize, PixelMotionTone, pixel_motion_frame,
};

const ROOT: &str =
    "pointer-events-none absolute inset-x-0 top-0 flex items-center justify-center py-2";
const CHIP: &str = "inline-flex items-center justify-center gap-2 border border-border \
    bg-card px-2 py-1 font-mono text-[13px] font-bold \
    text-foreground";

/// Props for [`RefreshIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RefreshIndicatorProps {
    /// The scroll view is being pulled past its top.
    #[prop(default)]
    pub pulling: Prop<bool>,
    /// A refresh is running: the chip shows a stepped orbit bracket.
    #[prop(default)]
    pub refreshing: Prop<bool>,
    /// The spoken activity label, also drawn in the chip when given.
    pub label: Prop<Option<SharedString>>,
}

/// A centered ASCII chip over a scroll view: `[v]` while pulling,
/// `[ .... ]` while refreshing.
///
/// It takes no presses and is hidden while neither `pulling` nor `refreshing`
/// is set. The chip's glyph is decorative; the root carries the accessible
/// name from `label` ("Pull to refresh" or "Refreshing" by default) and the
/// busy state while refreshing.
#[component]
pub fn RefreshIndicator(props: RefreshIndicatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let pulling = props.pulling;
    let refreshing = props.refreshing;
    let label = props.label;
    let strip_pulling = pulling;
    let strip_refreshing = refreshing;
    let strip_label = label;
    let phase = signal(0usize);
    effect(move || {
        if !motion_active(refreshing.get()) {
            untracked(|| phase.set(0));
            return;
        }
        let task = set_interval(FRAME_INTERVAL, move || {
            untracked(|| phase.update(|n| *n = n.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });
    view()
        .role(AccessibilityRole::Progressbar)
        .accessibility_state(move || AccessibilityState {
            busy: refreshing.get(),
            ..AccessibilityState::default()
        })
        .label(move || {
            label.get().unwrap_or_else(|| {
                SharedString::from(if refreshing.get() {
                    "Refreshing"
                } else {
                    "Pull to refresh"
                })
            })
        })
        .app_class(Some(SharedString::from(ROOT)))
        .child(when(
            move || strip_pulling.get() || strip_refreshing.get(),
            move || {
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(CHIP)))
                    .child(dynamic(move || {
                        let terminal = !Dialect::current().has_pixel();
                        if strip_refreshing.get() {
                            let phase = if motion_active(true) { phase.get() } else { 0 };
                            if terminal {
                                text(BRAILLE_FRAMES[phase % BRAILLE_FRAMES.len()]).into_element()
                            } else {
                                pixel_motion_frame(
                                    PixelMotionPattern::Orbit,
                                    phase,
                                    PixelMotionSize::Xs,
                                    PixelMotionTone::Accent,
                                )
                            }
                        } else if terminal {
                            text("v").into_element()
                        } else {
                            pixel_icon_inline(
                                "arrow-down",
                                PixelIconSize::Xs,
                                PixelIconTone::Inherit,
                            )
                            .into_element()
                        }
                    }))
                    .child(dynamic(move || {
                        strip_label.get().map(|value| text(value).into_element())
                    }))
            },
        ))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<RefreshIndicator>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([ROOT, CHIP]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
