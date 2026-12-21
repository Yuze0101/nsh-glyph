//! Single and multiple pressed-state groups with roving arrow selection.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_core::keymap::When;
use nsh_core::{Checked, geometry::Axis, prelude::*};

use crate::cn::cn;
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant, toggle_classes};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconTone, pixel_icon};

const GROUP: &str = "flex w-fit max-w-full items-center";
const GROUP_HORIZONTAL: &str = "flex-row";
const GROUP_VERTICAL: &str = "flex-col";
const GROUP_SEGMENTED: &str = "inline-flex w-fit max-w-full flex-wrap items-stretch \
    border border-border bg-card";
const GROUP_SEGMENTED_TERMINAL: &str = "inline-flex w-fit max-w-full flex-wrap items-center gap-2";
const SEGMENT_BASE: &str = "inline-flex shrink-0 cursor-pointer select-none items-center gap-1 \
    justify-center whitespace-nowrap rounded-none border-0 border-r border-border font-mono \
    font-bold last:border-r-0 focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:bg-muted \
    disabled:text-muted-foreground";
const SEGMENT_ON: &str = "bg-foreground text-background";
const SEGMENT_OFF: &str = "bg-transparent text-foreground hover:bg-secondary hover:text-foreground";
const SEGMENT_TERMINAL_BASE: &str = "inline-flex h-5 shrink-0 cursor-pointer select-none gap-1 \
    items-center justify-center whitespace-nowrap rounded-none border-0 bg-transparent px-1 \
    font-mono text-[11px] focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:text-muted-foreground";
const SEGMENT_TERMINAL_ON: &str = "font-bold text-foreground";
const SEGMENT_TERMINAL_OFF: &str = "text-muted-foreground hover:text-foreground";
const DOT: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const DISABLED_REASON: &str =
    "ml-1 min-w-0 truncate font-mono text-[11px] font-normal text-muted-foreground";
const DESCRIPTION_WRAP: &str = "flex w-fit max-w-full flex-col gap-1";
const DESCRIPTION_LINE: &str = "font-mono text-[11px] leading-relaxed text-muted-foreground";

/// Whether one or any number of items can be pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleGroupType {
    /// Exactly one item.
    #[default]
    Single,
    /// Any number of items.
    Multiple,
}

/// The direction of a [`ToggleGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleGroupOrientation {
    /// A row.
    #[default]
    Horizontal,
    /// A column.
    Vertical,
}

impl ToggleGroupOrientation {
    fn axis(self) -> Axis {
        match self {
            ToggleGroupOrientation::Horizontal => Axis::Horizontal,
            ToggleGroupOrientation::Vertical => Axis::Vertical,
        }
    }

    fn classes(self) -> &'static str {
        match self {
            ToggleGroupOrientation::Horizontal => GROUP_HORIZONTAL,
            ToggleGroupOrientation::Vertical => GROUP_VERTICAL,
        }
    }
}

/// The spacing between [`ToggleGroup`] items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToggleGroupSpacing {
    /// Tight.
    #[default]
    Tight,
    /// Spaced.
    Spaced,
}

impl ToggleGroupSpacing {
    fn classes(self) -> &'static str {
        match self {
            ToggleGroupSpacing::Tight => "gap-1",
            ToggleGroupSpacing::Spaced => "gap-2",
        }
    }
}

fn segmented_size(size: ToggleSize, has_label: bool) -> &'static str {
    match (size, has_label) {
        (ToggleSize::Xs, true) => "h-6 min-w-6 gap-1 px-2 text-[11px]",
        (ToggleSize::Xs, false) => "h-6 min-w-6 gap-1 px-1 text-[11px]",
        (ToggleSize::Sm, true) => "h-8 min-w-8 gap-1.5 px-2.5 text-[11px]",
        (ToggleSize::Sm, false) => "h-8 min-w-8 gap-1.5 px-1.5 text-[11px]",
        (ToggleSize::Md, true) => "h-9 min-w-9 gap-2 px-3 text-[13px]",
        (ToggleSize::Md, false) => "h-9 min-w-9 gap-2 px-2 text-[13px]",
        (ToggleSize::Lg, true) => "h-10 min-w-10 gap-2 px-4 text-[13px]",
        (ToggleSize::Lg, false) => "h-10 min-w-10 gap-2 px-2.5 text-[13px]",
    }
}

enum GroupMove {
    Step(isize),
    First,
    Last,
}

#[derive(Clone)]
struct ToggleMember {
    index: usize,
    value: SharedString,
    disabled: Prop<bool>,
    description: Prop<Option<SharedString>>,
    node: ElementRef,
}

#[derive(Clone)]
struct ToggleGroupContext {
    kind: Prop<ToggleGroupType>,
    variant: Prop<ToggleVariant>,
    size: Prop<ToggleSize>,
    orientation: Prop<ToggleGroupOrientation>,
    disabled: Prop<bool>,
    readonly: Prop<bool>,
    value: Memo<Vec<SharedString>>,
    set: Rc<dyn Fn(Vec<SharedString>)>,
    members: Rc<RefCell<Vec<ToggleMember>>>,
    next: Rc<Cell<usize>>,
    tick: Signal<u32>,
    focused: Signal<Option<SharedString>>,
}

impl ToggleGroupContext {
    fn handle_key_name(&self, key: &str) {
        if self.disabled.get_untracked() {
            return;
        }
        let horizontal = self.orientation.get_untracked() == ToggleGroupOrientation::Horizontal;
        let direction = match (horizontal, key) {
            (true, "ArrowRight") => GroupMove::Step(1),
            (true, "ArrowLeft") => GroupMove::Step(-1),
            (false, "ArrowDown") => GroupMove::Step(1),
            (false, "ArrowUp") => GroupMove::Step(-1),
            (_, "Home") => GroupMove::First,
            (_, "End") => GroupMove::Last,
            _ => return,
        };
        let members = self.members.borrow();
        let enabled: Vec<&ToggleMember> = members
            .iter()
            .filter(|member| !member.disabled.get_untracked())
            .collect();
        if enabled.is_empty() {
            return;
        }
        let selected = self.value.get_untracked();
        let current_value = self
            .focused
            .get_untracked()
            .filter(|value| enabled.iter().any(|member| &member.value == value))
            .or_else(|| {
                selected
                    .iter()
                    .find(|value| enabled.iter().any(|member| &member.value == *value))
                    .cloned()
            })
            .or_else(|| enabled.first().map(|member| member.value.clone()));
        let current =
            current_value.and_then(|value| enabled.iter().position(|member| member.value == value));
        let target = match (direction, current) {
            (GroupMove::First, _) => 0,
            (GroupMove::Last, _) => enabled.len() - 1,
            (GroupMove::Step(step), Some(index)) => {
                let len = enabled.len() as isize;
                (((index as isize + step) % len + len) % len) as usize
            }
            (GroupMove::Step(step), None) if step > 0 => 0,
            (GroupMove::Step(_), None) => enabled.len() - 1,
        };
        let member = enabled[target];
        let target_value = member.value.clone();
        self.focused.set(Some(target_value.clone()));
        member.node.focus();
        if self.kind.get_untracked() == ToggleGroupType::Single && !self.readonly.get_untracked() {
            let selected = self.value.get_untracked();
            if selected.first() != Some(&target_value) {
                (self.set)(vec![target_value]);
            }
        }
    }
}

/// Props for [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleGroupProps {
    /// Single or multiple selection.
    #[prop(default)]
    pub r#type: Prop<ToggleGroupType>,
    /// Controlled pressed values.
    pub value: Prop<Option<Vec<SharedString>>>,
    /// Values pressed at first.
    #[prop(default)]
    pub default_value: Prop<Vec<SharedString>>,
    /// Layout and keyboard direction.
    #[prop(default)]
    pub orientation: Prop<ToggleGroupOrientation>,
    /// Blocks all items.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Focusable but not changeable.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// The visual treatment shared by the items.
    #[prop(default)]
    pub variant: Prop<ToggleVariant>,
    /// The control size shared by the items.
    #[prop(default)]
    pub size: Prop<ToggleSize>,
    /// Space between items.
    #[prop(default)]
    pub spacing: Prop<ToggleGroupSpacing>,
    /// Shows the selected item's description as a one-line caption below the
    /// group.
    #[prop(default)]
    pub show_description: Prop<bool>,
    /// The items.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToggleGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleGroupEvent {
    /// The pressed values changed.
    #[args(value)]
    ValueChange(Vec<SharedString>),
}

/// A group of pressed-state toggles.
#[component]
pub fn ToggleGroup(props: ToggleGroupProps, cx: Scope<ToggleGroupEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let members: Rc<RefCell<Vec<ToggleMember>>> = Rc::new(RefCell::new(Vec::new()));
    let tick = signal(0u32);
    let focused = signal(None::<SharedString>);
    let members_for_value = members.clone();
    let value = computed(move || {
        let mut values = props.value.get().unwrap_or_else(|| own.get());
        if props.r#type.get() == ToggleGroupType::Single && values.is_empty() {
            tick.get();
            let list = members_for_value.borrow();
            if let Some(first) = list
                .iter()
                .find(|member| !member.disabled.get() && !props.disabled.get())
            {
                values = vec![first.value.clone()];
            }
        }
        values
    });
    let set: Rc<dyn Fn(Vec<SharedString>)> = Rc::new(move |next: Vec<SharedString>| {
        if props.disabled.get_untracked() || props.readonly.get_untracked() {
            return;
        }
        let next = match props.r#type.get_untracked() {
            ToggleGroupType::Single => next.into_iter().take(1).collect(),
            ToggleGroupType::Multiple => next,
        };
        untracked(|| own.set(next.clone()));
        cx.emit(ToggleGroupEvent::ValueChange(next));
    });
    let context = ToggleGroupContext {
        kind: props.r#type,
        variant: props.variant,
        size: props.size,
        orientation: props.orientation,
        disabled: props.disabled,
        readonly: props.readonly,
        value,
        set,
        members,
        next: Rc::new(Cell::new(0)),
        tick,
        focused,
    };
    provide_context(context.clone());
    let description_context = context.clone();
    let selected_description = computed(move || {
        if !props.show_description.get() {
            return None;
        }
        description_context.tick.get();
        let values = description_context.value.get();
        let list = description_context.members.borrow();
        values.iter().find_map(|selected| {
            list.iter()
                .find(|member| &member.value == selected)
                .and_then(|member| member.description.get())
        })
    });
    let show_description = props.show_description.get_untracked();
    let group = view()
        .role(AccessibilityRole::Toolbar)
        .accessibility_orientation(Some(props.orientation.get_untracked().axis()))
        .app_class(move || {
            let variant = props.variant.get();
            if variant == ToggleVariant::Segmented {
                Some(SharedString::from(if Dialect::current().has_pixel() {
                    GROUP_SEGMENTED
                } else {
                    GROUP_SEGMENTED_TERMINAL
                }))
            } else {
                Some(cn([
                    GROUP,
                    props.orientation.get().classes(),
                    props.spacing.get().classes(),
                ]))
            }
        })
        .child(props.children);
    if show_description {
        view()
            .app_class(Some(SharedString::from(DESCRIPTION_WRAP)))
            .child(group)
            .child(dynamic(move || {
                selected_description.get().map(|description| {
                    text(description)
                        .app_class(Some(SharedString::from(DESCRIPTION_LINE)))
                        .into_element()
                })
            }))
    } else {
        group
    }
}

/// Props for [`ToggleGroupItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleGroupItemProps {
    /// The value this item contributes.
    pub value: Prop<SharedString>,
    /// A Pixelarticons glyph drawn before the label.
    pub icon: Prop<Option<SharedString>>,
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// A description shown as a tooltip and read after the label.
    pub description: Prop<Option<SharedString>>,
    /// Draws a leading status dot.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Blocks the item.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label when the visible text is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// One toggle of a [`ToggleGroup`].
#[component]
pub fn ToggleGroupItem(props: ToggleGroupItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let group = use_context::<ToggleGroupContext>();
    let node = element_ref();
    let member_index = stored(None::<usize>);
    if let Some(context) = &group {
        let value = props.value.get_untracked();
        match member_index.get() {
            Some(index) => {
                if let Some(member) = context
                    .members
                    .borrow_mut()
                    .iter_mut()
                    .find(|member| member.index == index)
                {
                    member.value = value;
                    member.description = props.description;
                }
            }
            None => {
                let index = context.next.get();
                context.next.set(index + 1);
                context.members.borrow_mut().push(ToggleMember {
                    index,
                    value,
                    disabled: props.disabled,
                    description: props.description,
                    node,
                });
                member_index.replace(Some(index));
                let tick = context.tick;
                effect(move || untracked(|| tick.update(|value| *value += 1)));
                let cleanup_context = context.clone();
                cleanup(move || {
                    cleanup_context
                        .members
                        .borrow_mut()
                        .retain(|member| member.index != index);
                    if let Some(value) = cleanup_context.tick.try_get() {
                        cleanup_context.tick.try_set(value + 1);
                    }
                });
            }
        }
    }
    let pressed_group = group.clone();
    let pressed = computed(move || {
        let Some(context) = &pressed_group else {
            return false;
        };
        context.value.get().contains(&props.value.get())
    });
    let group_disabled = group.as_ref().map(|context| context.disabled);
    let is_disabled = computed(move || {
        props.disabled.get() || group_disabled.is_some_and(|disabled| disabled.get())
    });
    let tabbable_group = group.clone();
    let tabbable = computed(move || {
        if props.disabled.get() {
            return false;
        }
        let Some(context) = &tabbable_group else {
            return true;
        };
        if context.disabled.get() {
            return false;
        }
        context.tick.get();
        let members = context.members.borrow();
        if members.is_empty() {
            return false;
        }
        let my_value = props.value.get();
        if let Some(focused) = context.focused.get() {
            return focused == my_value;
        }
        let values = context.value.get();
        let any_pressed = members
            .iter()
            .any(|member| !member.disabled.get() && values.contains(&member.value));
        if any_pressed {
            return values.contains(&my_value);
        }
        members
            .iter()
            .find(|member| !member.disabled.get())
            .is_some_and(|member| member.value == my_value)
    });
    let glow = Glow::new();
    let last = stored(pressed.get_untracked());
    effect(move || {
        let now = pressed.get();
        if last.replace(now) != now {
            glow.pulse(motion_active(true));
        }
    });
    let label = props.label;
    let icon = props.icon;
    let variant = group.as_ref().map(|context| context.variant);
    let size = group.as_ref().map(|context| context.size);
    let segmented = group
        .as_ref()
        .is_some_and(|context| context.variant.get_untracked() == ToggleVariant::Segmented);
    let press_context = group.clone();
    let focus_context = group.clone();
    let blur_context = group.clone();
    let press_node = node;
    let keys_context = group.clone();
    effect(move || {
        let Some(context) = &keys_context else {
            return;
        };
        let focused_here = context.focused.get().as_deref() == Some(props.value.get().as_str());
        if !focused_here {
            return;
        }
        for (stroke, key) in [
            ("left", "ArrowLeft"),
            ("right", "ArrowRight"),
            ("up", "ArrowUp"),
            ("down", "ArrowDown"),
            ("home", "Home"),
            ("end", "End"),
        ] {
            let context = context.clone();
            on_key_with(
                stroke,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: true,
                    for_focus: true,
                    ..KeyOptions::default()
                },
                move |_| context.handle_key_name(key),
            );
        }
    });
    let mut root = view()
        .role(AccessibilityRole::Button)
        .element_ref(&node)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| props.label.get())
                .unwrap_or_else(|| props.value.get())
        })
        .disabled(is_disabled)
        .focusable(move || tabbable.get())
        .accessibility_state(move || AccessibilityState {
            pressed: Some(if pressed.get() {
                Checked::True
            } else {
                Checked::False
            }),
            disabled: is_disabled.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            let now = pressed.get();
            let current_size = size.map_or(ToggleSize::Md, |value| value.get());
            let current_variant = variant.map_or(ToggleVariant::Default, |value| value.get());
            let has_label = label.get().is_some();
            if current_variant == ToggleVariant::Segmented {
                if !Dialect::current().has_pixel() {
                    Some(cn([
                        SEGMENT_TERMINAL_BASE,
                        if now {
                            SEGMENT_TERMINAL_ON
                        } else {
                            SEGMENT_TERMINAL_OFF
                        },
                        if has_label { "" } else { "w-5 px-0" },
                    ]))
                } else {
                    Some(cn([
                        SEGMENT_BASE,
                        segmented_size(current_size, has_label),
                        if now { SEGMENT_ON } else { SEGMENT_OFF },
                    ]))
                }
            } else {
                let base = toggle_classes(current_variant, current_size, has_label);
                Some(cn([base.as_ref(), glow.rung().outline()]))
            }
        })
        .on_press(move |_: &()| {
            if is_disabled.get_untracked() {
                return;
            }
            let Some(context) = &press_context else {
                return;
            };
            if context.disabled.get_untracked() || context.readonly.get_untracked() {
                return;
            }
            let item = props.value.get_untracked();
            context.focused.set(Some(item.clone()));
            press_node.focus();
            let current = context.value.get_untracked();
            let was_pressed = current.contains(&item);
            let next = match context.kind.get_untracked() {
                ToggleGroupType::Single => {
                    if was_pressed {
                        return;
                    }
                    vec![item]
                }
                ToggleGroupType::Multiple => {
                    let mut values = current;
                    if was_pressed {
                        values.retain(|value| *value != item);
                    } else {
                        values.push(item);
                    }
                    values
                }
            };
            (context.set)(next);
        })
        .on_focus(move || {
            if let Some(context) = &focus_context {
                context.focused.set(Some(props.value.get_untracked()));
            }
        })
        .on_blur(move || {
            if let Some(context) = &blur_context {
                let value = props.value.get_untracked();
                if context.focused.get_untracked().as_deref() == Some(value.as_str()) {
                    context.focused.set(None);
                }
            }
        });
    if let Some(description) = props.description.get() {
        root = root
            .accessibility_description(description.clone())
            .tooltip(nsh_base::tooltip().child(text(description)));
    }
    root.child(dynamic(move || {
        props.dot.get().then(|| {
            text("●")
                .app_class(Some(SharedString::from(DOT)))
                .into_element()
        })
    }))
    .child(dynamic(move || {
        let name = icon.get()?;
        if !Dialect::current().has_pixel() {
            return None;
        }
        let current_size = size.map_or(ToggleSize::Md, |value| value.get());
        Some(
            pixel_icon()
                .name(name)
                .size(current_size.icon_size())
                .tone(PixelIconTone::Inherit)
                .into_element(),
        )
    }))
    .child(dynamic(move || {
        let value = label.get()?;
        let rendered = if segmented && !Dialect::current().has_pixel() && pressed.get() {
            format!("[{value}]")
        } else {
            value.to_string()
        };
        Some(text(rendered).into_element())
    }))
    .child(dynamic(move || {
        let description = props.description.get()?;
        is_disabled.get().then(|| {
            let rendered = if Dialect::current().has_pixel() {
                description
            } else {
                SharedString::from(format!("· {description}"))
            };
            text(rendered)
                .app_class(Some(SharedString::from(DISABLED_REASON)))
                .into_element()
        })
    }))
    .child(props.children)
}

impl ToggleGroupElement {
    /// `.orientation(ToggleGroupOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(ToggleGroupOrientation::Vertical)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ToggleGroup>();
    registry.register::<ToggleGroupItem>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{GROUP} {GROUP_HORIZONTAL} {GROUP_VERTICAL} {GROUP_SEGMENTED} \
             {GROUP_SEGMENTED_TERMINAL} {SEGMENT_BASE} {SEGMENT_ON} {SEGMENT_OFF} \
             {SEGMENT_TERMINAL_BASE} {SEGMENT_TERMINAL_ON} {SEGMENT_TERMINAL_OFF} {DOT} \
             {DISABLED_REASON} {DESCRIPTION_WRAP} {DESCRIPTION_LINE} \
             {} {}",
            ToggleGroupSpacing::Tight.classes(),
            ToggleGroupSpacing::Spaced.classes()
        );
        let mut unknown = crate::cn::unknown_classes(&all);
        for variant in [
            ToggleVariant::Default,
            ToggleVariant::Outline,
            ToggleVariant::Segmented,
        ] {
            for size in [
                ToggleSize::Xs,
                ToggleSize::Sm,
                ToggleSize::Md,
                ToggleSize::Lg,
            ] {
                for has_label in [false, true] {
                    let item = toggle_classes(variant, size, has_label);
                    unknown.extend(crate::cn::unknown_classes(item.as_ref()));
                    let segment = segmented_size(size, has_label);
                    unknown.extend(crate::cn::unknown_classes(segment));
                }
            }
        }
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
