//! Anchored popover surfaces, composed of a root and its parts.

use nsh_base::PopoverEvent as BasePopoverEvent;
use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::style::sx;
use crate::ui::overlays::modal::OpenContext;

const POPUP: &str = sx!["z-50 w-72 border", line, popover_bg, mono, popover_ink];
const CONTENT: &str = "flex flex-col gap-3 p-4";
const HEADER: &str = "flex flex-col gap-1";
const TITLE: &str = sx![mono, body, "font-bold"];
const DESCRIPTION: &str = sx![body, "leading-relaxed", muted_ink];
const FOOTER: &str = sx![
    "flex flex-row items-center justify-end gap-2 border-t",
    line,
    "pt-3"
];

/// The state a popover's parts share.
#[derive(Clone)]
struct PopoverContext {
    open: OpenContext,
    anchor: ElementRef,
    placement: Prop<Placement>,
    align: Prop<Align>,
    offset: Prop<f32>,
    margin: Prop<f32>,
    content_class: Prop<Option<SharedString>>,
    close_on_escape: Prop<bool>,
    close_on_press_outside: Prop<bool>,
}

/// Props for [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open at first when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The side of the anchor.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap from the anchor.
    #[prop(default = 4.0)]
    pub offset: Prop<f32>,
    /// Distance kept from the safe area's edges.
    #[prop(default)]
    pub margin: Prop<f32>,
    /// State shared with [`PopoverTrigger`] and [`PopoverContent`].
    pub children: Prop<Children>,
}

/// Events emitted by [`Popover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
    /// The popup is shown and its content rendered.
    Open,
    /// The popup left after closing.
    Close,
    /// The user tried to dismiss it.
    Cancel,
    /// The popup was placed.
    #[args(placement, bounds, available)]
    Position(Placement, Bounds<Points>, Size<Points>),
}

/// An ASCII-surfaced popover: the root of a `PopoverTrigger` and `PopoverContent`.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let anchor = element_ref();
    let open = OpenContext::new(props.open, props.default_open, move |next| {
        cx.emit(PopoverEvent::OpenChange(next))
    });
    provide_context(PopoverContext {
        open: open.clone(),
        anchor,
        placement: props.placement,
        align: props.align,
        offset: props.offset,
        margin: props.margin,
        content_class: Prop::new(None),
        close_on_escape: Prop::new(true),
        close_on_press_outside: Prop::new(true),
    });
    open.provide();
    view().child(props.children)
}

/// Props for [`PopoverTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverTriggerProps {
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Spoken name, when the label is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Blocks toggling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The trigger's content.
    pub children: Prop<Children>,
}

/// The element that opens and closes a [`Popover`].
#[component]
pub fn PopoverTrigger(props: PopoverTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<PopoverContext>().expect("PopoverTrigger must be inside a Popover");
    let state = context.open.clone();
    let disabled = props.disabled;
    let expanded = {
        let state = state.clone();
        move || state.get()
    };
    let anchor = context.anchor;
    let state = context.open.clone();
    let toggle = {
        let state = state.clone();
        move || state.set(!state.get())
    };
    view()
        .role(AccessibilityRole::Button)
        .optional_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
        })
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(expanded()),
            has_popup: true,
            ..AccessibilityState::default()
        })
        .cursor_pointer()
        .element_ref(&anchor)
        .on_press(move |_: &()| toggle())
        .child(dynamic(move || {
            props.label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Props for [`PopoverContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverContentProps {
    /// Extra classes for the popup surface.
    pub content_class: Prop<Option<SharedString>>,
    /// The panel's content.
    pub children: Prop<Children>,
}

/// The padded content of a popover.
#[component]
pub fn PopoverContent(props: PopoverContentProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let context = use_context::<PopoverContext>().expect("PopoverContent must be inside a Popover");
    let anchor = context.anchor;
    let extra = props.content_class;
    let trigger_context = context.clone();
    let popup_class = move || {
        Some(cn([
            POPUP,
            extra.get().as_deref().unwrap_or(""),
            trigger_context.content_class.get().as_deref().unwrap_or(""),
        ]))
    };
    nsh_base::popover()
        .open({
            let state = context.open.clone();
            move || Some(state.get())
        })
        .default_open(false)
        .placement(context.placement)
        .align(context.align)
        .offset(move || Points(context.offset.get()))
        .margin(move || Points(context.margin.get()))
        .anchor(move || Option::<ElementTarget>::from(anchor))
        .close_on_escape(context.close_on_escape)
        .close_on_press_outside(context.close_on_press_outside)
        .popup_class(popup_class)
        .on_open_change({
            let state = context.open.clone();
            move |event: &BasePopoverEvent| {
                if let BasePopoverEvent::OpenChange(open, _) = event {
                    state.set(*open);
                }
            }
        })
        .on_open(move || cx.emit(PopoverEvent::Open))
        .on_close(move || cx.emit(PopoverEvent::Close))
        .on_cancel(move || cx.emit(PopoverEvent::Cancel))
        .on_position(move |event: &BasePopoverEvent| {
            if let BasePopoverEvent::Position(placement, bounds, available) = event {
                cx.emit(PopoverEvent::Position(*placement, *bounds, *available));
            }
        })
        .child(
            view()
                .app_class(move || Some(cn([CONTENT, extra.get().as_deref().unwrap_or("")])))
                .child(props.children),
        )
}

/// Props for content-only popover parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`PopoverTitle`] and [`PopoverDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverTitleProps {
    /// The text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A popover heading block.
#[component]
pub fn PopoverHeader(props: PopoverPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// A popover title.
#[component]
pub fn PopoverTitle(props: PopoverTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.text;
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            title.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A muted popover description.
#[component]
pub fn PopoverDescription(props: PopoverTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let description = props.text;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            description.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A popover footer row.
#[component]
pub fn PopoverFooter(props: PopoverPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Popover>();
    registry.register::<PopoverTrigger>();
    registry.register::<PopoverContent>();
    registry.register::<PopoverHeader>();
    registry.register::<PopoverTitle>();
    registry.register::<PopoverDescription>();
    registry.register::<PopoverFooter>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            super::POPUP,
            super::CONTENT,
            super::HEADER,
            super::TITLE,
            super::DESCRIPTION,
            super::FOOTER,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
