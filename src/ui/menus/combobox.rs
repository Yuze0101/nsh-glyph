//! A searchable ASCII combobox on `nsh/base`, composed of a root and its parts.
//!
//! Put `ComboboxTrigger`, `ComboboxChips` and `ComboboxContent` inside `Combobox`. The root
//! owns the value, the open flag and the rows its parts register; `ComboboxContent` draws the
//! field and its list, and `nsh/base` owns the opening, the typing, the keys and the choice.
//! `ComboboxItem`, `ComboboxGroup`, `ComboboxLabel` and `ComboboxEmpty` register with the root
//! and draw nothing themselves.

use std::rc::Rc;

use nsh_base::{ComboboxEvent as BaseEvent, SelectEntry, SelectGroup, SelectItem};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use super::common::check_indicator;

const ROOT: &str = "flex h-9 w-full flex-row items-center border border-input \
    bg-card px-2 font-mono text-[13px] text-foreground focus-within:border-ring \
    focus-within:ring-2 focus-within:ring-ring";
const INPUT: &str = "h-full w-full flex-1 border-0 bg-transparent px-1 font-mono text-[13px] \
    font-bold text-foreground outline-none \
    placeholder:text-muted-foreground";
const BUTTON: &str = "flex h-full w-8 shrink-0 items-center justify-center border-0 \
    bg-transparent font-mono text-[13px] font-bold text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CONTENT: &str = "border border-border bg-popover font-mono text-popover-foreground";
const LIST: &str = "p-1";
const ITEM: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";
const GROUP: &str = "px-2 py-1.5 font-mono text-[11px] font-bold \
    text-muted-foreground";
const EMPTY: &str = "flex w-full items-center justify-center px-3 py-4 text-center font-mono \
    text-[13px] text-muted-foreground";
const CHIPS: &str = "flex flex-row flex-wrap items-center gap-1";
const CHIP: &str = "inline-flex flex-row items-center gap-1 border border-border \
    bg-secondary px-1.5 py-0.5 font-mono text-[11px] font-bold text-secondary-foreground";
const CHIP_REMOVE: &str = "cursor-pointer border-0 bg-transparent px-0 font-mono text-[11px] \
    font-bold text-muted-foreground hover:text-destructive focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const DISABLED: &str = "border-border bg-muted text-muted-foreground";

/// One registered choice.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RegisteredItem {
    value: SharedString,
    title: SharedString,
    disabled: bool,
    group: Option<SharedString>,
}

/// The rows a root's `ComboboxItem` parts register.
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

    fn title(&self, value: &SharedString) -> SharedString {
        self.items.with(|items| {
            items
                .iter()
                .find(|item| item.value == *value)
                .map(|item| item.title.clone())
                .unwrap_or_else(|| value.clone())
        })
    }
}

/// The state a combobox's parts share.
#[derive(Clone)]
struct ComboboxContext {
    multiple: Prop<bool>,
    value: Prop<Option<Vec<SharedString>>>,
    open: Prop<Option<bool>>,
    own_value: Signal<Vec<SharedString>>,
    own_open: Signal<bool>,
    registry: ItemRegistry,
    prompt: Signal<Option<SharedString>>,
    disabled: Prop<bool>,
    /// The search field's name, when the root's is not set.
    accessibility_label: Prop<Option<SharedString>>,
    cleanable: Prop<bool>,
    empty: Signal<Option<SharedString>>,
    chips: Signal<bool>,
    chips_render: Signal<Option<Renderer<SharedString>>>,
    /// The disclosure mark the `ComboboxTrigger` registered; the content draws
    /// it inside the field, `v` by default.
    trigger: Signal<Option<SharedString>>,
    /// The disclosure's spoken name the `ComboboxTrigger` registered.
    trigger_label: Signal<Option<SharedString>>,
    set_value: Rc<dyn Fn(Vec<SharedString>)>,
    set_open: Rc<dyn Fn(bool)>,
}

impl ComboboxContext {
    /// The chosen values: the app's when it sets them, else the root's.
    fn values(&self) -> Vec<SharedString> {
        self.value.get().unwrap_or_else(|| self.own_value.get())
    }

    /// The open flag: the app's when it sets it, else the root's.
    fn opened(&self) -> bool {
        self.open.get().unwrap_or_else(|| self.own_open.get())
    }

    /// The user changed the value: the root's own follows unless the app
    /// controls it, and `onValueChange` reports it.
    fn change(&self, next: Vec<SharedString>) {
        if self.value.get_untracked().is_none() {
            self.own_value.set(next.clone());
        }
        (self.set_value)(next);
    }

    /// The list opened or closed: the root's own follows unless the app
    /// controls it, and `onOpenChange` reports it.
    fn show(&self, open: bool) {
        if self.open.get_untracked().is_none() {
            self.own_open.set(open);
        }
        (self.set_open)(open);
    }
}

/// Props for [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// Several values: a choice toggles an item and the list stays open.
    #[prop(default)]
    pub multiple: Prop<bool>,
    /// Controlled value: the chosen items' values.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// The value before the user changes it, while `value` is not set.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open at first when `open` is not set.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// The input's prompt while nothing is chosen.
    pub placeholder: Prop<Option<SharedString>>,
    /// It does not open.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A clear button while an item is chosen.
    #[prop(default)]
    pub cleanable: Prop<bool>,
    /// The search field's name for screen readers.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The [`ComboboxTrigger`], [`ComboboxChips`] and [`ComboboxContent`] parts.
    pub children: Prop<Children>,
}

/// Events emitted by [`Combobox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvents {
    /// The chosen values changed.
    #[args(value)]
    ValueChange(Vec<SharedString>),
    /// The list opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A searchable option field: the root of a `ComboboxTrigger` and `ComboboxContent`.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvents>) -> impl IntoElement {
    let registry = ItemRegistry {
        items: signal(Vec::new()),
    };
    provide_context(ComboboxContext {
        multiple: props.multiple,
        value: props.value,
        open: props.open,
        own_value: signal(props.default_value.get_untracked()),
        own_open: signal(props.default_open.get_untracked()),
        registry,
        prompt: signal(props.placeholder.get_untracked()),
        disabled: props.disabled,
        cleanable: props.cleanable,
        accessibility_label: props.accessibility_label,
        empty: signal(None),
        chips: signal(false),
        chips_render: signal_with(None, SignalEquals::Never),
        trigger: signal_with(None, SignalEquals::Never),
        trigger_label: signal(None),
        set_value: Rc::new(move |next| cx.emit(ComboboxEvents::ValueChange(next))),
        set_open: Rc::new(move |open| cx.emit(ComboboxEvents::OpenChange(open))),
    });
    view().child(props.children)
}

/// Props for [`ComboboxTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxTriggerProps {
    /// The mark drawn in the field's square, such as `v`; a chevron by default.
    pub label: Prop<Option<SharedString>>,
    /// Spoken name for the disclosure, when the field's is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The disclosure at the field's end. It registers with the root and draws
/// nothing itself: `ComboboxContent` places its mark in the field.
#[component]
pub fn ComboboxTrigger(props: ComboboxTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context =
        use_context::<ComboboxContext>().expect("ComboboxTrigger must be inside a Combobox");
    let label = props.label;
    let effect_context = context.clone();
    let cleanup_context = context;
    effect(move || {
        let mark = label.get().unwrap_or_else(|| SharedString::from("v"));
        untracked(|| effect_context.trigger.set(Some(mark)));
    });
    cleanup(move || untracked(|| cleanup_context.trigger.set(None)));
    view()
}

/// Props for [`ComboboxChips`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxChipsProps {
    /// Draws each chosen value's chip instead of the default [`ComboboxChip`].
    pub render: Prop<Option<Renderer<SharedString>>>,
}

/// The chosen values as chips before the input. It registers with the root and
/// draws nothing itself: `ComboboxContent` places the chips in the field.
#[component]
pub fn ComboboxChips(props: ComboboxChipsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context =
        use_context::<ComboboxContext>().expect("ComboboxChips must be inside a Combobox");
    let chips = context.chips;
    let slot = context.chips_render;
    let render = props.render;
    effect(move || {
        let render = render.get();
        untracked(|| {
            slot.set(render);
            chips.set(true);
        });
    });
    cleanup(move || {
        untracked(|| {
            slot.set(None);
            chips.set(false);
        });
    });
    view()
}

/// Props for [`ComboboxChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxChipProps {
    /// The value it holds: its remove button takes it from the root's value.
    pub value: Prop<Option<SharedString>>,
    /// The chip's text; the item's title by default.
    pub label: Prop<Option<SharedString>>,
    /// Shows the remove button.
    #[prop(default = true)]
    pub show_remove: Prop<bool>,
}

/// One chosen value as a chip: its title and a remove button that takes the
/// value from the root's.
#[component]
pub fn ComboboxChip(props: ComboboxChipProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<ComboboxContext>().expect("ComboboxChip must be inside a Combobox");
    let registry = context.registry.clone();
    let value = props.value;
    let label = props.label;
    let show_remove = props.show_remove;
    let shown = {
        let registry = registry.clone();
        move || {
            let value = value.get()?;
            Some(label.get().unwrap_or_else(|| registry.title(&value)))
        }
    };
    let remove: Rc<dyn Fn()> = {
        let context = context.clone();
        Rc::new(move || {
            let Some(value) = value.get_untracked() else {
                return;
            };
            let next = context
                .values()
                .into_iter()
                .filter(|found| *found != value)
                .collect();
            context.change(next);
        })
    };
    let shown_for_remove = shown.clone();
    let remove_label =
        move || SharedString::from(format!("Remove {}", shown_for_remove().unwrap_or_default()));
    view()
        .app_class(Some(SharedString::from(CHIP)))
        .child(text(move || shown().unwrap_or_default()))
        .child(when(
            move || show_remove.get(),
            move || {
                view()
                    .role(AccessibilityRole::Button)
                    .optional_label(remove_label.clone())
                    .cursor_pointer()
                    .app_class(Some(SharedString::from(CHIP_REMOVE)))
                    .on_press({
                        let remove = remove.clone();
                        move |_: &()| remove()
                    })
                    .child(pixel_icon_inline(
                        "close",
                        PixelIconSize::Xs,
                        PixelIconTone::Muted,
                    ))
                    .into_element()
            },
        ))
}

/// Props for [`ComboboxContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxContentProps {
    /// Rows given directly, instead of registered `ComboboxItem` parts.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// Controlled search query.
    pub query: Prop<Option<SharedString>>,
    /// Initial query while `query` is not set.
    pub default_query: Prop<Option<SharedString>>,
    /// Spoken name for the search field, when the root's is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Extra popup classes.
    pub content_class: Prop<Option<SharedString>>,
    /// Side of the field the list opens on.
    #[prop(default = Placement::Bottom)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default = Align::Start)]
    pub align: Prop<Align>,
    /// Gap between the field and the list.
    #[prop(default)]
    pub offset: Prop<Points>,
    /// Distance kept from the safe area's edges.
    #[prop(default)]
    pub margin: Prop<Points>,
    /// Draws a row instead of the default ASCII row.
    pub render_item: Prop<Option<Renderer<SelectEntry>>>,
    /// The rows: `ComboboxGroup`, `ComboboxLabel`, `ComboboxItem` and
    /// `ComboboxEmpty` parts.
    pub children: Prop<Children>,
}

/// Events emitted by [`ComboboxContent`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxContentEvents {
    /// The search query changed.
    #[args(query)]
    QueryChange(SharedString),
}

/// The field and its list: `nsh/base`'s combobox with the ASCII look, the
/// registered rows and the chips the parts placed.
#[component]
pub fn ComboboxContent(
    props: ComboboxContentProps,
    cx: Scope<ComboboxContentEvents>,
) -> impl IntoElement {
    let context =
        use_context::<ComboboxContext>().expect("ComboboxContent must be inside a Combobox");
    let registry = context.registry.clone();
    let items = props.items;
    let placement = props.placement;
    let align = props.align;
    let offset = props.offset;
    let margin = props.margin;
    let extra = props.content_class;
    let render_item = props.render_item;
    let label = props.accessibility_label;
    let empty = context.empty;
    let chips = context.chips;
    let prompt = context.prompt;
    let multiple = context.multiple;
    let disabled = context.disabled;
    let cleanable = context.cleanable;
    let query = props.query;
    let default_query = props.default_query;
    let root_label = context.accessibility_label;
    let trigger = context.trigger;
    let trigger_label = context.trigger_label;
    let query_changed =
        move |next: &SharedString| cx.emit(ComboboxContentEvents::QueryChange(next.clone()));

    let row_values = {
        let context = context.clone();
        move || context.values()
    };
    let changed = {
        let context = context.clone();
        move |next: &Vec<SharedString>| context.change(next.clone())
    };
    let shown_open = {
        let context = context.clone();
        move || Some(context.opened())
    };
    let open_changed = {
        let context = context.clone();
        move |event: &BaseEvent| {
            if let BaseEvent::OpenChange(open, _) = event {
                context.show(*open);
            }
        }
    };
    let chip_row = {
        let context = context.clone();
        let render = context.chips_render;
        move || {
            if !chips.get() {
                return None;
            }
            let values = context.values();
            if values.is_empty() {
                return None;
            }
            let custom = render.get();
            Some(
                view()
                    .app_class(Some(SharedString::from(CHIPS)))
                    .children(values.into_iter().map(|value| match &custom {
                        Some(render) => render.render(value.clone(), value.clone()).into_element(),
                        None => combobox_chip().value(value).into_element(),
                    }))
                    .into_element(),
            )
        }
    };
    let empty_row = dynamic(move || {
        empty.get().map(|message| {
            view()
                .app_class(Some(SharedString::from(EMPTY)))
                .child(text(message))
                .into_element()
        })
    });
    let trigger_mark = dynamic(move || {
        Some(
            view()
                .app_class(Some(SharedString::from(BUTTON)))
                .child(match trigger.get() {
                    Some(mark) => text(mark).into_element(),
                    None => {
                        pixel_icon_inline("chevron-down", PixelIconSize::Sm, PixelIconTone::Inherit)
                    }
                })
                .into_element(),
        )
    });
    let placeholder = {
        let context = context.clone();
        move || {
            let filled = multiple.get() && chips.get() && !context.values().is_empty();
            if filled {
                Some(SharedString::default())
            } else {
                prompt.get()
            }
        }
    };
    let selected_values = {
        let context = context.clone();
        move |entry: &SelectEntry| context.values().contains(&entry.value)
    };
    // `nsh/base`'s combobox places no app content of its own: the rows,
    // groups and `ComboboxEmpty` register with the root here, beside the
    // field.
    let parts = view().child(props.children);
    view().children([
        nsh_base::combobox()
            .app_class(move || Some(cn([ROOT, if disabled.get() { DISABLED } else { "" }])))
            .items(move || {
                let registered = registry.items.get();
                if registered.is_empty() {
                    return items.get();
                }
                registered
                    .iter()
                    .map(|item| {
                        let mut base = SelectItem::new(item.value.clone(), item.title.clone());
                        base.disabled = item.disabled;
                        base.group.clone_from(&item.group);
                        base
                    })
                    .collect()
            })
            .multiple(multiple)
            .value(row_values)
            .open(shown_open)
            .placeholder(placeholder)
            .query(query)
            .default_query(default_query)
            .disabled(disabled)
            .cleanable(cleanable)
            .accessibility_label(move || {
                label
                    .get()
                    .or_else(|| trigger_label.get())
                    .or_else(|| root_label.get())
            })
            .input_class(INPUT)
            .popup_class(move || Some(cn([CONTENT, extra.get().as_deref().unwrap_or("")])))
            .list_class(LIST)
            .item_class(ITEM)
            .group_class(GROUP)
            .prefix(dynamic(chip_row))
            .empty(empty_row)
            .trigger_button(trigger_mark)
            .render_item({
                let selected = selected_values;
                move |entry: &SelectEntry| {
                    if let Some(render) = render_item.get() {
                        return render
                            .render(entry.value.clone(), entry.clone())
                            .into_element();
                    }
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(check_indicator(selected(entry)))
                        .child(text(entry.title.clone()))
                        .into_element()
                }
            })
            .on_change(changed)
            .on_query_change(query_changed)
            .on_open_change(open_changed)
            .into_element(),
        parts.into_element(),
    ])
}

/// Props for [`ComboboxItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxItemProps {
    /// The value the list reports and the field shows.
    pub value: Prop<Option<SharedString>>,
    /// The row's title; defaults to its value.
    pub title: Prop<Option<SharedString>>,
    /// Not selectable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The section the row belongs to, when it is not in a `ComboboxGroup`.
    pub group: Prop<Option<SharedString>>,
}

/// One choice, registered with the root.
#[component]
pub fn ComboboxItem(props: ComboboxItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context = use_context::<ComboboxContext>().expect("ComboboxItem must be inside a Combobox");
    let group_context = use_context::<ComboboxGroupContext>();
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

/// Props for [`ComboboxGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxGroupProps {
    /// The section's name.
    pub label: Prop<Option<SharedString>>,
    /// `ComboboxLabel` and `ComboboxItem` parts.
    pub children: Prop<Children>,
}

/// The section a `ComboboxLabel` names for its rows.
#[derive(Clone)]
struct ComboboxGroupContext {
    label: Signal<Option<SharedString>>,
}

/// A section of a combobox's list.
#[component]
pub fn ComboboxGroup(props: ComboboxGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(ComboboxGroupContext {
        label: signal(props.label.get_untracked()),
    });
    view().child(props.children)
}

/// Props for [`ComboboxLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxLabelProps {
    /// The section's name.
    pub label: Prop<Option<SharedString>>,
}

/// A section's name: the list's header shows it.
#[component]
pub fn ComboboxLabel(props: ComboboxLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let group = use_context::<ComboboxGroupContext>();
    let label = props.label;
    effect(move || {
        let label = label.get();
        if let Some(group) = &group {
            untracked(|| group.label.set(label));
        }
    });
    view()
}

/// Props for [`ComboboxEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxEmptyProps {
    /// The message while no item matches.
    pub label: Prop<Option<SharedString>>,
}

/// What the list shows while no item matches. It registers with the root and
/// draws nothing itself.
#[component]
pub fn ComboboxEmpty(props: ComboboxEmptyProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let context =
        use_context::<ComboboxContext>().expect("ComboboxEmpty must be inside a Combobox");
    let label = props.label;
    let empty = context.empty;
    effect(move || {
        let label = label.get();
        untracked(|| empty.set(label));
    });
    cleanup(move || untracked(|| empty.set(None)));
    view()
}

/// Props for [`ComboboxOption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxOptionProps {
    /// The entry the list hands `renderItem`.
    pub item: Prop<SelectEntry>,
    /// Drawn before the title.
    pub lead: Prop<Option<Slot>>,
    /// A second line under the title.
    pub detail: Prop<Option<SharedString>>,
    /// A trailing note.
    pub note: Prop<Option<SharedString>>,
}

/// A row of the list, as `renderItem` draws it: the title, an optional `lead`
/// before it, a `detail` under it and a `note` after it.
#[component]
pub fn ComboboxOption(props: ComboboxOptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.item.with(|item| item.title.clone());
    let detail = props.detail;
    let note = props.note;
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(props.lead.place(|lead| lead))
        .child(
            view()
                .flex_col()
                .flex_1()
                .child(text(title))
                .child(dynamic(move || {
                    detail.get().map(|value| {
                        text(value)
                            .app_class(Some(SharedString::from("text-muted-foreground")))
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            note.get().map(|value| {
                text(value)
                    .app_class(Some(SharedString::from("text-muted-foreground")))
                    .into_element()
            })
        }))
}

/// Props for [`ComboboxGroupLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxGroupLabelProps {
    /// The group the list hands `renderGroup`.
    pub group: Prop<SelectGroup>,
}

/// A group's header, as `renderGroup` draws it: its heading in small capitals.
#[component]
pub fn ComboboxGroupLabel(props: ComboboxGroupLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let heading = props.group.with(|group| group.title.clone());
    text(heading).app_class(Some(SharedString::from(GROUP)))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Combobox>();
    registry.register::<ComboboxTrigger>();
    registry.register::<ComboboxChips>();
    registry.register::<ComboboxChip>();
    registry.register::<ComboboxContent>();
    registry.register::<ComboboxItem>();
    registry.register::<ComboboxGroup>();
    registry.register::<ComboboxLabel>();
    registry.register::<ComboboxEmpty>();
    registry.register::<ComboboxOption>();
    registry.register::<ComboboxGroupLabel>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            INPUT,
            BUTTON,
            CONTENT,
            LIST,
            ITEM,
            GROUP,
            EMPTY,
            CHIPS,
            CHIP,
            CHIP_REMOVE,
            DISABLED,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
