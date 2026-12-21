//! An ASCII select on `nsh/base`'s native option list, composed of a root and its parts.
//!
//! Put `SelectTrigger` and `SelectContent` inside `Select`. The trigger registers its size,
//! state and label with the root, and the content draws the field and its list: `nsh/base`
//! owns the opening, the keyboard and the choice. `SelectItem`, `SelectGroup` and
//! `SelectLabel` register the rows and their sections.

use nsh_base::{
    SelectEntry, SelectEvent as BaseSelectEvent, SelectItem as BaseItem, SelectValue as BaseValue,
};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::matrix_radio_well;
use crate::ui::foundation::motion::Refusal;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::overlays::modal::OpenContext;

const TRIGGER: &str = "flex w-full items-center justify-between gap-2 border \
    border-input bg-card px-3 font-mono text-[13px] font-bold \
    text-foreground outline-none focus-visible:border-ring focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:border-border \
    disabled:bg-muted disabled:text-muted-foreground";
const INVALID: &str = "border-destructive focus-visible:ring-destructive";
const INVALID_INK: &str =
    "border-destructive focus-visible:border-destructive focus-visible:ring-destructive";
const PLACEHOLDER: &str = "text-muted-foreground";
const CONTENT: &str = "border border-border bg-popover font-mono text-[13px] \
    text-popover-foreground";
const LIST: &str = "p-1";
const ITEM: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";
const GROUP: &str = "px-2 py-1.5 font-mono text-[11px] font-bold \
    text-muted-foreground";

/// Trigger size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SelectSize {
    /// Compact.
    Sm,
    /// Standard.
    #[default]
    Md,
    /// Prominent.
    Lg,
}

impl SelectSize {
    fn height(self) -> &'static str {
        match self {
            SelectSize::Sm => "h-8",
            SelectSize::Md => "h-9",
            SelectSize::Lg => "h-10",
        }
    }
}

fn trigger_classes(
    size: SelectSize,
    placeholder: bool,
    invalid: bool,
    heating: bool,
) -> SharedString {
    cn([
        TRIGGER,
        size.height(),
        if placeholder { PLACEHOLDER } else { "" },
        if invalid {
            if heating { INVALID_INK } else { INVALID }
        } else {
            ""
        },
    ])
}

/// The look a `SelectTrigger` registers for the content to draw.
#[derive(Clone, Debug)]
struct TriggerLook {
    size: SelectSize,
    invalid: bool,
    label: Option<SharedString>,
}

/// A registered choice.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RegisteredItem {
    value: SharedString,
    title: SharedString,
    disabled: bool,
    group: Option<SharedString>,
}

/// The items a root's `SelectItem` parts register.
#[derive(Clone)]
struct ItemRegistry {
    items: Signal<Vec<RegisteredItem>>,
}

impl ItemRegistry {
    fn register(&self, item: RegisteredItem) {
        self.items.update(
            |list| match list.iter().position(|found| found.value == item.value) {
                Some(at) => list[at] = item,
                None => list.push(item),
            },
        );
    }

    fn unregister(&self, value: &SharedString) {
        self.items.update(|list| {
            list.retain(|found| found.value != *value);
        });
    }
}

#[derive(Clone)]
struct SelectGroupContext {
    label: Signal<Option<SharedString>>,
}

/// The state a select's parts share.
#[derive(Clone)]
struct SelectContext {
    open: OpenContext,
    value: Prop<BaseValue>,
    owned: Signal<Option<SharedString>>,
    registry: ItemRegistry,
    prompt: Signal<Option<SharedString>>,
    disabled: Prop<bool>,
    look: Signal<Option<TriggerLook>>,
    refusal: Refusal,
}

impl SelectContext {
    fn current(&self) -> Option<SharedString> {
        match self.value.get() {
            BaseValue::Uncontrolled => self.owned.get(),
            BaseValue::Controlled(value) => value,
        }
    }

    fn set_value(&self, value: Option<SharedString>) {
        if self.value.get_untracked() == BaseValue::Uncontrolled {
            self.owned.set(value);
        }
    }

    fn title(&self) -> Option<SharedString> {
        let current = self.current()?;
        self.registry.items.with(|items| {
            items
                .iter()
                .find(|item| item.value == current)
                .map(|item| item.title.clone())
        })
    }
}

/// Props for [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// Controlled value.
    #[prop(default)]
    pub value: Prop<BaseValue>,
    /// Initial value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open initially when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Shown while no value is selected.
    pub placeholder: Prop<Option<SharedString>>,
    /// Blocks opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows a clear control while an option is chosen.
    #[prop(default)]
    pub cleanable: Prop<bool>,
    /// The `SelectTrigger` and `SelectContent` parts.
    pub children: Prop<Children>,
}

/// Events emitted by [`Select`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvents {
    /// The selected value changed.
    #[args(value)]
    ValueChange(Option<SharedString>),
    /// The list opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A single-choice field: the root of a `SelectTrigger` and `SelectContent`.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvents>) -> impl IntoElement {
    let registry = ItemRegistry {
        items: signal(Vec::new()),
    };
    let owned = signal(props.default_value.get_untracked());
    let prompt = signal(props.placeholder.get_untracked());
    let look = signal_with(None, SignalEquals::Never);
    let refusal = Refusal::new();
    let open_ref = OpenContext::new(props.open, props.default_open, move |next| {
        cx.emit(SelectEvents::OpenChange(next))
    });
    provide_context(SelectContext {
        open: open_ref.clone(),
        value: props.value,
        owned,
        registry,
        prompt,
        disabled: props.disabled,
        look,
        refusal,
    });
    open_ref.provide();
    view().child(props.children)
}

/// Props for [`SelectValue`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectValueProps {
    /// The placeholder shown while nothing is chosen.
    pub placeholder: Prop<Option<SharedString>>,
}

/// Sets the trigger's placeholder; it draws nothing of its own.
#[component]
pub fn SelectValue(props: SelectValueProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<SelectContext>().expect("SelectValue must be inside a Select");
    let placeholder = props.placeholder;
    effect(move || {
        if let Some(value) = placeholder.get() {
            untracked(|| context.prompt.set(Some(value)));
        }
    });
    view()
}

/// Props for [`SelectTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectTriggerProps {
    /// The trigger size.
    #[prop(default)]
    pub size: Prop<SelectSize>,
    /// The value fails validation.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Spoken name.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content before the chevron, registered with the root and drawn by the content.
    pub children: Prop<Children>,
}

/// The pressed field of a [`Select`]: it registers its look with the root, which
/// `SelectContent` draws, and places the content the app gives it (usually a `SelectValue`).
#[component]
pub fn SelectTrigger(props: SelectTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<SelectContext>().expect("SelectTrigger must be inside a Select");
    let size = props.size;
    let invalid = props.invalid;
    let label = props.accessibility_label;
    let look = context.look;
    context.refusal.watch(move || invalid.get());
    effect(move || {
        let next = TriggerLook {
            size: size.get_untracked(),
            invalid: invalid.get_untracked(),
            label: label.get_untracked(),
        };
        untracked(|| look.set(Some(next)));
    });
    view().child(props.children)
}

/// Props for [`SelectContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectContentProps {
    /// Rows given directly, instead of registered `SelectItem` parts.
    #[prop(default)]
    pub items: Prop<Vec<BaseItem>>,
    /// Shows a search field above the options.
    #[prop(default)]
    pub searchable: Prop<bool>,
    /// The search field's placeholder.
    pub search_placeholder: Prop<Option<SharedString>>,
    /// Spoken label for the search field.
    pub search_accessibility_label: Prop<Option<SharedString>>,
    /// Controlled search query.
    pub query: Prop<Option<SharedString>>,
    /// Initial query when uncontrolled.
    pub default_query: Prop<Option<SharedString>>,
    /// Extra popup classes.
    pub content_class: Prop<Option<SharedString>>,
    /// Side of the trigger the list opens on.
    #[prop(default = Placement::Bottom)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap between the trigger and the list.
    #[prop(default)]
    pub offset: Prop<Points>,
    /// Distance kept from the safe area's edges.
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Open the list over the trigger rather than beside it.
    pub cover: Prop<Option<bool>>,
    /// Shown while no option matches.
    pub empty: Prop<Option<Slot>>,
    /// Draws an option row instead of the default ASCII row.
    pub render_item: Prop<Option<Renderer<SelectEntry>>>,
    /// The rows: `SelectGroup` and `SelectItem` parts.
    pub children: Prop<Children>,
}

/// Events emitted by [`SelectContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectContentEvents {
    /// The search query changed.
    #[args(query)]
    QueryChange(SharedString),
}

/// The list of a [`Select`], with the field the trigger registered.
#[component]
pub fn SelectContent(
    props: SelectContentProps,
    cx: Scope<SelectContentEvents>,
) -> impl IntoElement {
    let context = use_context::<SelectContext>().expect("SelectContent must be inside a Select");
    let extra = props.content_class;
    let query_changed =
        move |query: &SharedString| cx.emit(SelectContentEvents::QueryChange(query.clone()));

    // The field: the trigger's look on the title the list says is chosen.
    let field = {
        let title_context = context.clone();
        let label_context = context.clone();
        let state_context = context.clone();
        let look_context = context.clone();
        let class_context = context.clone();
        let text_context = context.clone();
        let disabled_context = context.clone();
        view()
            .role(AccessibilityRole::Button)
            .disabled(move || disabled_context.disabled.get())
            .optional_label(move || label_context.look.get().and_then(|look| look.label))
            .accessibility_state(move || AccessibilityState {
                expanded: Some(state_context.open.get()),
                has_popup: true,
                invalid: state_context
                    .look
                    .get()
                    .map(|look| look.invalid)
                    .unwrap_or(false),
                disabled: state_context.look.get().is_some() && state_context.disabled.get(),
                ..AccessibilityState::default()
            })
            .cursor_pointer()
            .app_class(move || {
                let size = class_context
                    .look
                    .get()
                    .map(|look| look.size)
                    .unwrap_or_default();
                let invalid = class_context
                    .look
                    .get()
                    .map(|look| look.invalid)
                    .unwrap_or(false);
                let heating = class_context.refusal.heating();
                let nudge = if invalid {
                    class_context.refusal.nudge()
                } else {
                    ""
                };
                Some(cn([
                    trigger_classes(size, class_context.title().is_none(), invalid, heating)
                        .as_ref(),
                    nudge,
                ]))
            })
            .child(
                text(move || {
                    text_context
                        .title()
                        .or_else(|| text_context.prompt.get())
                        .unwrap_or_default()
                })
                .app_class(Some(SharedString::from("truncate"))),
            )
            .when(Dialect::current().has_pixel(), |v| {
                v.child(pixel_icon_inline(
                    "chevron-down",
                    PixelIconSize::Sm,
                    PixelIconTone::Muted,
                ))
            })
    };

    let registry = context.registry.clone();
    let items = props.items;
    let placement = props.placement;
    let align = props.align;
    let offset = props.offset;
    let margin = props.margin;
    let cover = props.cover;
    let empty = props.empty;
    let render_item = props.render_item;
    let searchable = props.searchable;
    let search_placeholder = props.search_placeholder;
    let search_accessibility_label = props.search_accessibility_label;
    let query = props.query;
    let default_query = props.default_query;
    let disabled = context.disabled;

    let parts = view().child(props.children);
    view().children([
        nsh_base::select()
            .items(move || {
                let registered = registry.items.get();
                if registered.is_empty() {
                    items.get()
                } else {
                    registered
                        .iter()
                        .map(|item| {
                            let mut base = BaseItem::new(item.value.clone(), item.title.clone());
                            base.disabled = item.disabled;
                            base.group.clone_from(&item.group);
                            base
                        })
                        .collect()
                }
            })
            .value({
                let context = context.clone();
                move || BaseValue::Controlled(context.current())
            })
            .open({
                let context = context.clone();
                move || Some(context.open.get())
            })
            .placeholder(move || context.prompt.get())
            .searchable(searchable)
            .search_placeholder(search_placeholder)
            .search_accessibility_label(search_accessibility_label)
            .query(query)
            .default_query(default_query)
            .disabled(disabled)
            .placement(placement)
            .align(align)
            .offset(offset)
            .margin(margin)
            .cover(cover)
            .empty(empty.place(|slot| slot))
            .popup_class(move || Some(cn([CONTENT, extra.get().as_deref().unwrap_or("")])))
            .list_class(LIST)
            .item_class(ITEM)
            .group_class(GROUP)
            .render_item({
                let context = context.clone();
                move |entry: &SelectEntry| {
                    if let Some(render) = render_item.get() {
                        return render
                            .render(entry.value.clone(), entry.clone())
                            .into_element();
                    }
                    let selected = context.current().as_deref() == Some(entry.value.as_str());
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(matrix_radio_well(selected))
                        .child(text(entry.title.clone()))
                        .into_element()
                }
            })
            .on_change({
                let context = context.clone();
                move |next: &Option<SharedString>| context.set_value(next.clone())
            })
            .on_open_change({
                let context = context.clone();
                move |event: &BaseSelectEvent| {
                    if let BaseSelectEvent::OpenChange(open, _) = event {
                        context.open.set(*open);
                    }
                }
            })
            .on_query_change(query_changed)
            .trigger(field)
            .into_element(),
        parts.into_element(),
    ])
}

/// Props for [`SelectItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectItemProps {
    /// The value the list reports and the trigger shows.
    pub value: Prop<Option<SharedString>>,
    /// The row's title; defaults to its value.
    pub title: Prop<Option<SharedString>>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The section the row belongs to, when it is not in a `SelectGroup`.
    pub group: Prop<Option<SharedString>>,
}

/// One choice of a [`SelectContent`], registered with the root.
#[component]
pub fn SelectItem(props: SelectItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<SelectContext>().expect("SelectItem must be inside a Select");
    let group_context = use_context::<SelectGroupContext>();
    let registry = context.registry.clone();
    let value = props.value;
    let title = props.title;
    let disabled = props.disabled;
    let group = props.group;
    let cleanup_registry = registry.clone();
    let cleanup_value = value.get_untracked();
    cleanup(move || {
        if let Some(value) = &cleanup_value {
            untracked(|| cleanup_registry.unregister(value));
        }
    });
    effect(move || {
        if let Some(value) = value.get() {
            let section = group
                .get()
                .or_else(|| group_context.as_ref().and_then(|group| group.label.get()));
            let item = RegisteredItem {
                title: title.get().unwrap_or_else(|| value.clone()),
                value,
                disabled: disabled.get(),
                group: section,
            };
            untracked(|| registry.register(item));
        }
    });
    view()
}

/// Props for [`SelectGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectGroupProps {
    /// The section's name.
    pub label: Prop<Option<SharedString>>,
    /// `SelectLabel` and `SelectItem` parts.
    pub children: Prop<Children>,
}

/// A section of a select's list.
#[component]
pub fn SelectGroup(props: SelectGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(SelectGroupContext {
        label: signal(props.label.get_untracked()),
    });
    view().child(props.children)
}

/// Props for [`SelectLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectLabelProps {
    /// The section's name.
    pub label: Prop<Option<SharedString>>,
}

/// A section's name: the list's header shows it.
#[component]
pub fn SelectLabel(props: SelectLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let group = use_context::<SelectGroupContext>();
    let label = props.label;
    effect(move || {
        let label = label.get();
        if let Some(group) = &group {
            untracked(|| group.label.set(label));
        }
    });
    view()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Select>();
    registry.register::<SelectValue>();
    registry.register::<SelectTrigger>();
    registry.register::<SelectContent>();
    registry.register::<SelectItem>();
    registry.register::<SelectGroup>();
    registry.register::<SelectLabel>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![CONTENT, LIST, ITEM, GROUP, "truncate"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        for size in [SelectSize::Sm, SelectSize::Md, SelectSize::Lg] {
            for placeholder in [false, true] {
                for invalid in [false, true] {
                    for heating in [false, true] {
                        all.push(trigger_classes(size, placeholder, invalid, heating).to_string());
                    }
                }
            }
        }
        let all = all.join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
