//! ASCII disclosure sections on `nsh_base`'s accordion behavior.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const ITEM: &str = sx!["border-b", line, "last:border-b-0"];
const HEADER: &str = "flex";
const TRIGGER: &str = sx![
    "group flex flex-1 cursor-pointer items-center justify-between gap-3 py-3 text-left",
    mono,
    body,
    "font-bold",
    ink,
    hover_well,
    focus_ring,
    disabled_none,
    disabled_bg,
    disabled_ink,
];
const PANEL: &str = sx!["overflow-hidden", mono, body];
const INNER: &str = "pb-3";

/// Props for [`Accordion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionProps {
    /// Controlled values of open items.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Values open at first when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Allows several open items.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Allows the last open item to close in single mode.
    #[prop(default)]
    pub collapsible: Prop<bool>,
    /// Blocks every item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The items.
    pub children: Prop<Children>,
}

/// Events emitted by [`Accordion`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccordionEvent {
    /// The open values changed.
    #[args(value)]
    ValueChange(Vec<SharedString>),
}

/// A stack of expandable sections.
#[component]
pub fn Accordion(props: AccordionProps, cx: Scope<AccordionEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let change: Rc<dyn Fn(Vec<SharedString>)> = Rc::new(move |next: Vec<SharedString>| {
        if next.is_empty() && !props.multiple.get_untracked() && !props.collapsible.get_untracked()
        {
            return;
        }
        own.set(next.clone());
        cx.emit(AccordionEvent::ValueChange(next));
    });
    nsh_base::accordion()
        .value(move || value.get())
        .multiple(props.multiple)
        .disabled(props.disabled)
        .on_change(move |next: &Vec<SharedString>| change(next.clone()))
        .child(props.children)
}

/// Props for [`AccordionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionItemProps {
    /// Stable item identifier.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Blocks this item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Header and content.
    pub children: Prop<Children>,
}

/// One accordion section.
#[component]
pub fn AccordionItem(props: AccordionItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::accordion_item()
        .value(props.value)
        .disabled(props.disabled)
        .app_class(Some(SharedString::from(ITEM)))
        .child(props.children)
}

/// Props for [`AccordionTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionTriggerProps {
    /// The section title.
    pub label: Prop<Option<SharedString>>,
    /// Content after the title.
    pub children: Prop<Children>,
}

/// A button that expands or collapses one section.
#[component]
pub fn AccordionTrigger(props: AccordionTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    nsh_base::accordion_header()
        .app_class(Some(SharedString::from(HEADER)))
        .child(
            nsh_base::accordion_trigger()
                .accessibility_label(move || label.get())
                .app_class(Some(SharedString::from(TRIGGER)))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .when(Dialect::current().has_pixel(), |v| {
                            v.child(
                                view()
                                    .app_class(Some(SharedString::from(
                                        "group-aria-expanded:hidden",
                                    )))
                                    .child(pixel_icon_inline(
                                        "chevron-right",
                                        PixelIconSize::Sm,
                                        PixelIconTone::Muted,
                                    )),
                            )
                            .child(
                                view()
                                    .app_class(Some(SharedString::from(sx![
                                        "hidden group-aria-expanded:flex",
                                        signal_ink
                                    ])))
                                    .child(pixel_icon_inline(
                                        "chevron-down",
                                        PixelIconSize::Sm,
                                        PixelIconTone::Inherit,
                                    )),
                            )
                        })
                        .child(dynamic(move || {
                            label.get().map(|label| text(label).into_element())
                        }))
                        .child(props.children),
                ),
        )
}

/// Props for [`AccordionContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AccordionContentProps {
    /// Classes added to the padded content body.
    pub content_class: Prop<Option<SharedString>>,
    /// Panel content.
    pub children: Prop<Children>,
}

/// The content of one accordion section.
#[component]
pub fn AccordionContent(props: AccordionContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let extra = props.content_class;
    nsh_base::accordion_panel()
        .reveal(true)
        .app_class(Some(SharedString::from(PANEL)))
        .child(
            view()
                .app_class(move || Some(cn([INNER, extra.get().as_deref().unwrap_or("")])))
                .child(props.children),
        )
}

impl AccordionElement {
    /// `.multiple(true)`.
    pub fn allow_multiple(self) -> Self {
        self.multiple(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ITEM,
            HEADER,
            TRIGGER,
            PANEL,
            INNER,
            "group-aria-expanded:hidden",
            "hidden group-aria-expanded:flex text-accent-foreground",
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
