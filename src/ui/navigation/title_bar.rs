//! ASCII terminal chrome on `nsh/base`'s native title-bar behavior.

use nsh_core::prelude::*;

mod component {
    use crate::ui::foundation::style::sx;
    use nsh_core::prelude::*;

    const ROOT: &str = sx!["w-full", square, "border", line, card_bg, mono, ink];
    const INNER: &str = "flex w-full flex-row items-center gap-3 px-3 py-2";
    const SLOT: &str = "flex shrink-0 flex-row items-center gap-2";
    const MIDDLE: &str = "flex min-w-0 flex-1 flex-row items-center gap-2 overflow-hidden";
    const TITLE_ROW: &str = "flex min-w-0 flex-1 flex-row items-center gap-2";
    const TITLE_WRAP: &str = "flex min-w-0 flex-1 overflow-hidden";
    const MARKER: &str = sx![mono, meta, "font-bold", muted_ink];
    const TITLE: &str = sx!["min-w-0 truncate", mono, body, "font-bold", ink];
    const STATUS: &str = sx![
        "inline-flex shrink-0 flex-row items-center",
        ink_bg,
        "px-2 py-1",
        mono,
        meta,
        "font-bold",
        on_ink,
    ];

    /// Props for [`TitleBar`].
    #[derive(Debug, Clone, PartialEq, Props)]
    pub struct TitleBarProps {
        /// The window title shown after the `::` marker.
        pub title: Prop<Option<SharedString>>,
        /// A short status shown as `[STATUS]`.
        pub status: Prop<Option<SharedString>>,
        /// Content before the title, such as a navigation control.
        pub leading: Prop<Option<Slot>>,
        /// Content after the status, such as window actions.
        pub trailing: Prop<Option<Slot>>,
        /// Additional title-bar content.
        pub children: Prop<Children>,
    }

    /// A square terminal title bar with `:: TITLE` and `[STATUS]` chrome.
    #[component]
    pub fn TitleBar(props: TitleBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
        let title = props.title;
        let status = props.status;
        let leading = props.leading;
        let trailing = props.trailing;
        nsh_base::title_bar()
            .app_class(Some(SharedString::from(ROOT)))
            .child(
                view()
                    .app_class(Some(SharedString::from(INNER)))
                    .child(leading.place(|slot| slot.app_class(Some(SharedString::from(SLOT)))))
                    .child(
                        view()
                            .app_class(Some(SharedString::from(MIDDLE)))
                            .child(dynamic(move || {
                                title.get().map(|title| {
                                    view()
                                        .app_class(Some(SharedString::from(TITLE_ROW)))
                                        .child(
                                            text("::")
                                                .accessibility_elements_hidden(true)
                                                .app_class(Some(SharedString::from(MARKER))),
                                        )
                                        .child({
                                            let accessible_title = title.clone();
                                            view()
                                                .role(AccessibilityRole::Text)
                                                .label(move || accessible_title.clone())
                                                .app_class(Some(SharedString::from(TITLE_WRAP)))
                                                .child(
                                                    text(title)
                                                        .app_class(Some(SharedString::from(TITLE))),
                                                )
                                        })
                                        .into_element()
                                })
                            }))
                            .child(props.children),
                    )
                    .child(dynamic(move || {
                        status.get().map(|status| {
                            let accessible_status = status.clone();
                            view()
                                .role(AccessibilityRole::Text)
                                .label(move || accessible_status.clone())
                                .app_class(Some(SharedString::from(STATUS)))
                                .child(text("[").accessibility_elements_hidden(true))
                                .child(text(status).accessibility_elements_hidden(true))
                                .child(text("]").accessibility_elements_hidden(true))
                                .into_element()
                        })
                    }))
                    .child(trailing.place(|slot| slot.app_class(Some(SharedString::from(SLOT))))),
            )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_class_is_known_to_nsh() {
            let classes = format!(
                "{ROOT} {INNER} {SLOT} {MIDDLE} {TITLE_ROW} {TITLE_WRAP} {MARKER} {TITLE} {STATUS}"
            );
            let unknown = crate::cn::unknown_classes(&classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }
}

pub use component::{TitleBar, TitleBarElement, TitleBarProps};

/// A terminal title bar with a title.
pub fn title_bar(title: impl Into<SharedString>) -> TitleBarElement {
    component::title_bar().title(Some(title.into()))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<TitleBar>();
}
