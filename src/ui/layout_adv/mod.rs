//! Advanced layout and pane components.

pub mod carousel;
pub mod resizable;
pub mod scroll_area;
pub mod scrollbar;
pub mod sidebar;
pub mod split_view;

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

pub use carousel::{
    Carousel, CarouselContent, CarouselContentElement, CarouselContentProps, CarouselControlProps,
    CarouselElement, CarouselEvent, CarouselItem, CarouselItemElement, CarouselItemProps,
    CarouselNext, CarouselNextElement, CarouselOrientation, CarouselPagination,
    CarouselPaginationElement, CarouselPaginationItem, CarouselPaginationItemElement,
    CarouselPaginationItemProps, CarouselPaginationProps, CarouselPrevious,
    CarouselPreviousElement, CarouselProps,
};
pub use nsh_base::{
    ColumnVisibility, ScrollbarEntrance, ScrollbarMode, ScrollbarMotion, ScrollbarTarget,
};
pub use resizable::{
    ResizableHandle, ResizableHandleElement, ResizableHandleEvent, ResizableHandleProps,
    ResizableOrientation, ResizablePanel, ResizablePanelElement, ResizablePanelEvent,
    ResizablePanelGroup, ResizablePanelGroupElement, ResizablePanelGroupEvent,
    ResizablePanelGroupProps, ResizablePanelHandleContext, ResizablePanelProps,
};
pub use scroll_area::{ScrollArea, ScrollAreaElement, ScrollAreaOrientation, ScrollAreaProps};
pub use scrollbar::{ScrollBar, Scrollbar, ScrollbarElement, ScrollbarOrientation, ScrollbarProps};
pub use sidebar::{
    Sidebar, SidebarContent, SidebarContentElement, SidebarElement, SidebarFooter,
    SidebarFooterElement, SidebarGroup, SidebarGroupContent, SidebarGroupContentElement,
    SidebarGroupElement, SidebarGroupLabel, SidebarGroupLabelElement, SidebarGroupLabelProps,
    SidebarHeader, SidebarHeaderElement, SidebarInset, SidebarInsetElement, SidebarMenu,
    SidebarMenuButton, SidebarMenuButtonElement, SidebarMenuButtonEvent, SidebarMenuButtonProps,
    SidebarMenuElement, SidebarMenuItem, SidebarMenuItemElement, SidebarPartProps, SidebarProvider,
    SidebarProviderElement, SidebarSeparator, SidebarSeparatorElement, SidebarTrigger,
    SidebarTriggerElement,
};
pub use split_view::{SplitView, SplitViewElement, SplitViewEvent, SplitViewProps};

/// A carousel starting at `default_index`.
pub fn carousel(default_index: u32) -> CarouselElement {
    carousel::carousel().default_index(default_index)
}

/// An empty carousel content track.
pub fn carousel_content() -> CarouselContentElement {
    carousel::carousel_content()
}

/// One carousel slide.
pub fn carousel_item(accessibility_label: impl Into<SharedString>) -> CarouselItemElement {
    carousel::carousel_item().accessibility_label(Some(accessibility_label.into()))
}

/// A previous-slide control.
pub fn carousel_previous() -> CarouselPreviousElement {
    carousel::carousel_previous()
        .accessibility_label(Some(SharedString::from("Previous slide")))
        .child(pixel_icon_inline(
            "chevron-left",
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ))
}

/// A next-slide control.
pub fn carousel_next() -> CarouselNextElement {
    carousel::carousel_next()
        .accessibility_label(Some(SharedString::from("Next slide")))
        .child(pixel_icon_inline(
            "chevron-right",
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ))
}

/// A carousel pagination row.
pub fn carousel_pagination() -> CarouselPaginationElement {
    carousel::carousel_pagination()
}

/// One carousel pagination item.
pub fn carousel_pagination_item(index: u32) -> CarouselPaginationItemElement {
    carousel::carousel_pagination_item()
        .index(index)
        .accessibility_label(Some(SharedString::from(format!("Slide {}", index + 1))))
        .child(text((index + 1).to_string()))
}

/// A horizontal resizable panel group.
pub fn resizable_panel_group() -> ResizablePanelGroupElement {
    resizable::resizable_panel_group()
}

/// One resizable panel.
pub fn resizable_panel() -> ResizablePanelElement {
    resizable::resizable_panel()
}

/// A standalone resize handle.
pub fn resizable_handle() -> ResizableHandleElement {
    resizable::resizable_handle()
}

/// A vertical native scroll region.
pub fn scroll_area() -> ScrollAreaElement {
    scroll_area::scroll_area()
}

/// A square scroll bar.
pub fn scrollbar() -> ScrollbarElement {
    scrollbar::scrollbar()
}

/// A native split view with ASCII chrome.
pub fn split_view() -> SplitViewElement {
    split_view::split_view()
}

/// A sidebar root.
pub fn sidebar() -> SidebarElement {
    sidebar::sidebar()
}

/// A sidebar header.
pub fn sidebar_header() -> SidebarHeaderElement {
    sidebar::sidebar_header()
}

/// The scrollable sidebar content.
pub fn sidebar_content() -> SidebarContentElement {
    sidebar::sidebar_content()
}

/// A sidebar group.
pub fn sidebar_group() -> SidebarGroupElement {
    sidebar::sidebar_group()
}

/// A sidebar group label.
pub fn sidebar_group_label(label: impl Into<SharedString>) -> SidebarGroupLabelElement {
    sidebar::sidebar_group_label().label(Some(label.into()))
}

/// A sidebar menu.
pub fn sidebar_menu() -> SidebarMenuElement {
    sidebar::sidebar_menu()
}

/// One sidebar menu item.
pub fn sidebar_menu_item() -> SidebarMenuItemElement {
    sidebar::sidebar_menu_item()
}

/// A sidebar menu button.
pub fn sidebar_menu_button(label: impl Into<SharedString>) -> SidebarMenuButtonElement {
    sidebar::sidebar_menu_button().label(Some(label.into()))
}

/// A sidebar footer.
pub fn sidebar_footer() -> SidebarFooterElement {
    sidebar::sidebar_footer()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    carousel::register(registry);
    resizable::register(registry);
    scroll_area::register(registry);
    scrollbar::register(registry);
    sidebar::register(registry);
    split_view::register(registry);
}
