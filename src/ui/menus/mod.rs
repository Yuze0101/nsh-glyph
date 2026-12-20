//! Menus and option selection.

pub mod application_menu_bar;
pub mod combobox;
pub mod command;
pub mod common;
pub mod context_menu;
pub mod dropdown_menu;
pub mod menu_button;
pub mod menubar;
pub mod navigation_menu;
pub mod select;
pub mod submenu;

use nsh_core::prelude::*;

pub use application_menu_bar::{
    ApplicationMenuBar, ApplicationMenuBarElement, ApplicationMenuBarProps,
};
pub use combobox::{
    Combobox, ComboboxChip, ComboboxChipElement, ComboboxChipProps, ComboboxChips,
    ComboboxChipsElement, ComboboxChipsProps, ComboboxContent, ComboboxContentElement,
    ComboboxContentEvents, ComboboxContentProps, ComboboxElement, ComboboxEmpty,
    ComboboxEmptyElement, ComboboxEmptyProps, ComboboxEvents, ComboboxGroup, ComboboxGroupElement,
    ComboboxGroupLabel, ComboboxGroupLabelElement, ComboboxGroupLabelProps, ComboboxGroupProps,
    ComboboxItem, ComboboxItemElement, ComboboxItemProps, ComboboxLabel, ComboboxLabelElement,
    ComboboxLabelProps, ComboboxOption, ComboboxOptionElement, ComboboxOptionProps, ComboboxProps,
    ComboboxTrigger, ComboboxTriggerElement, ComboboxTriggerProps,
};
pub use command::{
    Command, CommandElement, CommandEmpty, CommandEmptyElement, CommandEmptyProps, CommandEvents,
    CommandHeading, CommandHeadingElement, CommandHeadingProps, CommandItemMeta, CommandProps,
    CommandRow, CommandRowElement, CommandRowProps, CommandSeparator, CommandSeparatorElement,
    CommandSeparatorProps, CommandShortcut, CommandShortcutElement, CommandShortcutProps,
};
pub use common::MenuItemVariant;
pub use context_menu::{
    ContextMenu, ContextMenuCheckboxItem, ContextMenuCheckboxItemElement,
    ContextMenuCheckboxItemEvent, ContextMenuCheckboxItemProps, ContextMenuElement,
    ContextMenuItem, ContextMenuItemElement, ContextMenuItemEvent, ContextMenuItemProps,
    ContextMenuLabel, ContextMenuLabelElement, ContextMenuLabelProps, ContextMenuProps,
    ContextMenuRadioItem, ContextMenuRadioItemElement, ContextMenuRadioItemEvent,
    ContextMenuRadioItemProps, ContextMenuSeparator, ContextMenuSeparatorElement,
    ContextMenuSeparatorProps, ContextMenuShortcut, ContextMenuShortcutElement,
    ContextMenuShortcutProps, ContextMenuSub, ContextMenuSubProps, ContextMenuTrigger,
    ContextMenuTriggerElement, ContextMenuTriggerProps,
};
pub use dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuCheckboxItemElement,
    DropdownMenuCheckboxItemEvent, DropdownMenuCheckboxItemProps, DropdownMenuContent,
    DropdownMenuContentElement, DropdownMenuContentProps, DropdownMenuElement, DropdownMenuEvent,
    DropdownMenuGroup, DropdownMenuGroupElement, DropdownMenuGroupProps, DropdownMenuItem,
    DropdownMenuItemElement, DropdownMenuItemEvent, DropdownMenuItemProps, DropdownMenuLabel,
    DropdownMenuLabelElement, DropdownMenuLabelProps, DropdownMenuProps, DropdownMenuRadioItem,
    DropdownMenuRadioItemElement, DropdownMenuRadioItemEvent, DropdownMenuRadioItemProps,
    DropdownMenuSeparator, DropdownMenuSeparatorElement, DropdownMenuSeparatorProps,
    DropdownMenuShortcut, DropdownMenuShortcutElement, DropdownMenuShortcutProps, DropdownMenuSub,
    DropdownMenuSubProps, DropdownMenuTrigger, DropdownMenuTriggerElement,
    DropdownMenuTriggerProps,
};
pub use menu_button::{
    MenuButton, MenuButtonElement, MenuButtonEvent, MenuButtonItem, MenuButtonProps,
};
pub use menubar::{
    Menubar, MenubarCheckboxItem, MenubarCheckboxItemElement, MenubarCheckboxItemEvent,
    MenubarCheckboxItemProps, MenubarElement, MenubarItem, MenubarItemElement, MenubarItemEvent,
    MenubarItemProps, MenubarLabel, MenubarLabelElement, MenubarLabelProps, MenubarMenu,
    MenubarMenuElement, MenubarMenuEvent, MenubarMenuProps, MenubarProps, MenubarRadioItem,
    MenubarRadioItemElement, MenubarRadioItemEvent, MenubarRadioItemProps, MenubarSeparator,
    MenubarSeparatorElement, MenubarSeparatorProps, MenubarShortcut, MenubarShortcutElement,
    MenubarShortcutProps, MenubarSub, MenubarSubProps,
};
pub use navigation_menu::{
    NavigationMenu, NavigationMenuContent, NavigationMenuContentElement,
    NavigationMenuContentProps, NavigationMenuElement, NavigationMenuEntry, NavigationMenuEvent,
    NavigationMenuItem, NavigationMenuItemElement, NavigationMenuItemProps, NavigationMenuLink,
    NavigationMenuLinkElement, NavigationMenuLinkProps, NavigationMenuList,
    NavigationMenuListElement, NavigationMenuListProps, NavigationMenuProps, NavigationMenuTrigger,
    NavigationMenuTriggerElement, NavigationMenuTriggerProps,
};
pub use nsh_base::{CommandGroup, CommandItem};
pub use select::{Select, SelectElement, SelectProps};
pub use select::{SelectEvents, SelectSize};
pub use submenu::{Submenu, SubmenuElement, SubmenuEvent, SubmenuProps};

/// An empty dropdown menu.
pub fn dropdown_menu() -> DropdownMenuElement {
    dropdown_menu::dropdown_menu()
}

/// A labelled dropdown trigger.
pub fn dropdown_menu_trigger(label: impl Into<SharedString>) -> DropdownMenuTriggerElement {
    dropdown_menu::dropdown_menu_trigger().label(Some(label.into()))
}

/// A native system menu button with a visible label.
pub fn menu_button(label: impl Into<SharedString>) -> MenuButtonElement {
    menu_button::menu_button().label(Some(label.into()))
}

/// A labelled nested submenu for a native menu context.
pub fn submenu(label: impl Into<SharedString>) -> SubmenuElement {
    submenu::submenu().label(Some(label.into()))
}

/// A dropdown action row.
pub fn dropdown_menu_item(label: impl Into<SharedString>) -> DropdownMenuItemElement {
    dropdown_menu::dropdown_menu_item().label(Some(label.into()))
}

/// A context menu.
pub fn context_menu() -> ContextMenuElement {
    context_menu::context_menu()
}

/// A context-menu action row.
pub fn context_menu_item(label: impl Into<SharedString>) -> ContextMenuItemElement {
    context_menu::context_menu_item().label(Some(label.into()))
}

/// A menubar.
pub fn menubar() -> MenubarElement {
    menubar::menubar()
}

/// A platform application menu bar with ascii defaults.
pub fn application_menu_bar() -> ApplicationMenuBarElement {
    application_menu_bar::application_menu_bar()
}

/// A titled menubar menu.
pub fn menubar_menu(label: impl Into<SharedString>) -> MenubarMenuElement {
    menubar::menubar_menu().label(Some(label.into()))
}

/// A menubar action row.
pub fn menubar_item(label: impl Into<SharedString>) -> MenubarItemElement {
    menubar::menubar_item().label(Some(label.into()))
}

/// A command palette over `items`.
pub fn command(items: Vec<CommandItem>) -> CommandElement {
    command::command().items(items)
}

/// A desktop navigation menu.
pub fn navigation_menu(items: Vec<NavigationMenuEntry>) -> NavigationMenuElement {
    navigation_menu::navigation_menu().items(items)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    application_menu_bar::register(registry);
    combobox::register(registry);
    command::register(registry);
    context_menu::register(registry);
    dropdown_menu::register(registry);
    menu_button::register(registry);
    menubar::register(registry);
    navigation_menu::register(registry);
    select::register(registry);
    submenu::register(registry);
}
