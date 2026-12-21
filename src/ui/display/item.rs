//! Dense structured list rows.

use nsh_core::prelude::*;

use crate::cn::cn;

const GROUP: &str = "flex flex-col";
const ITEM: &str = "flex w-full min-w-0 flex-row items-center border-border";
const ITEM_ROW: &str = "border-b border-l-2 border-l-transparent bg-background";
const ITEM_CARD: &str = "border border-l-2 border-l-transparent bg-card";
const ITEM_DEFAULT: &str = "gap-3 px-3 py-2.5";
const ITEM_COMPACT: &str = "gap-2 px-2 py-1.5";
const ITEM_SELECTED: &str = "bg-secondary border-l-2 border-l-primary";
const ITEM_DISABLED: &str = "bg-muted text-muted-foreground";
const ITEM_PRESSABLE: &str = "cursor-pointer hover:border-l-2 hover:border-l-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const MEDIA: &str = "flex shrink-0 items-center justify-center border border-border bg-card \
    font-mono text-[11px] font-bold";
const MEDIA_DEFAULT: &str = "size-9";
const MEDIA_COMPACT: &str = "size-7";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-1";
const TITLE: &str = "min-w-0 font-mono text-[13px] font-bold text-foreground";
const DESCRIPTION: &str = "min-w-0 font-mono text-[13px] leading-relaxed text-muted-foreground";
const TRUNCATE: &str = "min-w-0 truncate";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-2";
const SEPARATOR: &str = "h-px w-full bg-border";
const HEADER: &str = "flex flex-row items-center gap-2 text-[11px] font-bold \
    text-muted-foreground";
const FOOTER: &str = "flex flex-row flex-wrap items-center gap-2 pt-1";

/// The visual container of an [`Item`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ItemVariant {
    /// A row in a list group.
    #[default]
    Row,
    /// A compact standalone card.
    Card,
}

/// The vertical density of an [`Item`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ItemDensity {
    /// The standard row rhythm.
    #[default]
    Default,
    /// Tighter padding for pickers and sidebars.
    Compact,
}

#[derive(Clone, Copy)]
struct ItemContext {
    density: Prop<ItemDensity>,
}

/// Props for [`Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// Row or standalone card.
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// Standard or compact insets.
    #[prop(default)]
    pub density: Prop<ItemDensity>,
    /// Makes the item a keyboard-operable button that emits `onPress`.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Draws the selected row state.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Dims the row and marks it unavailable for interaction styling.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken name when the item is pressable and its content is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The row's media, content and actions.
    pub children: Prop<Children>,
}

/// Events emitted by [`Item`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemEvent {
    /// The pressable item was activated by pointer or keyboard.
    Press,
}

/// Props for content-only item parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemPartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`ItemTitle`] and [`ItemDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemTextProps {
    /// Text content.
    pub text: Prop<Option<SharedString>>,
    /// Cuts the text to one line with an ellipsis.
    #[prop(default)]
    pub truncate: Prop<bool>,
    /// Clamps the text to this many lines; 0 leaves it unclamped.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// A list of structured rows.
#[component]
pub fn ItemGroup(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

/// One structured row or selectable card.
#[component]
pub fn Item(props: ItemProps, cx: Scope<ItemEvent>) -> impl IntoElement {
    provide_context(ItemContext {
        density: props.density,
    });
    let pressable = props.pressable;
    view()
        .role(move || {
            if pressable.get() {
                AccessibilityRole::Button
            } else {
                AccessibilityRole::Group
            }
        })
        .optional_label(props.accessibility_label)
        .disabled(move || props.disabled.get())
        .focusable(move || props.pressable.get() && !props.disabled.get())
        .accessibility_state(move || AccessibilityState {
            selected: props.selected.get(),
            disabled: props.disabled.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            Some(cn([
                ITEM,
                match props.variant.get() {
                    ItemVariant::Row => ITEM_ROW,
                    ItemVariant::Card => ITEM_CARD,
                },
                match props.density.get() {
                    ItemDensity::Default => ITEM_DEFAULT,
                    ItemDensity::Compact => ITEM_COMPACT,
                },
                if props.selected.get() {
                    ITEM_SELECTED
                } else {
                    ""
                },
                if props.disabled.get() {
                    ITEM_DISABLED
                } else {
                    ""
                },
                if props.pressable.get() && !props.disabled.get() {
                    ITEM_PRESSABLE
                } else {
                    ""
                },
            ]))
        })
        .on_press(move |_: &()| {
            if props.pressable.get_untracked() && !props.disabled.get_untracked() {
                cx.emit(ItemEvent::Press);
            }
        })
        .child(props.children)
}

/// A square leading media slot.
#[component]
pub fn ItemMedia(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let density = use_context::<ItemContext>().map(|context| context.density);
    view()
        .app_class(move || {
            let size = match density.map(|density| density.get()) {
                Some(ItemDensity::Compact) => MEDIA_COMPACT,
                _ => MEDIA_DEFAULT,
            };
            Some(cn([MEDIA, size]))
        })
        .child(props.children)
}

/// The row's text content.
#[component]
pub fn ItemContent(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(props.children)
}

/// The row's primary text.
#[component]
pub fn ItemTitle(props: ItemTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            label.get().map(|value| {
                let mut node = text(value);
                if props.truncate.get() {
                    node = node.app_class(Some(SharedString::from(TRUNCATE)));
                }
                if props.max_lines.get() > 0 {
                    let lines = props.max_lines;
                    node = node.number_of_lines(move || lines.get());
                }
                node.into_element()
            })
        }))
        .child(props.children)
}

/// The row's secondary text.
#[component]
pub fn ItemDescription(props: ItemTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            label.get().map(|value| {
                let mut node = text(value);
                if props.truncate.get() {
                    node = node.app_class(Some(SharedString::from(TRUNCATE)));
                }
                if props.max_lines.get() > 0 {
                    let lines = props.max_lines;
                    node = node.number_of_lines(move || lines.get());
                }
                node.into_element()
            })
        }))
        .child(props.children)
}

/// Trailing actions.
#[component]
pub fn ItemActions(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ACTIONS)))
        .child(props.children)
}

/// A divider between rows.
#[component]
pub fn ItemSeparator(_props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(SEPARATOR)))
}

/// A heading above a row or group of rows.
#[component]
pub fn ItemHeader(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// Secondary metadata below a row's content.
#[component]
pub fn ItemFooter(props: ItemPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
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
    registry.register::<ItemGroup>();
    registry.register::<Item>();
    registry.register::<ItemMedia>();
    registry.register::<ItemContent>();
    registry.register::<ItemTitle>();
    registry.register::<ItemDescription>();
    registry.register::<ItemActions>();
    registry.register::<ItemSeparator>();
    registry.register::<ItemHeader>();
    registry.register::<ItemFooter>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{GROUP} {ITEM} {ITEM_ROW} {ITEM_CARD} {ITEM_DEFAULT} {ITEM_COMPACT} {ITEM_SELECTED} \
             {ITEM_DISABLED} {ITEM_PRESSABLE} {MEDIA} {MEDIA_DEFAULT} {MEDIA_COMPACT} {CONTENT} \
             {TITLE} {DESCRIPTION} {TRUNCATE} {ACTIONS} {SEPARATOR} {HEADER} {FOOTER}"
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
