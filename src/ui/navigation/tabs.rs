//! Hard-edged tabs with ASCII-selected states.

use std::rc::Rc;

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Rung, TickRun, motion_active};

/// The direction a tab list runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TabsOrientation {
    /// A row above the content.
    #[default]
    Horizontal,
    /// A column beside the content.
    Vertical,
}

/// The selected-tab treatment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TabsListVariant {
    /// A boxed track.
    #[default]
    Boxed,
    /// An underline without a track.
    Line,
}

/// Cells in the rule under each tab.
const TAB_CELLS: u32 = 6;
/// Ticks the selected rule takes to ink from left to right.
const TAB_SETTLE_TICKS: u32 = 3;
const TAB_STRIP: &str = "flex w-full flex-row gap-[2px]";
const TAB_CELL: &str = "h-1 w-2 shrink-0";
const COLUMN: &str = "flex flex-col items-center gap-1";
const LABEL_ROW: &str = "flex flex-row items-center gap-1.5";

#[derive(Clone)]
struct TabsContext {
    value: Memo<SharedString>,
    previous: Signal<SharedString>,
    phase: Signal<u32>,
    select: Rc<dyn Fn(SharedString)>,
    orientation: TabsOrientation,
}

#[derive(Clone, Copy)]
struct ListContext(TabsListVariant);

fn root_classes(orientation: TabsOrientation) -> &'static str {
    match orientation {
        TabsOrientation::Horizontal => "flex flex-col gap-3",
        TabsOrientation::Vertical => "flex flex-row gap-4",
    }
}

fn list_classes(variant: TabsListVariant, orientation: TabsOrientation) -> SharedString {
    cn([
        "inline-flex w-fit items-center gap-1 font-mono",
        match orientation {
            TabsOrientation::Horizontal => "h-10 flex-row",
            TabsOrientation::Vertical => "flex-col",
        },
        match variant {
            TabsListVariant::Boxed => "border border-border bg-secondary p-1",
            TabsListVariant::Line => match orientation {
                TabsOrientation::Horizontal => "gap-2 border-b border-border bg-transparent p-0",
                TabsOrientation::Vertical => "gap-1 border-l border-border bg-transparent p-0",
            },
        },
    ])
}

fn trigger_classes(variant: TabsListVariant, orientation: TabsOrientation) -> SharedString {
    cn([
        "relative inline-flex flex-auto cursor-pointer flex-col items-center justify-center \
         gap-1 overflow-hidden whitespace-nowrap rounded-none px-3 py-1 font-mono \
         text-xs font-bold text-muted-foreground hover:text-foreground selected:text-foreground \
         focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
         disabled:pointer-events-none disabled:opacity-50",
        match orientation {
            TabsOrientation::Horizontal => "",
            TabsOrientation::Vertical => "w-full items-start",
        },
        match variant {
            TabsListVariant::Boxed => "px-3",
            TabsListVariant::Line => match orientation {
                TabsOrientation::Horizontal => "px-2",
                TabsOrientation::Vertical => "w-full items-start py-1.5 pl-3 pr-4",
            },
        },
    ])
}

/// Props for [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// Controlled selected value.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Layout and keyboard direction.
    #[prop(default)]
    pub orientation: Prop<TabsOrientation>,
    /// The list and content panels.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// A tab was selected.
    #[args(value)]
    ValueChange(SharedString),
}

/// A controlled or uncontrolled tab set.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().unwrap_or_else(|| own.get()));
    let previous = signal(props.default_value.get_untracked());
    let phase = signal(TAB_SETTLE_TICKS);
    let run = TickRun::new();
    let last = stored(value.get_untracked());
    effect(move || {
        let now = value.get();
        let before = last.replace(now.clone());
        if before != now {
            let active = motion_active(true);
            untracked(|| previous.set(before));
            run.play(active, TAB_SETTLE_TICKS, move |elapsed| {
                phase.set(elapsed);
            });
        }
    });
    let orientation = props.orientation.get_untracked();
    provide_context(TabsContext {
        value,
        previous,
        phase,
        select: Rc::new(move |next: SharedString| {
            own.set(next.clone());
            cx.emit(TabsEvent::ValueChange(next));
        }),
        orientation,
    });
    view()
        .app_class(Some(SharedString::from(root_classes(orientation))))
        .child(props.children)
}

/// Props for [`TabsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    /// Boxed or underlined selected state.
    #[prop(default)]
    pub variant: Prop<TabsListVariant>,
    /// Spoken list label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tab triggers.
    pub children: Prop<Children>,
}

/// A row or column of tab triggers.
#[component]
pub fn TabsList(props: TabsListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let orientation = use_context::<TabsContext>()
        .map_or(TabsOrientation::Horizontal, |context| context.orientation);
    let variant = props.variant.get_untracked();
    provide_context(ListContext(variant));
    nsh_base::tabs()
        .orientation(Some(match orientation {
            TabsOrientation::Horizontal => Axis::Horizontal,
            TabsOrientation::Vertical => Axis::Vertical,
        }))
        .accessibility_label(props.accessibility_label)
        .app_class(move || Some(list_classes(props.variant.get(), orientation)))
        .child(props.children)
}

/// Props for [`TabsTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    /// Value matched by a [`TabsContent`].
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Visible label.
    pub label: Prop<Option<SharedString>>,
    /// Blocks selection.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label when there is no visible text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// One tab.
#[component]
pub fn TabsTrigger(props: TabsTriggerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tabs = use_context::<TabsContext>();
    let orientation = tabs
        .as_ref()
        .map_or(TabsOrientation::Horizontal, |context| context.orientation);
    let variant = use_context::<ListContext>().map_or(TabsListVariant::Boxed, |list| list.0);
    let selected = {
        let tabs = tabs.clone();
        computed(move || {
            tabs.as_ref()
                .is_some_and(|context| context.value.get() == props.value.get())
        })
    };
    let label = props.label;
    let value = props.value;
    let strip_tabs = tabs.clone();
    let strip = dynamic(move || {
        let own_value = value.get();
        let state = strip_tabs.as_ref().map(|context| {
            (
                context.value.get(),
                context.previous.get(),
                context.phase.get(),
            )
        });
        let mut row = view().app_class(Some(SharedString::from(TAB_STRIP)));
        for cell in 0..TAB_CELLS {
            let rung = match &state {
                None => Rung::Rest,
                Some((current, previous, phase)) => {
                    let phase = *phase;
                    if own_value.as_str() == current.as_str() {
                        let drawn = if phase >= TAB_SETTLE_TICKS {
                            TAB_CELLS
                        } else {
                            (phase + 1) * 2
                        };
                        if cell >= drawn {
                            Rung::Rest
                        } else if phase < TAB_SETTLE_TICKS && cell + 2 >= drawn {
                            Rung::Hot
                        } else {
                            Rung::Lit
                        }
                    } else if own_value.as_str() == previous.as_str() && phase < 2 {
                        Rung::Cool
                    } else {
                        Rung::Rest
                    }
                }
            };
            row = row.child(view().app_class(Some(cn([TAB_CELL, rung.cell()]))));
        }
        row.into_element()
    });
    let top = view()
        .app_class(Some(SharedString::from(LABEL_ROW)))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
        .child(props.children);
    let body = if !Dialect::current().has_pixel() {
        top.into_element()
    } else {
        view()
            .app_class(Some(SharedString::from(COLUMN)))
            .child(top)
            .child(strip)
            .into_element()
    };
    nsh_base::tab()
        .selected(move || selected.get())
        .disabled(props.disabled)
        .accessibility_label(move || props.accessibility_label.get().or_else(|| label.get()))
        .on_press(move || {
            if let Some(tabs) = &tabs {
                (tabs.select)(props.value.get_untracked());
            }
        })
        .app_class(Some(trigger_classes(variant, orientation)))
        .child(body)
}

/// Props for [`TabsContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsContentProps {
    /// Value of the tab that shows this content.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Panel content.
    pub children: Prop<Children>,
}

/// The content of the selected tab.
#[component]
pub fn TabsContent(props: TabsContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tabs = use_context::<TabsContext>();
    let shown = computed(move || {
        tabs.as_ref()
            .is_some_and(|context| context.value.get() == props.value.get())
    });
    view()
        .app_class(Some(SharedString::from("flex-1 outline-none")))
        .style_when(move || !shown.get(), |style| style.hidden())
        .child(props.children)
}

impl TabsListElement {
    /// `.variant(TabsListVariant::Line)`.
    pub fn line(self) -> Self {
        self.variant(TabsListVariant::Line)
    }
}

impl TabsElement {
    /// `.orientation(TabsOrientation::Vertical)`.
    pub fn vertical(self) -> Self {
        self.orientation(TabsOrientation::Vertical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut classes = vec![
            SharedString::from("flex-1 outline-none"),
            SharedString::from(TAB_STRIP),
            SharedString::from(TAB_CELL),
            SharedString::from(COLUMN),
            SharedString::from(LABEL_ROW),
        ];
        for orientation in [TabsOrientation::Horizontal, TabsOrientation::Vertical] {
            classes.push(SharedString::from(root_classes(orientation)));
            for variant in [TabsListVariant::Boxed, TabsListVariant::Line] {
                classes.push(list_classes(variant, orientation));
                classes.push(trigger_classes(variant, orientation));
            }
        }
        let unknown: Vec<_> = classes
            .iter()
            .flat_map(|class| crate::cn::unknown_classes(class.as_ref()))
            .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
