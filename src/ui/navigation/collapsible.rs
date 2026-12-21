//! A single disclosure region with ASCII trigger chrome.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::cn::cn;

const ROOT: &str = "flex flex-col";
const TRIGGER: &str = "flex flex-row cursor-pointer items-center justify-between gap-3 \
    border-b border-border bg-background py-3 text-left font-mono text-[13px] font-bold \
    text-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const CONTENT: &str = "overflow-hidden font-mono text-[13px]";
const INNER: &str = "pb-3";

#[derive(Clone)]
struct CollapsibleContext {
    open: Memo<bool>,
    toggle: Rc<dyn Fn()>,
}

/// Props for [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Uses the platform's structural reveal where available.
    #[prop(default = true)]
    pub reveal: Prop<bool>,
    /// Trigger and content.
    pub children: Prop<Children>,
}

/// Events emitted by [`Collapsible`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CollapsibleEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A disclosure region whose trigger is a [`CollapsibleTrigger`].
#[component]
pub fn Collapsible(props: CollapsibleProps, cx: Scope<CollapsibleEvent>) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let shown = computed(move || props.open.get().unwrap_or_else(|| own.get()));
    provide_context(CollapsibleContext {
        open: shown,
        toggle: Rc::new(move || {
            let next = !shown.get_untracked();
            own.set(next);
            cx.emit(CollapsibleEvent::OpenChange(next));
        }),
    });
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Props for [`CollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleTriggerProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks toggling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content after the label.
    pub children: Prop<Children>,
}

/// A button that opens and closes the surrounding [`Collapsible`].
#[component]
pub fn CollapsibleTrigger(props: CollapsibleTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<CollapsibleContext>();
    let open = context
        .as_ref()
        .map_or_else(|| computed(|| false), |context| context.open);
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .cursor_pointer()
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            ..AccessibilityState::default()
        })
        .label(move || label.get().unwrap_or_default())
        .app_class(Some(SharedString::from(TRIGGER)))
        .on_press(move || {
            if let Some(context) = &context {
                (context.toggle)();
            }
        })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(dynamic(move || {
                    if open.get() {
                        view()
                            .app_class(Some(SharedString::from("text-accent-foreground")))
                            .child(pixel_icon_inline(
                                "chevron-down",
                                PixelIconSize::Sm,
                                PixelIconTone::Inherit,
                            ))
                            .into_element()
                    } else {
                        pixel_icon_inline("chevron-right", PixelIconSize::Sm, PixelIconTone::Muted)
                    }
                }))
                .child(dynamic(move || {
                    label.get().map(|value| text(value).into_element())
                }))
                .child(props.children),
        )
}

/// Props for [`CollapsibleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CollapsibleContentProps {
    /// Additional classes for the padded inner body.
    pub content_class: Prop<Option<SharedString>>,
    /// The revealed content.
    pub children: Prop<Children>,
}

/// The content revealed by a [`Collapsible`].
#[component]
pub fn CollapsibleContent(props: CollapsibleContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<CollapsibleContext>();
    let open = context
        .as_ref()
        .map_or_else(|| computed(|| false), |context| context.open);
    let extra = props.content_class;
    view()
        .accessibility_elements_hidden(move || !open.get())
        .style_when(move || !open.get(), |style| style.hidden())
        .app_class(move || Some(cn([CONTENT, extra.get().as_deref().unwrap_or("")])))
        .child(
            view()
                .app_class(Some(SharedString::from(INNER)))
                .child(props.children),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Collapsible>();
    registry.register::<CollapsibleTrigger>();
    registry.register::<CollapsibleContent>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{ROOT} {TRIGGER} {CONTENT} {INNER} text-accent-foreground");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
