//! A fixed-ratio content surface.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

const BASE: &str = sx![
    "relative w-full overflow-hidden",
    square,
    "border",
    line,
    card_bg
];

/// Props for [`AspectRatio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AspectRatioProps {
    /// Width divided by height.
    #[prop(default = 1.0)]
    pub ratio: Prop<f32>,
    /// Additional classes for the inner content surface.
    pub content_class: Prop<Option<SharedString>>,
    /// The content.
    pub children: Prop<Children>,
}

/// A hard-edged box that keeps `ratio` while its width changes.
#[component]
pub fn AspectRatio(props: AspectRatioProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let content_class = props.content_class;
    view()
        .app_class(Some(SharedString::from(BASE)))
        .aspect_ratio(move || props.ratio.get().max(0.01))
        .child(
            view()
                .absolute()
                .inset_0()
                .app_class(move || content_class.get())
                .child(props.children),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<AspectRatio>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{} absolute inset-0", super::BASE);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
