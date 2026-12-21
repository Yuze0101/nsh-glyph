//! ASCII pagination on `nsh/base`'s page behavior.

use nsh_base::{PaginationItemKind, PaginationItemState};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex flex-row flex-wrap items-center gap-2 font-mono";
const ITEM: &str = "inline-flex h-8 min-w-8 shrink-0 cursor-pointer items-center justify-center \
    rounded-none border border-border bg-card px-2 font-mono text-[13px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary \
    hover:text-foreground disabled:pointer-events-none disabled:border-border disabled:bg-muted \
    disabled:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const LINK_ACTIVE: &str = "border-primary bg-primary text-primary-foreground";
const ELLIPSIS: &str = "font-mono text-[11px] text-muted-foreground";

/// Props for [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    /// Current page from 1.
    #[prop(default = 1)]
    pub page: Prop<u32>,
    /// Total number of pages.
    #[prop(default = 1)]
    pub total_pages: Prop<u32>,
    /// Maximum number of page slots shown.
    #[prop(default = 5)]
    pub visible_pages: Prop<u32>,
    /// Shows only previous, children and next.
    #[prop(default)]
    pub compact: Prop<bool>,
    /// Disables every item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken navigation label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content placed between the page list and next.
    pub children: Prop<Children>,
}

/// Events emitted by [`Pagination`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    /// The requested page.
    #[args(page)]
    Change(u32),
}

fn item_classes() -> SharedString {
    SharedString::from(ITEM)
}

fn pagination_glyph(
    name: &'static str,
    glyph: &'static str,
    size: PixelIconSize,
    tone: PixelIconTone,
) -> AnyElement {
    if Dialect::current().has_pixel() {
        pixel_icon_inline(name, size, tone)
    } else {
        text(glyph)
            .accessibility_elements_hidden(true)
            .into_element()
    }
}

fn render_pagination_item(item: &PaginationItemState) -> AnyElement {
    match item.kind {
        PaginationItemKind::Previous => pagination_glyph(
            "chevron-left",
            "‹",
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ),
        PaginationItemKind::Next => pagination_glyph(
            "chevron-right",
            "›",
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ),
        PaginationItemKind::Page => text(item.page.to_string()).into_element(),
        PaginationItemKind::Ellipsis => text("…").into_element(),
    }
}

/// A row of one-based page controls.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    nsh_base::pagination()
        .page(props.page)
        .total_pages(props.total_pages)
        .visible_pages(props.visible_pages)
        .compact(props.compact)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .previous_accessibility_label(Some(SharedString::from("Previous page")))
        .next_accessibility_label(Some(SharedString::from("Next page")))
        .item_class(Some(item_classes()))
        .render_item(move |item: &PaginationItemState| render_pagination_item(item))
        .on_change(move |page: &u32| cx.emit(PaginationEvent::Change(*page)))
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// Props for pagination presentation parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`PaginationLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationLinkProps {
    /// Visible and spoken label.
    pub label: Prop<Option<SharedString>>,
    /// Whether it is the current page.
    #[prop(default)]
    pub active: Prop<bool>,
    /// Blocks the press.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Events emitted by [`PaginationLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationLinkEvent {
    /// The link was pressed.
    Press,
}

/// A presentational pagination row for custom compositions.
#[component]
pub fn PaginationContent(props: PaginationPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Navigation)
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// One item in a custom pagination row.
#[component]
pub fn PaginationItem(props: PaginationPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().child(props.children)
}

/// A custom page control.
#[component]
pub fn PaginationLink(
    props: PaginationLinkProps,
    cx: Scope<PaginationLinkEvent>,
) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .focusable(move || !props.disabled.get())
        .cursor_pointer()
        .label(move || label.get().unwrap_or_default())
        .app_class(move || {
            Some(cn([
                ITEM,
                if props.active.get() { LINK_ACTIVE } else { "" },
            ]))
        })
        .on_press(move || cx.emit(PaginationLinkEvent::Press))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// A previous-page affordance.
#[component]
pub fn PaginationPrevious(props: PaginationLinkProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .focusable(move || !props.disabled.get())
        .app_class(Some(item_classes()))
        .flex_row()
        .gap_1()
        .child(pagination_glyph(
            "chevron-left",
            "‹",
            PixelIconSize::Xs,
            PixelIconTone::Inherit,
        ))
        .child(text(move || {
            label.get().unwrap_or_else(|| SharedString::from("Prev"))
        }))
        .child(props.children)
}

/// A next-page affordance.
#[component]
pub fn PaginationNext(props: PaginationLinkProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .focusable(move || !props.disabled.get())
        .app_class(Some(item_classes()))
        .flex_row()
        .gap_1()
        .child(text(move || {
            label.get().unwrap_or_else(|| SharedString::from("Next"))
        }))
        .child(pagination_glyph(
            "chevron-right",
            "›",
            PixelIconSize::Xs,
            PixelIconTone::Inherit,
        ))
        .child(props.children)
}

/// An ellipsis between page runs.
#[component]
pub fn PaginationEllipsis(_props: PaginationPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(ELLIPSIS)))
        .child(pagination_glyph(
            "more-horizontal",
            "…",
            PixelIconSize::Sm,
            PixelIconTone::Muted,
        ))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Pagination>();
    registry.register::<PaginationContent>();
    registry.register::<PaginationItem>();
    registry.register::<PaginationLink>();
    registry.register::<PaginationPrevious>();
    registry.register::<PaginationNext>();
    registry.register::<PaginationEllipsis>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{ROOT} {ITEM} {LINK_ACTIVE} {ELLIPSIS}");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
