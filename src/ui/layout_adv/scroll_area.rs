//! A hard-edged native scroll region.

use crate::ui::foundation::style::sx;
use nsh_base::{ScrollbarMode, ScrollbarTarget};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

const ROOT: &str = "relative overflow-hidden";
const VIEWPORT: &str = "h-full w-full";
const THUMB: &str = sx!["relative flex-1", square, muted_ink_bg];
const VERTICAL_TRACK: &str = "absolute inset-y-0 right-0 flex h-full w-1.5 p-px select-none";
const HORIZONTAL_TRACK: &str = "absolute inset-x-0 bottom-0 flex h-1.5 flex-col p-px select-none";

fn track_classes(horizontal: bool) -> &'static str {
    if horizontal {
        HORIZONTAL_TRACK
    } else {
        VERTICAL_TRACK
    }
}

/// Scroll direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ScrollAreaOrientation {
    /// Vertical scrolling.
    #[default]
    Vertical,
    /// Horizontal scrolling.
    Horizontal,
}

/// Props for `ScrollArea`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// Scroll direction.
    #[prop(default)]
    pub orientation: Prop<ScrollAreaOrientation>,
    /// Shows the native scroll indicator.
    #[prop(default = true)]
    pub scrollbar: Prop<bool>,
    /// Scrollable content.
    pub children: Prop<Children>,
}

/// A native scroll viewport.
#[component]
pub fn ScrollArea(props: ScrollAreaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let horizontal = props.orientation.get_untracked() == ScrollAreaOrientation::Horizontal;
    let target = element_ref();
    let hovered = signal(false);
    let bar = nsh_base::scrollbar()
        .scroll(ScrollbarTarget::Ref(target))
        .axis(if horizontal {
            Axis::Horizontal
        } else {
            Axis::Vertical
        })
        .mode(move || {
            if hovered.get() {
                ScrollbarMode::Always
            } else {
                ScrollbarMode::Scrolling
            }
        })
        .min_thumb_length(px(48.0))
        .thumb_class(Some(SharedString::from(THUMB)))
        .app_class(Some(SharedString::from(track_classes(horizontal))))
        .into_element();
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(
            scroll()
                .element_ref(&target)
                .when(horizontal, |view| view.horizontal())
                .scrollbar(false)
                .app_class(Some(SharedString::from(VIEWPORT)))
                .child(props.children),
        )
        .when(props.scrollbar.get_untracked(), |view| view.child(bar))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ScrollArea>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {} {} {}",
            super::ROOT,
            super::VIEWPORT,
            super::VERTICAL_TRACK,
            super::HORIZONTAL_TRACK,
            super::THUMB
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
