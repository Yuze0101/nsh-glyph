//! A standalone form label.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

const BASE: &str = sx!["flex flex-col gap-1.5", mono, body, "font-bold", ink];
const REQUIRED: &str = sx![muted_ink];
const DISABLED: &str = sx![muted_ink];

/// Props for [`Label`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LabelProps {
    /// The label text.
    pub label: Prop<Option<SharedString>>,
    /// Shows a required marker.
    #[prop(default)]
    pub required: Prop<bool>,
    /// Dims the label.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content after the text.
    pub children: Prop<Children>,
}

/// A labelled field heading.
#[component]
pub fn Label(props: LabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .app_class(move || {
            Some(SharedString::from(if props.disabled.get() {
                format!("{BASE} {DISABLED}")
            } else {
                BASE.to_string()
            }))
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(dynamic(move || {
                    label.get().map(|value| text(value).into_element())
                }))
                .child(dynamic(move || {
                    props.required.get().then(|| {
                        text("*")
                            .app_class(Some(SharedString::from(REQUIRED)))
                            .into_element()
                    })
                })),
        )
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Label>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{} {} {}", super::BASE, super::REQUIRED, super::DISABLED);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
