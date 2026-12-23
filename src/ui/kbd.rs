//! A thin flat key cap.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::style::sx;

const COMMON: &str = sx![
    "inline-flex h-[18px] min-w-[18px] items-center justify-center",
    square,
    "border",
    line,
    canvas_bg,
    "px-1",
    ink,
];
const TERMINAL: &str = sx![
    "inline-flex items-center",
    mono,
    meta,
    "font-medium leading-none",
    ink
];
const ASCII: &str = sx![mono, meta, "font-medium leading-none"];
const SYMBOL: &str = sx![mono, meta, "font-medium leading-none"];

/// Props for [`Kbd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    /// The key label.
    pub label: Prop<Option<SharedString>>,
}

/// A keyboard key such as `CTRL`, `K` or `⌘`.
#[component]
pub fn Kbd(props: KbdProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .app_class(move || {
            let is_symbol = label
                .get()
                .as_ref()
                .is_some_and(|value| !value.is_empty() && value.chars().all(|c| !c.is_ascii()));
            if !Dialect::current().has_pixel() {
                return Some(SharedString::from(TERMINAL));
            }
            Some(crate::cn::cn([
                COMMON,
                if is_symbol { SYMBOL } else { ASCII },
            ]))
        })
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
}

/// Props for [`KbdGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdGroupProps {
    /// The keys, in order.
    pub children: Prop<Children>,
}

/// A row of keys that form one shortcut.
#[component]
pub fn KbdGroup(props: KbdGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(
            "inline-flex flex-row items-center gap-1",
        )))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Kbd>();
    registry.register::<KbdGroup>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&crate::cn::cn([
            super::COMMON,
            super::TERMINAL,
            super::ASCII,
            super::SYMBOL,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
