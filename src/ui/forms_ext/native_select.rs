//! A native-behaving select for compact option lists.

use nsh_base::SelectItem;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::Refusal;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "relative inline-flex w-full min-w-40 items-center";
const TRIGGER: &str = "flex h-9 w-full items-center justify-between border border-input \
    bg-card px-3 font-mono text-[13px] font-bold text-foreground \
    focus-within:border-ring focus-within:ring-2 focus-within:ring-ring \
    disabled:pointer-events-none disabled:border-border disabled:bg-muted \
    disabled:text-muted-foreground";
const INVALID: &str =
    "border-destructive focus-within:border-destructive focus-within:ring-destructive";
const INVALID_INK: &str =
    "border-destructive focus-within:border-destructive focus-within:ring-destructive";
const POPUP: &str = "min-w-48 border border-border bg-popover p-1 font-mono text-[13px] \
    text-popover-foreground";
const OPTION: &str = "flex w-full items-center px-2 py-1.5 text-[13px] \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:bg-muted disabled:text-muted-foreground";
const GROUP: &str = "px-2 py-1 text-[11px] font-bold \
    text-muted-foreground";

/// Props for [`NativeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeSelectProps {
    /// Values and titles.
    #[prop(default)]
    pub options: Prop<Vec<SelectItem>>,
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The selected value fails the app's checks.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Compact height and text.
    #[prop(default)]
    pub size: Prop<NativeSelectSize>,
}

/// The size of a [`NativeSelect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum NativeSelectSize {
    /// Standard.
    #[default]
    Md,
    /// Compact.
    Sm,
}

/// Events emitted by [`NativeSelect`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeSelectEvent {
    /// The selected value changed.
    #[args(value)]
    Change(SharedString),
}

/// A compact select on native list behavior.
#[component]
pub fn NativeSelect(props: NativeSelectProps, cx: Scope<NativeSelectEvent>) -> impl IntoElement {
    let options = props.options;
    let own = signal(
        props
            .default_value
            .get_untracked()
            .or_else(|| {
                options
                    .get_untracked()
                    .first()
                    .map(|item| item.value.clone())
            })
            .unwrap_or_default(),
    );
    let shown = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let title = computed(move || {
        let selected = shown.get();
        options
            .get()
            .into_iter()
            .find(|item| item.value == selected)
            .map(|item| item.title)
            .unwrap_or_default()
    });
    let refusal = Refusal::new();
    refusal.watch(move || props.invalid.get());
    let trigger = view()
        .app_class(move || {
            let invalid = props.invalid.get();
            let state = if invalid {
                if refusal.heating() {
                    INVALID_INK
                } else {
                    INVALID
                }
            } else {
                ""
            };
            let nudge = if invalid { refusal.nudge() } else { "" };
            Some(cn([
                TRIGGER,
                if props.size.get() == NativeSelectSize::Sm {
                    "h-8 text-[11px]"
                } else {
                    ""
                },
                state,
                nudge,
            ]))
        })
        .child(text(title))
        .when(Dialect::current().has_pixel(), |v| {
            v.child(pixel_icon_inline(
                "chevron-down",
                PixelIconSize::Sm,
                PixelIconTone::Muted,
            ))
        });
    nsh_base::select()
        .items(options)
        .value(move || Some(shown.get()))
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .on_change(move |value: &Option<SharedString>| {
            if let Some(value) = value {
                own.set(value.clone());
                cx.emit(NativeSelectEvent::Change(value.clone()));
            }
        })
        .app_class(Some(SharedString::from(ROOT)))
        .popup_class(Some(SharedString::from(POPUP)))
        .item_class(Some(SharedString::from(OPTION)))
        .group_class(Some(SharedString::from(GROUP)))
        .trigger(trigger)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<NativeSelect>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {ROOT} {TRIGGER} {INVALID} {INVALID_INK} {POPUP} {OPTION} {GROUP}",
            "", ""
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
