//! Rich hover preview cards.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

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

/// Props for [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open at first when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Pointer open delay.
    #[prop(default = 600.0)]
    pub open_delay: Prop<f64>,
    /// Pointer close delay.
    #[prop(default = 300.0)]
    pub close_delay: Prop<f64>,
    /// Side of the trigger.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default)]
    pub align: Prop<Align>,
    /// Gap from the trigger.
    #[prop(default = 4.0)]
    pub offset: Prop<f32>,
    /// The previewed element.
    pub trigger: Prop<Option<Slot>>,
    /// Popup content.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoverCardEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// A rich preview card.
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<HoverCardEvent>) -> impl IntoElement {
    nsh_base::hover_card()
        .open(props.open)
        .default_open(props.default_open)
        .open_delay(props.open_delay)
        .close_delay(props.close_delay)
        .placement(props.placement)
        .align(props.align)
        .offset(move || Points(props.offset.get()))
        .popup_class(Some(SharedString::from(POPUP)))
        .on_open_change(move |event: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::OpenChange(open, _) = event {
                cx.emit(HoverCardEvent::OpenChange(*open));
            }
        })
        .trigger(props.trigger.place(|trigger| trigger))
        .child(props.children)
}

/// Props for content-only hover-card parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// Props for labeled hover-card parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardTitleProps {
    /// The text to show.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// The content box of a hover card.
#[component]
pub fn HoverCardContent(props: HoverCardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// A hover-card heading block.
#[component]
pub fn HoverCardHeader(props: HoverCardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// A hover-card title.
#[component]
pub fn HoverCardTitle(props: HoverCardTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.text;
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || title.get().map(|t| text(t).into_element())))
        .child(props.children)
}

/// A hover-card description.
#[component]
pub fn HoverCardDescription(props: HoverCardTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let description = props.text;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            description.get().map(|t| text(t).into_element())
        }))
        .child(props.children)
}

/// A hover-card footer row.
#[component]
pub fn HoverCardFooter(props: HoverCardPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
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
    registry.register::<HoverCard>();
    registry.register::<HoverCardContent>();
    registry.register::<HoverCardHeader>();
    registry.register::<HoverCardTitle>();
    registry.register::<HoverCardDescription>();
    registry.register::<HoverCardFooter>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([POPUP, CONTENT, HEADER, TITLE, DESCRIPTION, FOOTER]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
