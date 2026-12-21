//! A nested ASCII menu on `nsh/base`'s native submenu behavior.

use nsh_base::{OpenChangeReason, SubmenuEvent as BaseSubmenuEvent, submenu as base_submenu};
use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use super::common::{self, MenuItemVariant};

/// Props for [`Submenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SubmenuProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// The visible row that opens the submenu.
    pub trigger: Prop<Option<Slot>>,
    /// Label used by the built-in ASCII trigger.
    pub label: Prop<Option<SharedString>>,
    /// Space between the parent menu and this popup.
    #[prop(default)]
    pub offset: Prop<Points>,
    /// Prevents opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The row that returns from a sheet presentation.
    pub back: Prop<Option<Slot>>,
    /// Rows and nested submenus.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// Events emitted by [`Submenu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubmenuEvent {
    /// The user opened or closed the submenu.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
}

/// Builds the base submenu element for every menu family wrapper.
pub(crate) fn submenu_element(
    props: SubmenuProps,
    on_open_change: impl Fn(bool, OpenChangeReason) + 'static,
) -> impl IntoElement {
    let SubmenuProps {
        open,
        trigger,
        label,
        offset,
        disabled,
        back,
        children,
    } = props;
    let trigger = if trigger.get_untracked().is_some() {
        trigger.place(|slot| slot).into_element()
    } else {
        view()
            .app_class(Some(common::item_classes(false, MenuItemVariant::Default)))
            .child(dynamic(move || {
                label
                    .get()
                    .or_else(|| Some(SharedString::from("More")))
                    .map(|label| text(label).into_element())
            }))
            .when(Dialect::current().has_pixel(), |v| {
                v.child(pixel_icon_inline(
                    "chevron-right",
                    PixelIconSize::Xs,
                    PixelIconTone::Muted,
                ))
            })
            .into_element()
    };
    let mut submenu = base_submenu()
        .open(open)
        .disabled(disabled)
        .offset(offset)
        .trigger(trigger)
        .on_open_change(move |event: &BaseSubmenuEvent| {
            let BaseSubmenuEvent::OpenChange(open, reason) = event;
            on_open_change(*open, *reason);
        });
    if back.get_untracked().is_some() {
        submenu = submenu.back(back.place(|slot| slot));
    }
    submenu.child(common::items_view(children))
}

/// A nested menu for a base-backed menu context.
#[component]
pub fn Submenu(props: SubmenuProps, cx: Scope<SubmenuEvent>) -> impl IntoElement {
    submenu_element(props, move |open, reason| {
        cx.emit(SubmenuEvent::OpenChange(open, reason));
    })
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Submenu>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = common::all_classes();
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
