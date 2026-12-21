//! Shared ASCII menu rows and surfaces.

use nsh_base::{MenuItemElement, MenuSeparatorElement, menu_item, menu_separator};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::{matrix_check_well, matrix_radio_well};

pub(crate) const CONTENT: &str =
    "border border-border bg-popover font-mono text-popover-foreground";
pub(crate) const ITEMS: &str = "flex flex-col p-1";
const ITEM: &str = "flex w-full cursor-default flex-row items-center gap-2 rounded-none px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";
const DESTRUCTIVE: &str = "text-destructive hover:bg-destructive hover:text-background \
    focus:bg-destructive focus:text-background";
const INSET: &str = "pl-6";
const SEPARATOR: &str = "my-1 h-px bg-border";
const SHORTCUT: &str = "ml-auto font-mono text-[11px] font-bold text-muted-foreground";

/// How a menu action looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MenuItemVariant {
    /// The ordinary row.
    #[default]
    Default,
    /// A destructive action.
    Destructive,
}

pub(crate) fn content_class(extra: Option<&str>) -> SharedString {
    cn([CONTENT, extra.unwrap_or("")])
}

pub(crate) fn items_view(children: Prop<Children>) -> View {
    view()
        .app_class(Some(SharedString::from(ITEMS)))
        .child(children)
}

pub(crate) fn item_classes(inset: bool, variant: MenuItemVariant) -> SharedString {
    cn([
        ITEM,
        if inset { INSET } else { "" },
        if variant == MenuItemVariant::Destructive {
            DESTRUCTIVE
        } else {
            ""
        },
    ])
}

pub(crate) fn menu_item_row(
    disabled: Prop<bool>,
    inset: Prop<bool>,
    variant: MenuItemVariant,
) -> MenuItemElement {
    menu_item()
        .disabled(disabled)
        .app_class(move || Some(item_classes(inset.get(), variant)))
}

pub(crate) fn menu_separator_line() -> MenuSeparatorElement {
    menu_separator().app_class(Some(SharedString::from(SEPARATOR)))
}

pub(crate) fn menu_shortcut(keys: impl IntoReactive<SharedString>) -> Text {
    text(keys).app_class(Some(SharedString::from(SHORTCUT)))
}

pub(crate) fn check_indicator(checked: bool) -> AnyElement {
    if !Dialect::current().has_pixel() {
        return text(if checked { "[✓]" } else { "[ ]" }).into_element();
    }
    matrix_check_well(checked, false)
}

pub(crate) fn radio_indicator(selected: bool) -> AnyElement {
    if !Dialect::current().has_pixel() {
        return text(if selected { "[●]" } else { "[ ]" }).into_element();
    }
    matrix_radio_well(selected)
}

#[cfg(test)]
pub(crate) fn all_classes() -> SharedString {
    cn([
        CONTENT,
        ITEMS,
        ITEM,
        DESTRUCTIVE,
        INSET,
        SEPARATOR,
        SHORTCUT,
    ])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(super::all_classes().as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
