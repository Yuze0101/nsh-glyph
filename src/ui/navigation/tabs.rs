//! Hard-edged tabs with ASCII-selected states.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::drag_drop::{accepts, drag_payload, payload_id};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Rung, TickRun, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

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
const TAB_KIND: &str = "tabs";
const DEFAULT_MAX_VISIBLE: u32 = 6;
const TRIGGER_WRAP: &str = "flex flex-row items-center";
const STATUS_GLYPH: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const TAB_BADGE: &str = "shrink-0 border border-border px-1 font-mono text-[11px] \
    font-bold tabular-nums text-muted-foreground";
const CLOSE: &str = "flex size-5 shrink-0 cursor-pointer items-center justify-center \
    border-0 bg-transparent text-muted-foreground hover:bg-secondary \
    hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CLOSE_HIDDEN: &str = "opacity-100";
const CLOSE_SHOWN: &str = "opacity-100";
const OVERFLOW_TRIGGER: &str = "inline-flex h-8 shrink-0 cursor-pointer items-center \
    gap-1 border border-border bg-card px-2 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const OVERFLOW_ITEM: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground";
const OVERFLOW_POPUP: &str = "border border-border bg-popover font-mono text-popover-foreground";
const DROP_BEFORE: &str = "border-l-2 border-l-primary";
const ADD_WRAP: &str = "flex shrink-0 flex-row items-center gap-1";
const ADD_TRIGGER: &str = "inline-flex size-8 shrink-0 cursor-pointer items-center justify-center \
    border border-border bg-card text-foreground hover:border-foreground hover:bg-secondary \
    hover:text-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const ADD_AT_LIMIT: &str = "inline-flex size-8 shrink-0 items-center justify-center \
    border border-border bg-muted text-muted-foreground";
const ADD_REASON: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";

#[derive(Clone)]
struct TabEntry {
    value: SharedString,
    label: SharedString,
}

#[derive(Clone, Copy)]
struct ChildIndex(Prop<u32>);

struct TabMount {
    token: Rc<()>,
    value: SharedString,
    label: SharedString,
    index: Option<Prop<u32>>,
}

#[derive(Clone)]
struct TabRegistry {
    mounted: Rc<RefCell<Vec<TabMount>>>,
    reconcile_scheduled: Rc<Cell<bool>>,
    version: Signal<u32>,
}

impl TabRegistry {
    fn new() -> Self {
        Self {
            mounted: Rc::new(RefCell::new(Vec::new())),
            reconcile_scheduled: Rc::new(Cell::new(false)),
            version: signal(0),
        }
    }

    fn schedule_bump(&self) {
        if self.reconcile_scheduled.replace(true) {
            return;
        }
        let scheduled = self.reconcile_scheduled.clone();
        let version = self.version;
        nsh_core::element::after_render(move || {
            scheduled.set(false);
            if let Some(current) = version.try_get() {
                let _ = version.try_set(current.wrapping_add(1));
            }
        });
    }

    fn register(
        &self,
        token: &Rc<()>,
        value: SharedString,
        label: SharedString,
        index: Option<Prop<u32>>,
    ) {
        let changed = {
            let mut mounted = self.mounted.borrow_mut();
            match mounted
                .iter_mut()
                .find(|mount| Rc::ptr_eq(&mount.token, token))
            {
                Some(mount) => {
                    let changed = mount.value != value || mount.label != label;
                    mount.value = value;
                    mount.label = label;
                    if mount.index.is_none() {
                        mount.index = index;
                    }
                    changed
                }
                None => {
                    mounted.push(TabMount {
                        token: token.clone(),
                        value,
                        label,
                        index,
                    });
                    true
                }
            }
        };
        if changed {
            self.schedule_bump();
        }
    }

    fn unregister(&self, token: &Rc<()>) {
        let removed = {
            let mut mounted = self.mounted.borrow_mut();
            let before = mounted.len();
            mounted.retain(|mount| !Rc::ptr_eq(&mount.token, token));
            mounted.len() != before
        };
        if removed {
            self.schedule_bump();
        }
    }

    fn position_changed(&self) {
        self.schedule_bump();
    }

    fn ordered(&self) -> Vec<TabEntry> {
        let mut rows: Vec<(Option<usize>, usize, TabEntry)> = self
            .mounted
            .borrow()
            .iter()
            .enumerate()
            .map(|(ordinal, mount)| {
                (
                    mount.index.map(|index| index.get() as usize),
                    ordinal,
                    TabEntry {
                        value: mount.value.clone(),
                        label: mount.label.clone(),
                    },
                )
            })
            .collect();
        rows.sort_by_key(|(index, ordinal, _)| (index.is_none(), index.unwrap_or(0), *ordinal));
        let mut out: Vec<TabEntry> = Vec::with_capacity(rows.len());
        for (_, _, entry) in rows {
            if !out.iter().any(|seen| seen.value == entry.value) {
                out.push(entry);
            }
        }
        out
    }

    fn position(&self, value: &str) -> Option<usize> {
        self.ordered()
            .iter()
            .position(|entry| entry.value.as_str() == value)
    }

    fn order(&self) -> Vec<SharedString> {
        self.ordered()
            .into_iter()
            .map(|entry| entry.value)
            .collect()
    }

    fn move_entry(&self, from: usize, to: usize) -> Vec<SharedString> {
        let mut order = self.order();
        if from < order.len() && to < order.len() && from != to {
            let moved = order.remove(from);
            order.insert(to, moved);
        }
        order
    }
}

#[derive(Clone)]
struct TabsContext {
    value: Memo<SharedString>,
    previous: Signal<SharedString>,
    phase: Signal<u32>,
    select: Rc<dyn Fn(SharedString)>,
    close: Rc<dyn Fn(SharedString)>,
    add: Rc<dyn Fn()>,
    reorder: Rc<dyn Fn(Vec<SharedString>)>,
    registry: TabRegistry,
    reorderable: bool,
    orientation: TabsOrientation,
}

#[derive(Clone, Copy)]
struct ListContext {
    variant: TabsListVariant,
    max_visible: u32,
}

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
         text-[13px] font-bold text-muted-foreground hover:text-foreground \
         selected:text-foreground \
         focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
         disabled:pointer-events-none disabled:text-muted-foreground",
        match orientation {
            TabsOrientation::Horizontal => "",
            TabsOrientation::Vertical => "w-full items-start",
        },
        match variant {
            TabsListVariant::Boxed => {
                "px-3 border border-transparent selected:border-border selected:bg-background \
                 selected:text-foreground"
            }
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
    /// Enables drag and Alt+Arrow reordering; the app applies `onReorder`.
    #[prop(default)]
    pub reorderable: Prop<bool>,
    /// The list and content panels.
    pub children: Prop<Children>,
}

/// Events emitted by [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// A tab was selected.
    #[args(value)]
    ValueChange(SharedString),
    /// A closable tab asked to close.
    #[args(value)]
    Close(SharedString),
    /// The add control asked for a new tab; the app appends it.
    Add,
    /// Tabs were reordered by drag or Alt+Arrow; the app applies the order.
    #[args(order)]
    Reorder(Vec<SharedString>),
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
    let registry_store = stored(None::<TabRegistry>);
    let registry = registry_store.with(|slot| slot.get_or_insert_with(TabRegistry::new).clone());
    let close = Rc::new(move |value: SharedString| cx.emit(TabsEvent::Close(value)));
    let add = Rc::new(move || cx.emit(TabsEvent::Add));
    let reorder = Rc::new(move |order: Vec<SharedString>| cx.emit(TabsEvent::Reorder(order)));
    provide_context(TabsContext {
        value,
        previous,
        phase,
        select: Rc::new(move |next: SharedString| {
            own.set(next.clone());
            cx.emit(TabsEvent::ValueChange(next));
        }),
        close,
        add,
        reorder,
        registry,
        reorderable: props.reorderable.get_untracked(),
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
    /// Tabs shown inline before folding the rest into a `+N` menu.
    #[prop(default = DEFAULT_MAX_VISIBLE)]
    pub max_visible: Prop<u32>,
    /// Shows a `+` control after the tabs for adding a tab.
    #[prop(default)]
    pub addable: Prop<bool>,
    /// The largest number of tabs the list holds before `+` disables.
    #[prop(default = 12)]
    pub max_tabs: Prop<u32>,
    /// Spoken list label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Tab triggers.
    pub children: Prop<Children>,
}

/// A row or column of tab triggers.
#[component]
pub fn TabsList(props: TabsListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tabs = use_context::<TabsContext>();
    let orientation = tabs
        .as_ref()
        .map_or(TabsOrientation::Horizontal, |context| context.orientation);
    let variant = props.variant.get_untracked();
    let max_visible = props.max_visible;
    provide_context(ListContext {
        variant,
        max_visible: max_visible.get_untracked(),
    });
    nsh_base::tabs()
        .orientation(Some(match orientation {
            TabsOrientation::Horizontal => Axis::Horizontal,
            TabsOrientation::Vertical => Axis::Vertical,
        }))
        .accessibility_label(props.accessibility_label)
        .app_class(move || Some(list_classes(props.variant.get(), orientation)))
        .children_each(props.children, |child, at| {
            tab_position()
                .index(Prop::bind(move || at.index() as u32))
                .child(child)
        })
        .child(overflow_control(tabs.clone(), max_visible))
        .child(add_control(tabs, props.addable, props.max_tabs))
}

/// Props for [`TabPosition`].
#[derive(Debug, Clone, PartialEq, Props)]
struct TabPositionProps {
    /// The child's current index among the tab list's children.
    index: Prop<u32>,
    /// The tab trigger.
    children: Prop<Children>,
}

/// Places one child of a [`TabsList`] and provides its current index.
#[component]
fn TabPosition(props: TabPositionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(ChildIndex(props.index));
    view().child(props.children)
}

fn overflow_control(tabs: Option<TabsContext>, max_visible: Prop<u32>) -> AnyElement {
    let Some(tabs) = tabs else {
        return view().into_element();
    };
    dynamic(move || {
        let _ = tabs.registry.version.get();
        let max = max_visible.get().max(1) as usize;
        let entries = tabs.registry.ordered();
        if entries.len() <= max {
            return None;
        }
        let overflow: Vec<TabEntry> = entries.into_iter().skip(max).collect();
        let selected = tabs.value.get();
        let selected_overflow = overflow.iter().any(|entry| entry.value == selected);
        let mut trigger = view()
            .role(AccessibilityRole::Button)
            .label(format!("Show {} more tabs", overflow.len()))
            .focusable(true)
            .app_class(Some(SharedString::from(OVERFLOW_TRIGGER)))
            .child(text(format!("+{}", overflow.len())));
        if selected_overflow {
            trigger = trigger.child(
                text("●")
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(STATUS_GLYPH))),
            );
        }
        let mut menu = nsh_base::menu()
            .popup_class(Some(SharedString::from(OVERFLOW_POPUP)))
            .trigger(trigger);
        let mut rows = view().flex_col().p_1();
        for entry in overflow {
            let is_selected = entry.value == selected;
            let value = entry.value.clone();
            let select = tabs.select.clone();
            rows = rows.child(
                nsh_base::menu_item()
                    .app_class(Some(SharedString::from(OVERFLOW_ITEM)))
                    .on_select(move || select(value.clone()))
                    .child(text(format!(
                        "{}{}",
                        if is_selected { "[✓] " } else { "" },
                        entry.label
                    ))),
            );
        }
        menu = menu.child(rows);
        Some(menu.into_element())
    })
    .into_element()
}

fn add_control(tabs: Option<TabsContext>, addable: Prop<bool>, max_tabs: Prop<u32>) -> AnyElement {
    let Some(tabs) = tabs else {
        return view().into_element();
    };
    dynamic(move || {
        if !addable.get() {
            return None;
        }
        let _ = tabs.registry.version.get();
        let count = tabs.registry.ordered().len();
        let limit = max_tabs.get().max(1) as usize;
        let at_limit = count >= limit;
        let label = if at_limit {
            format!("Add tab (maximum {limit} tabs)")
        } else {
            "Add tab".to_owned()
        };
        let add = tabs.add.clone();
        let trigger = view()
            .role(AccessibilityRole::Button)
            .label(label)
            .disabled(at_limit)
            .focusable(!at_limit)
            .accessibility_state(move || AccessibilityState {
                disabled: at_limit,
                ..AccessibilityState::default()
            })
            .app_class(Some(SharedString::from(if at_limit {
                ADD_AT_LIMIT
            } else {
                ADD_TRIGGER
            })))
            .on_press(move |_: &()| {
                if !at_limit {
                    add();
                }
            })
            .child(if Dialect::current().has_pixel() {
                pixel_icon_inline("plus", PixelIconSize::Sm, PixelIconTone::Inherit)
            } else {
                text("+").into_element()
            });
        let mut row = view().app_class(Some(SharedString::from(ADD_WRAP)));
        row = row.child(trigger);
        if at_limit {
            row = row.child(
                text(format!("[i] Max {limit} tabs"))
                    .app_class(Some(SharedString::from(ADD_REASON))),
            );
        }
        Some(row.into_element())
    })
    .into_element()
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
    /// Draws a close control and enables Delete to close.
    #[prop(default)]
    pub closable: Prop<bool>,
    /// Marks the tab unread with a dot and spoken status.
    #[prop(default)]
    pub unread: Prop<bool>,
    /// Marks the tab running with a glyph and spoken status.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A compact trailing badge such as a count or exit code.
    pub badge: Prop<Option<SharedString>>,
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
    let list = use_context::<ListContext>().unwrap_or(ListContext {
        variant: TabsListVariant::Boxed,
        max_visible: DEFAULT_MAX_VISIBLE,
    });
    let variant = list.variant;
    let value = props.value;
    let label = props.label;
    let token = Rc::new(());
    let child_index = use_context::<ChildIndex>().map(|index| index.0);
    if let Some(context) = &tabs {
        let initial_value = value.get_untracked();
        let initial_label = label
            .get_untracked()
            .unwrap_or_else(|| initial_value.clone());
        context
            .registry
            .register(&token, initial_value, initial_label, child_index);
        let effect_registry = context.registry.clone();
        let effect_token = token.clone();
        effect(move || {
            let current = value.get();
            let current_label = label.get().unwrap_or_else(|| current.clone());
            effect_registry.register(&effect_token, current, current_label, child_index);
        });
        if let Some(index) = child_index {
            let last_index = stored(untracked(|| index.get()));
            let index_registry = context.registry.clone();
            effect(move || {
                let current = index.get();
                if last_index.replace(current) != current {
                    index_registry.position_changed();
                }
            });
        }
        let cleanup_registry = context.registry.clone();
        cleanup(move || cleanup_registry.unregister(&token));
    }
    let overflowed = {
        let registry = tabs.as_ref().map(|context| context.registry.clone());
        let max = list.max_visible.max(1) as usize;
        computed(move || {
            let Some(registry) = &registry else {
                return false;
            };
            let _ = registry.version.get();
            registry
                .position(value.get().as_str())
                .is_some_and(|index| index >= max)
        })
    };
    let selected = {
        let tabs = tabs.clone();
        computed(move || {
            tabs.as_ref()
                .is_some_and(|context| context.value.get() == value.get())
        })
    };
    let reorderable = tabs.as_ref().is_some_and(|context| context.reorderable);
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
            props.unread.get().then(|| {
                text("●")
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(STATUS_GLYPH)))
            })
        }))
        .child(dynamic(move || {
            props.running.get().then(|| {
                text("[~]")
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(STATUS_GLYPH)))
            })
        }))
        .child(dynamic(move || {
            let label = label.get()?;
            let rendered = if props.closable.get() && !Dialect::current().has_pixel() {
                SharedString::from(format!("{label}×"))
            } else {
                label
            };
            Some(text(rendered).into_element())
        }))
        .child(dynamic(move || {
            props.badge.get().map(|badge| {
                text(badge)
                    .app_class(Some(SharedString::from(TAB_BADGE)))
                    .into_element()
            })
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
    let press_tabs = tabs.clone();
    let tab = nsh_base::tab()
        .selected(move || selected.get())
        .disabled(move || props.disabled.get() || overflowed.get())
        .accessibility_label(move || props.accessibility_label.get().or_else(|| label.get()))
        .accessibility_description(Prop::bind(move || {
            let mut parts = Vec::new();
            if props.unread.get() {
                parts.push("Unread");
            }
            if props.running.get() {
                parts.push("Running");
            }
            if props.closable.get() {
                parts.push("Closable, Delete to close");
            }
            (!parts.is_empty()).then(|| SharedString::from(parts.join(", ")))
        }))
        .on_press(move || {
            if let Some(tabs) = &press_tabs {
                (tabs.select)(value.get_untracked());
            }
        })
        .app_class(Some(trigger_classes(variant, orientation)))
        .child(body);
    let drop_over = signal(false);
    let key_tabs = tabs.clone();
    let close_tabs = tabs.clone();
    let mut wrapper = view()
        .app_class(move || {
            Some(cn([
                TRIGGER_WRAP,
                if drop_over.get() { DROP_BEFORE } else { "" },
            ]))
        })
        .style_when(move || overflowed.get(), |style| style.hidden())
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            let Some(context) = &key_tabs else {
                return;
            };
            if event.key.as_str() == "Delete" && props.closable.get_untracked() {
                (context.close)(value.get_untracked());
                return;
            }
            if !context.reorderable || !event.modifiers.alt {
                return;
            }
            let delta = match event.key.as_str() {
                "ArrowLeft" => -1,
                "ArrowRight" => 1,
                _ => return,
            };
            let order = context.registry.order();
            let Some(from) = order
                .iter()
                .position(|id| id.as_str() == value.get_untracked().as_str())
            else {
                return;
            };
            let to = (from as i32 + delta).clamp(0, order.len() as i32 - 1) as usize;
            if from == to {
                return;
            }
            let reordered = context.registry.move_entry(from, to);
            (context.reorder)(reordered);
        })
        .child(tab);
    if let Some(context) = close_tabs {
        let close_selected = selected;
        wrapper = wrapper.child(dynamic(move || {
            if !props.closable.get() || !Dialect::current().has_pixel() {
                return None;
            }
            let close_label = props.label.get().unwrap_or_else(|| value.get());
            let close_context = context.clone();
            Some(
                view()
                    .role(AccessibilityRole::Button)
                    .label(format!("Close {close_label}"))
                    .focusable(true)
                    .app_class(Some(cn([
                        CLOSE,
                        if close_selected.get() {
                            CLOSE_SHOWN
                        } else {
                            CLOSE_HIDDEN
                        },
                    ])))
                    .on_press(move |_: &()| {
                        if !untracked(|| props.disabled.get()) {
                            (close_context.close)(value.get_untracked());
                        }
                    })
                    .child(pixel_icon_inline(
                        "close",
                        PixelIconSize::Xs,
                        PixelIconTone::Muted,
                    ))
                    .into_element(),
            )
        }));
    }
    if reorderable && Dialect::current().has_pointer() {
        let drop_tabs = tabs.clone();
        let preview_label = props.label;
        let preview_value = value;
        wrapper = wrapper
            .drag_value(move || {
                DragValue::new(drag_payload(TAB_KIND, preview_value.get().as_str()))
            })
            .drag_preview(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(
                        "flex w-fit flex-row items-center gap-2 border border-primary \
                         bg-background px-2 py-1 font-mono text-[13px] font-bold text-foreground",
                    )))
                    .child(text(move || {
                        preview_label.get().unwrap_or_else(|| preview_value.get())
                    })),
            )
            .can_drop(CanDrop::new(move |drag: &DragValue| {
                accepts(drag, Some(TAB_KIND))
                    && payload_id(drag)
                        .is_some_and(|id| id.as_str() != value.get_untracked().as_str())
            }))
            .on_drag_enter(move |_: &DragEvent| drop_over.set(true))
            .on_drag_over(move |_: &DragEvent| drop_over.set(true))
            .on_drag_leave(move |_: &DragEvent| drop_over.set(false))
            .on_drop(move |event: &DragEvent| {
                drop_over.set(false);
                let Some(context) = &drop_tabs else {
                    return;
                };
                if !context.reorderable {
                    return;
                }
                let Some(dragged) = payload_id(&event.value) else {
                    return;
                };
                let order = context.registry.order();
                let Some(from) = order.iter().position(|id| *id == dragged) else {
                    return;
                };
                let Some(to) = context.registry.position(value.get_untracked().as_str()) else {
                    return;
                };
                if from == to {
                    return;
                }
                let reordered = context.registry.move_entry(from, to);
                (context.reorder)(reordered);
            });
    }
    wrapper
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
            SharedString::from(TRIGGER_WRAP),
            SharedString::from(STATUS_GLYPH),
            SharedString::from(TAB_BADGE),
            SharedString::from(CLOSE),
            SharedString::from(CLOSE_HIDDEN),
            SharedString::from(CLOSE_SHOWN),
            SharedString::from(OVERFLOW_TRIGGER),
            SharedString::from(OVERFLOW_ITEM),
            SharedString::from(OVERFLOW_POPUP),
            SharedString::from(DROP_BEFORE),
            SharedString::from(ADD_WRAP),
            SharedString::from(ADD_TRIGGER),
            SharedString::from(ADD_AT_LIMIT),
            SharedString::from(ADD_REASON),
            SharedString::from(
                "flex w-fit flex-row items-center gap-2 border border-primary \
                 bg-background px-2 py-1 font-mono text-[13px] font-bold text-foreground",
            ),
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
