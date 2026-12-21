//! A field label and message composition.

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex flex-col gap-2";
const LABEL: &str = "flex flex-row items-center gap-1 font-mono text-[13px] font-bold \
    text-foreground";
const DESCRIPTION: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const ERROR: &str = "font-mono text-[13px] font-bold text-destructive";
const REQUIRED: &str = "text-muted-foreground";
const ROW: &str = "flex w-full flex-row items-start gap-3";
const COLUMN: &str = "flex min-w-0 flex-1 flex-col gap-2";

/// Props for [`Field`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldProps {
    /// The field label.
    pub label: Prop<Option<SharedString>>,
    /// Help text below the control.
    pub description: Prop<Option<SharedString>>,
    /// Error text below the control.
    pub error: Prop<Option<SharedString>>,
    /// Shows a required marker.
    #[prop(default)]
    pub required: Prop<bool>,
    /// The control or controls.
    pub children: Prop<Children>,
    /// Label/control layout.
    #[prop(default)]
    pub orientation: Prop<FieldOrientation>,
}

/// The layout of a [`Field`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum FieldOrientation {
    /// The label above the control.
    #[default]
    Vertical,
    /// The label and control side by side.
    Horizontal,
}

/// Props for a [`FieldSet`] or [`FieldGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldGroupProps {
    /// The fields or groups.
    pub children: Prop<Children>,
}

/// Props for content-only field parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for text-bearing field parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldTextProps {
    /// The text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A group of related fields.
#[component]
pub fn FieldSet(props: FieldGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from("flex flex-col gap-5")))
        .child(props.children)
}

/// A legend for a field set.
#[component]
pub fn FieldLegend(props: FieldTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from("font-mono text-[13px] font-bold")))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A vertical group of fields with one rhythm.
#[component]
pub fn FieldGroup(props: FieldGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from("flex w-full flex-col gap-5")))
        .child(props.children)
}

/// The control column of a field.
#[component]
pub fn FieldContent(props: FieldPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(
            "flex min-w-0 flex-1 flex-col gap-2",
        )))
        .child(props.children)
}

/// A field label without a field root.
#[component]
pub fn FieldLabel(props: FieldTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from(LABEL)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A field label's visible title.
#[component]
pub fn FieldTitle(props: FieldTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from("font-mono text-[13px] font-bold")))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Help text under a field.
#[component]
pub fn FieldDescription(props: FieldTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let description = props.text;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            description.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Validation text under a field.
#[component]
pub fn FieldError(props: FieldTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let error = props.text;
    view()
        .app_class(Some(SharedString::from(ERROR)))
        .child(dynamic(move || {
            error.get().map(|value| {
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(pixel_icon_inline(
                        "warning-diamond",
                        PixelIconSize::Xs,
                        PixelIconTone::Danger,
                    ))
                    .child(text(value))
                    .into_element()
            })
        }))
        .child(props.children)
}

/// A field separator between groups.
#[component]
pub fn FieldSeparator(_props: FieldPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from("h-px w-full bg-border")))
}

/// A labelled form row with description and error messages.
#[component]
pub fn Field(props: FieldProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    let description = props.description;
    let error = props.error;
    let horizontal = move || props.orientation.get() == FieldOrientation::Horizontal;
    let label_view = dynamic(move || {
        label.get().map(|label| {
            view()
                .app_class(Some(SharedString::from(LABEL)))
                .child(text(label))
                .child(dynamic(move || {
                    props.required.get().then(|| {
                        text("*")
                            .app_class(Some(SharedString::from(REQUIRED)))
                            .into_element()
                    })
                }))
                .into_element()
        })
    });
    let description_view = dynamic(move || {
        description.get().map(|description| {
            text(description)
                .app_class(Some(SharedString::from(DESCRIPTION)))
                .into_element()
        })
    });
    let error_view = dynamic(move || {
        error.get().map(|error| {
            view()
                .app_class(Some(SharedString::from(ERROR)))
                .flex_row()
                .items_center()
                .gap_1()
                .child(pixel_icon_inline(
                    "warning-diamond",
                    PixelIconSize::Xs,
                    PixelIconTone::Danger,
                ))
                .child(text(error))
                .into_element()
        })
    });
    view()
        .app_class(move || Some(SharedString::from(if horizontal() { ROW } else { ROOT })))
        .child(label_view)
        .child(
            view()
                .app_class(Some(SharedString::from(COLUMN)))
                .child(props.children)
                .child(description_view)
                .child(error_view),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Field>();
    registry.register::<FieldSet>();
    registry.register::<FieldLegend>();
    registry.register::<FieldGroup>();
    registry.register::<FieldContent>();
    registry.register::<FieldLabel>();
    registry.register::<FieldTitle>();
    registry.register::<FieldDescription>();
    registry.register::<FieldError>();
    registry.register::<FieldSeparator>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{ROOT} {LABEL} {DESCRIPTION} {ERROR} {REQUIRED} {ROW} {COLUMN}");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
