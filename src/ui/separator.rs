//! A one-point divider.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::{Dialect, cell_height};
use crate::ui::foundation::style::sx;

/// Which way a [`Separator`] runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SeparatorOrientation {
    /// Across.
    #[default]
    Horizontal,
    /// Down.
    Vertical,
}

/// Props for [`Separator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SeparatorProps {
    /// The direction.
    #[prop(default)]
    pub orientation: Prop<SeparatorOrientation>,
}

/// A quiet divider in the border color.
#[component]
pub fn Separator(props: SeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let horizontal = move || props.orientation.get() == SeparatorOrientation::Horizontal;
    if !Dialect::current().has_pixel() {
        if horizontal() {
            return view()
                .accessibility_elements_hidden(true)
                .app_class(Some(SharedString::from(
                    "w-full shrink-0 overflow-hidden whitespace-nowrap",
                )))
                .child(
                    text("─".repeat(400))
                        .app_class(Some(SharedString::from(sx![mono, "leading-none"])))
                        .text_color(|| nsh_base::theme().border),
                );
        }
        let rows = signal(1usize);
        let cell = cell_height();
        return view()
            .accessibility_elements_hidden(true)
            .app_class(Some(SharedString::from(
                "h-full w-1 shrink-0 overflow-hidden",
            )))
            .on_layout(move |frame: &Bounds<Points>| {
                let n = ((frame.size.height.0 / cell).floor() as usize).clamp(1, 80);
                if rows.get_untracked() != n {
                    rows.set(n);
                }
            })
            .child(
                text(move || SharedString::from(vec!["│"; rows.get()].join("\n")))
                    .app_class(Some(SharedString::from(sx![mono, "leading-none"])))
                    .text_color(|| nsh_base::theme().border),
            );
    }
    view()
        .accessibility_elements_hidden(true)
        .bg(move || nsh_base::theme().border)
        .app_class(move || {
            Some(SharedString::from(if horizontal() {
                "h-px w-full"
            } else {
                "h-full w-px"
            }))
        })
}

impl SeparatorElement {
    /// `.orientation(SeparatorOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(SeparatorOrientation::Vertical)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Separator>();
}

#[cfg(test)]
mod tests {
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            "w-full shrink-0 overflow-hidden whitespace-nowrap",
            "h-full w-1 shrink-0 overflow-hidden",
            "font-mono leading-none",
            "h-px w-full",
            "h-full w-px",
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
