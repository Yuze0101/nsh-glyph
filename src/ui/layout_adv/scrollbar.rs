//! A square ASCII scroll bar on `nsh/base`'s native scroll behavior.

use crate::ui::foundation::style::sx;
use nsh_base::{ScrollbarMode, ScrollbarMotion, ScrollbarTarget, scrollbar as base_scrollbar};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

const VERTICAL_TRACK: &str = sx!["absolute inset-y-0 right-0 w-1.5", clear_bg, "p-px"];
const HORIZONTAL_TRACK: &str = sx!["absolute inset-x-0 bottom-0 h-1.5", clear_bg, "p-px"];
const VERTICAL_THUMB: &str = sx!["w-full", square, ink_bg];
const HORIZONTAL_THUMB: &str = sx!["h-full", square, ink_bg];

/// The direction of a [`Scrollbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ScrollbarOrientation {
    /// A bar on the right edge.
    #[default]
    Vertical,
    /// A bar on the bottom edge.
    Horizontal,
}

impl ScrollbarOrientation {
    fn axis(self) -> Axis {
        match self {
            ScrollbarOrientation::Vertical => Axis::Vertical,
            ScrollbarOrientation::Horizontal => Axis::Horizontal,
        }
    }

    fn classes(self) -> (&'static str, &'static str) {
        match self {
            ScrollbarOrientation::Vertical => (VERTICAL_TRACK, VERTICAL_THUMB),
            ScrollbarOrientation::Horizontal => (HORIZONTAL_TRACK, HORIZONTAL_THUMB),
        }
    }
}

/// Props for [`Scrollbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollbarProps {
    /// The scroll view or list this bar moves.
    #[prop(default)]
    pub scroll: Prop<ScrollbarTarget>,
    /// Track direction.
    #[prop(default)]
    pub orientation: Prop<ScrollbarOrientation>,
    /// When the bar appears.
    #[prop(default)]
    pub mode: Prop<ScrollbarMode>,
    /// Delays and fades used while showing and hiding.
    #[prop(default)]
    pub motion: Prop<ScrollbarMotion>,
    /// The shortest thumb length.
    #[prop(default = px(48.0))]
    pub min_thumb_length: Prop<Points>,
    /// Spoken label for the bar.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A square scroll bar placed over a viewport or list.
#[component]
pub fn Scrollbar(props: ScrollbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let (track, thumb) = props.orientation.get_untracked().classes();
    base_scrollbar()
        .scroll(props.scroll)
        .axis(props.orientation.get_untracked().axis())
        .mode(props.mode)
        .motion(props.motion)
        .min_thumb_length(props.min_thumb_length)
        .thumb_class(Some(SharedString::from(thumb)))
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(track)))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Scrollbar>();
    registry.register::<ScrollBar>();
}

/// The reference library's name for the scroll bar.
#[component]
pub fn ScrollBar(props: ScrollbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    Scrollbar::element(props)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {VERTICAL_THUMB} {HORIZONTAL_THUMB}",
            VERTICAL_TRACK, HORIZONTAL_TRACK
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
