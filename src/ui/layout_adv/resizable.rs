//! Hard-edged resizable panels on `nsh/base`'s native drag behavior.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_base::{ResizeHandleContext, ResizeHandleState};
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;

use crate::ui::foundation::dialect::Dialect;

/// Orientation of a resizable group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ResizableOrientation {
    /// Panels side by side.
    #[default]
    Horizontal,
    /// Panels stacked.
    Vertical,
}

impl ResizableOrientation {
    fn axis(self) -> Axis {
        match self {
            ResizableOrientation::Horizontal => Axis::Horizontal,
            ResizableOrientation::Vertical => Axis::Vertical,
        }
    }
}

const GROUP: &str = "flex h-full min-h-0 min-w-0 w-full overflow-hidden bg-background \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PANEL: &str = "min-h-0 min-w-0 overflow-hidden";
const HANDLE: &str = "flex items-center justify-center bg-border hover:bg-primary \
    hover:text-primary-foreground active:bg-primary active:text-primary-foreground \
    focus-visible:bg-primary focus-visible:text-primary-foreground";
const THUMB: &str = "h-7 w-2 border border-border bg-card \
    hover:border-primary hover:bg-primary hover:text-primary-foreground \
    focus-visible:border-primary active:border-primary active:bg-primary \
    active:text-primary-foreground";
const GRIP_FRAME_VERTICAL: &str = "group flex h-7 w-3.5 items-center justify-center";
const GRIP_FRAME_HORIZONTAL: &str = "group flex h-3.5 w-7 items-center justify-center";
const GRIP_GRID: &str = "flex flex-col gap-0.5";
const GRIP_ROW: &str = "flex flex-row gap-0.5";
const GRIP_DOT: &str = "size-0.5 shrink-0 bg-muted-foreground \
    group-hover:bg-primary group-hover:text-primary-foreground \
    group-active:bg-primary group-active:text-primary-foreground";
const READOUT: &str = "whitespace-nowrap border border-primary bg-background px-1 \
    font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const COLLAPSE_BAR: &str = "flex min-h-7 shrink-0 flex-row items-center justify-between gap-2 \
    border-b border-border bg-background px-2 py-1 font-mono text-[11px] text-muted-foreground";
const COLLAPSE_BAR_RAIL: &str = "flex h-full w-full shrink-0 flex-col items-center \
    justify-start bg-background px-0 py-1 font-mono text-[11px] \
    text-muted-foreground";
const COLLAPSE_TITLE: &str = "min-w-0 flex-1 truncate font-mono text-[11px] font-bold \
    text-muted-foreground";
const COLLAPSE_BUTTON: &str = "flex h-5 shrink-0 cursor-pointer items-center justify-center \
    border border-border bg-card px-1.5 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const COLLAPSE_RAIL_BUTTON: &str = "flex h-5 w-5 shrink-0 cursor-pointer items-center \
    justify-center border border-border bg-card font-mono text-[11px] font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const PANEL_BODY: &str = "flex h-full min-h-0 min-w-0 flex-1 flex-col overflow-hidden";
const PANEL_CONTENT: &str = "min-h-0 min-w-0 flex-1 overflow-hidden";

const DEFAULT_STEP: f32 = 20.0;
const DEFAULT_NARROW_STACK: Option<f32> = None;
const DEFAULT_MIN_SIZE: f32 = 100.0;

pub(crate) fn matrix_grip(axis: Axis) -> AnyElement {
    let horizontal = axis == Axis::Vertical;
    let frame = if horizontal {
        GRIP_FRAME_HORIZONTAL
    } else {
        GRIP_FRAME_VERTICAL
    };
    let rows = if horizontal { 2 } else { 4 };
    let columns = if horizontal { 4 } else { 2 };
    let mut grid = view().app_class(Some(SharedString::from(GRIP_GRID)));
    for _ in 0..rows {
        let mut row = view().app_class(Some(SharedString::from(GRIP_ROW)));
        for _ in 0..columns {
            row = row.child(
                view()
                    .app_class(Some(SharedString::from(GRIP_DOT)))
                    .into_element(),
            );
        }
        grid = grid.child(row);
    }
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(frame)))
        .child(grid)
        .into_element()
}

fn load_group_sizes(key: &str) -> Option<Vec<f32>> {
    let stored = Storage::get_item(key)?;
    let sizes: Vec<f32> = serde_json::from_str(&stored).ok()?;
    (!sizes.is_empty() && sizes.iter().all(|value| value.is_finite() && *value > 0.0))
        .then_some(sizes)
}

fn store_group_sizes(key: &str, sizes: &[f32]) {
    if let Ok(encoded) = serde_json::to_string(sizes)
        && Storage::set_item(key, encoded).is_err()
    {
        log::warn!("ResizablePanelGroup: could not remember sizes for `{key}`");
    }
}

fn panel_store_key(key: &str) -> String {
    format!("{key}/panel")
}

fn load_panel_size(key: &str) -> Option<f32> {
    let value: f32 = Storage::get_item(&panel_store_key(key))?.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

fn store_panel_size(key: &str, size: f32) {
    if Storage::set_item(panel_store_key(key), size.to_string()).is_err() {
        log::warn!("ResizablePanel: could not remember size for `{key}`");
    }
}

#[derive(Clone, Copy, Debug)]
struct PanelLimits {
    min_size: f32,
    max_size: Option<f32>,
}

impl Default for PanelLimits {
    fn default() -> Self {
        Self {
            min_size: DEFAULT_MIN_SIZE,
            max_size: None,
        }
    }
}

#[derive(Clone)]
struct ResizeEnhanceContext {
    sizes: Signal<Option<Vec<f32>>>,
    live_sizes: Signal<Vec<f32>>,
    next: Rc<Cell<usize>>,
    count: Rc<Cell<usize>>,
    initial: Rc<RefCell<Vec<Option<f32>>>>,
    limits: Rc<RefCell<Vec<PanelLimits>>>,
    container_width: Signal<f32>,
    container_height: Signal<f32>,
    axis: Signal<Axis>,
    reset_on_double_click: Signal<bool>,
}

impl ResizeEnhanceContext {
    fn take_index(&self, initial: Option<f32>) -> usize {
        let index = self.next.get();
        self.next.set(index + 1);
        if index >= self.count.get() {
            self.count.set(index + 1);
        }
        let mut values = self.initial.borrow_mut();
        if values.len() <= index {
            values.resize(index + 1, None);
        }
        if values[index].is_none() {
            values[index] = initial;
        }
        let mut limits = self.limits.borrow_mut();
        if limits.len() <= index {
            limits.resize(index + 1, PanelLimits::default());
        }
        index
    }

    fn set_limits(&self, index: usize, limits: PanelLimits) {
        let mut current = self.limits.borrow_mut();
        if current.len() <= index {
            current.resize(index + 1, PanelLimits::default());
        }
        current[index] = limits;
    }

    fn current_limits(&self) -> Vec<PanelLimits> {
        let count = self.count.get();
        let mut limits = self.limits.borrow().clone();
        if limits.len() < count {
            limits.resize(count, PanelLimits::default());
        }
        limits
    }

    fn current_sizes(&self) -> Option<Vec<f32>> {
        if let Some(sizes) = self.sizes.get() {
            return Some(sizes);
        }
        self.fallback_sizes()
    }

    fn fallback_sizes(&self) -> Option<Vec<f32>> {
        let count = self.count.get();
        if count == 0 {
            return None;
        }
        let total = match self.axis.get() {
            Axis::Horizontal => self.container_width.get(),
            Axis::Vertical => self.container_height.get(),
        };
        let fallback = if total.is_finite() && total > 0.0 {
            (total / count as f32).max(DEFAULT_MIN_SIZE)
        } else {
            160.0
        };
        let initial = self.initial.borrow();
        Some(
            (0..count)
                .map(|index| {
                    initial
                        .get(index)
                        .and_then(|value| *value)
                        .unwrap_or(fallback)
                })
                .collect(),
        )
    }

    fn live_sizes(&self) -> Vec<f32> {
        let live = self.live_sizes.get();
        if live.iter().any(|size| size.is_finite() && *size > 0.0) {
            return live;
        }
        self.fallback_sizes().unwrap_or_default()
    }

    fn nudge(&self, delta: f32) -> Option<Vec<f32>> {
        let mut sizes = self.current_sizes()?;
        let limits = self.current_limits();
        nudge_sizes(&mut sizes, delta, &limits).then_some(sizes)
    }

    fn edge(&self, start: bool) -> Option<Vec<f32>> {
        let mut sizes = self.current_sizes()?;
        let limits = self.current_limits();
        edge_sizes(&mut sizes, start, &limits).then_some(sizes)
    }
}

fn pair_bounds(sizes: &[f32], limits: &[PanelLimits]) -> Option<(f32, f32)> {
    if sizes.len() < 2 {
        return None;
    }
    let total = sizes[0] + sizes[1];
    if !total.is_finite() || total <= 0.0 {
        return None;
    }
    let a = limits.first().copied().unwrap_or_default();
    let b = limits.get(1).copied().unwrap_or_default();
    let min_a = a.min_size.max(0.0);
    let min_b = b.min_size.max(0.0);
    let low = min_a.max(b.max_size.map_or(0.0, |max| total - max));
    let high = a
        .max_size
        .map_or(total - min_b, |max| max.min(total - min_b));
    (low <= high).then_some((low, high))
}

fn nudge_sizes(sizes: &mut [f32], delta: f32, limits: &[PanelLimits]) -> bool {
    let Some((low, high)) = pair_bounds(sizes, limits) else {
        return false;
    };
    let next = (sizes[0] + delta).clamp(low, high);
    apply_pair(sizes, next)
}

fn edge_sizes(sizes: &mut [f32], start: bool, limits: &[PanelLimits]) -> bool {
    let Some((low, high)) = pair_bounds(sizes, limits) else {
        return false;
    };
    apply_pair(sizes, if start { low } else { high })
}

fn apply_pair(sizes: &mut [f32], next_a: f32) -> bool {
    let total = sizes[0] + sizes[1];
    let change = next_a - sizes[0];
    if change.abs() < f32::EPSILON {
        return false;
    }
    sizes[0] = next_a;
    sizes[1] = total - next_a;
    true
}

fn current_axis(
    orientation: ResizableOrientation,
    stack_below: Option<f32>,
    width: f32,
    panels: usize,
) -> Axis {
    if panels > 1 && stack_below.is_some_and(|limit| width > 0.0 && width < limit) {
        Axis::Vertical
    } else {
        orientation.axis()
    }
}

/// Context passed to a custom `ResizablePanelGroup` handle renderer.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ResizablePanelHandleContext {
    /// The boundary after the `index`th visible panel.
    pub index: u32,
    /// The orientation the handle resizes along.
    pub orientation: ResizableOrientation,
    /// Whether the pointer is dragging this handle.
    pub dragging: bool,
    /// Current panel sizes along the orientation in points, in layout order.
    /// Updated live during a drag.
    pub sizes: Vec<f32>,
}

/// Props for `ResizablePanelGroup`.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResizablePanelGroupProps {
    /// Panel direction.
    #[prop(default)]
    pub orientation: Prop<ResizableOrientation>,
    /// Draws a visible grip on each divider.
    #[prop(default)]
    pub with_handle: Prop<bool>,
    /// Custom handle content, replacing the default grip and drag readout.
    /// Its context carries the live panel sizes during a drag.
    pub render_handle: Prop<Option<Renderer<ResizablePanelHandleContext>>>,
    /// Locks the handles.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Points moved by a keyboard step.
    #[prop(default = DEFAULT_STEP)]
    pub step: Prop<f32>,
    /// Double-clicking a divider restores declared panel sizes.
    #[prop(default = true)]
    pub reset_on_double_click: Prop<bool>,
    /// Stacks panels vertically below this width in points.
    #[prop(default = DEFAULT_NARROW_STACK)]
    pub stack_below: Prop<Option<f32>>,
    /// Saves the panel sizes under this key and restores them on mount.
    pub remember_key: Prop<Option<SharedString>>,
    /// Spoken label for each resize handle.
    pub handle_accessibility_label: Prop<Option<SharedString>>,
    /// Panels.
    pub children: Prop<Children>,
}

/// Events emitted by `ResizablePanelGroup`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelGroupEvent {
    /// Dragging ended with the visible panels' sizes.
    #[args(sizes)]
    Resize(Vec<f32>),
}

/// A group of panels resized by native drags or keyboard steps.
#[component]
pub fn ResizablePanelGroup(
    props: ResizablePanelGroupProps,
    cx: Scope<ResizablePanelGroupEvent>,
) -> impl IntoElement {
    let remember_key = props.remember_key;
    let initial_sizes = remember_key
        .get_untracked()
        .as_deref()
        .and_then(load_group_sizes);
    let sizes = signal(initial_sizes);
    let live_sizes = signal(Vec::<f32>::new());
    let next = Rc::new(Cell::new(0));
    let count = Rc::new(Cell::new(0));
    let initial = Rc::new(RefCell::new(Vec::<Option<f32>>::new()));
    let limits = Rc::new(RefCell::new(Vec::<PanelLimits>::new()));
    let container_width = signal(0.0_f32);
    let container_height = signal(0.0_f32);
    let axis = signal(props.orientation.get_untracked().axis());
    let reset_on_double_click = signal(props.reset_on_double_click.get_untracked());
    let context = ResizeEnhanceContext {
        sizes,
        live_sizes,
        next,
        count: count.clone(),
        initial,
        limits,
        container_width,
        container_height,
        axis,
        reset_on_double_click,
    };
    provide_context(context.clone());
    let context_for_axis = context.clone();

    effect(move || {
        let next = props.reset_on_double_click.get();
        if reset_on_double_click.get_untracked() != next {
            untracked(|| reset_on_double_click.set(next));
        }
    });

    effect(move || {
        let width = container_width.get();
        let next_axis = current_axis(
            props.orientation.get(),
            props.stack_below.get(),
            width,
            context_for_axis.count.get(),
        );
        if axis.get_untracked() != next_axis {
            untracked(|| axis.set(next_axis));
        }
    });

    let key_context = context.clone();
    let with_handle = props.with_handle;
    let custom_handle = props.render_handle;
    let step = props.step;
    let orientation = props.orientation;
    let stack_below = props.stack_below;
    let axis_for_layout = axis;
    let ctx_for_readout = context.clone();
    let context_for_keys = context.clone();
    let handle_label = props.handle_accessibility_label;
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            handle_label
                .get()
                .unwrap_or_else(|| SharedString::from("Resizable panels"))
        })
        .focusable(move || !props.disabled.get())
        .app_class(Some(SharedString::from(GROUP)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing || props.disabled.get_untracked() {
                return;
            }
            let effective = current_axis(
                orientation.get_untracked(),
                stack_below.get_untracked(),
                container_width.get_untracked(),
                context_for_keys.count.get(),
            );
            let amount = step.get_untracked().max(1.0);
            let next = match (effective, event.key.as_str()) {
                (_, "Home") => context_for_keys.edge(true),
                (_, "End") => context_for_keys.edge(false),
                (Axis::Horizontal, "ArrowLeft") => context_for_keys.nudge(-amount),
                (Axis::Horizontal, "ArrowRight") => context_for_keys.nudge(amount),
                (Axis::Vertical, "ArrowUp") => context_for_keys.nudge(-amount),
                (Axis::Vertical, "ArrowDown") => context_for_keys.nudge(amount),
                _ => None,
            };
            let Some(next) = next else {
                return;
            };
            untracked(|| context_for_keys.sizes.set(Some(next.clone())));
            if let Some(key) = remember_key.get_untracked() {
                store_group_sizes(key.as_str(), &next);
            }
            cx.emit(ResizablePanelGroupEvent::Resize(next));
        })
        .child(
            nsh_base::resizable_panel_group()
                .axis(move || axis_for_layout.get())
                .disabled(props.disabled)
                .handle_class(Some(SharedString::from(HANDLE)))
                .render_handle(move |handle: &ResizeHandleContext| {
                    let ctx = ctx_for_readout.clone();
                    let handle_index = handle.index;
                    let index = handle_index as usize;
                    let state = handle.state;
                    let handle_axis = handle.axis;
                    dynamic(move || {
                        let dragging = state == ResizeHandleState::Dragging;
                        let orientation = match handle_axis {
                            Axis::Horizontal => ResizableOrientation::Horizontal,
                            Axis::Vertical => ResizableOrientation::Vertical,
                        };
                        if let Some(render) = custom_handle.get() {
                            let context = ResizablePanelHandleContext {
                                index: handle_index,
                                orientation,
                                dragging,
                                sizes: ctx.live_sizes(),
                            };
                            return render.render(index.to_string(), context).into_element();
                        }
                        if dragging {
                            let live = ctx.live_sizes();
                            let size = live
                                .get(index)
                                .copied()
                                .filter(|size| size.is_finite() && *size > 0.0)
                                .or_else(|| {
                                    ctx.sizes.get().and_then(|sizes| sizes.get(index).copied())
                                })
                                .or_else(|| {
                                    ctx.initial.borrow().get(index).and_then(|value| *value)
                                });
                            if let Some(size) = size {
                                let label = if !Dialect::current().has_pixel() {
                                    let columns =
                                        (size / Dialect::current().cell_width()).round().max(1.0)
                                            as u32;
                                    format!("⟨ {columns}col ⟩")
                                } else {
                                    format!("⟨ {}px ⟩", size.round() as i32)
                                };
                                return text(label)
                                    .app_class(Some(SharedString::from(READOUT)))
                                    .into_element();
                            }
                        }
                        if with_handle.get() {
                            matrix_grip(handle_axis)
                        } else {
                            view().accessibility_elements_hidden(true).into_element()
                        }
                    })
                })
                .handle_accessibility_label(props.handle_accessibility_label)
                .on_resize(move |points: &Vec<Points>| {
                    let values: Vec<f32> = points.iter().map(|value| value.0).collect();
                    untracked(|| key_context.sizes.set(Some(values.clone())));
                    if let Some(key) = remember_key.get_untracked() {
                        store_group_sizes(key.as_str(), &values);
                    }
                    cx.emit(ResizablePanelGroupEvent::Resize(values));
                })
                .on_layout(move |frame: &Bounds<Points>| {
                    let width = frame.size.width.0;
                    let height = frame.size.height.0;
                    if (container_width.get_untracked() - width).abs() > 0.5 {
                        untracked(|| container_width.set(width));
                    }
                    if (container_height.get_untracked() - height).abs() > 0.5 {
                        untracked(|| container_height.set(height));
                    }
                })
                .child(props.children),
        )
}

/// Props for `ResizablePanel`.
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResizablePanelProps {
    /// Preferred size in points.
    pub size: Prop<Option<f32>>,
    /// Minimum size in points.
    #[prop(default = DEFAULT_MIN_SIZE)]
    pub min_size: Prop<f32>,
    /// Maximum size in points.
    pub max_size: Prop<Option<f32>>,
    /// Keeps its size when the group resizes.
    #[prop(default)]
    pub fixed: Prop<bool>,
    /// Whether the panel is shown.
    #[prop(default = true)]
    pub visible: Prop<bool>,
    /// Controlled collapsed state.
    pub collapsed: Prop<Option<bool>>,
    /// Starts collapsed when uncontrolled.
    #[prop(default)]
    pub default_collapsed: Prop<bool>,
    /// Renders a visible collapse rail and toggle.
    #[prop(default)]
    pub collapsible: Prop<bool>,
    /// Saves this panel's size under this key and restores it on mount.
    pub remember_key: Prop<Option<SharedString>>,
    /// Visible title on an opt-in collapse bar.
    pub title: Prop<Option<SharedString>>,
    /// Panel content.
    pub children: Prop<Children>,
}

/// Events emitted by `ResizablePanel`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizablePanelEvent {
    /// The panel was resized.
    #[args(size)]
    Resize(f32),
    /// The collapse rail was toggled.
    #[args(collapsed)]
    CollapseChange(bool),
}

/// One resizable panel.
#[component]
pub fn ResizablePanel(
    props: ResizablePanelProps,
    cx: Scope<ResizablePanelEvent>,
) -> impl IntoElement {
    let context = use_context::<ResizeEnhanceContext>();
    let initial_size = props.size.get_untracked();
    let index = context
        .as_ref()
        .map(|context| context.take_index(initial_size))
        .unwrap_or(0);
    let initial_collapsed = props
        .collapsed
        .get_untracked()
        .unwrap_or_else(|| props.default_collapsed.get_untracked());
    let own_collapsed = signal(initial_collapsed);
    let collapsed = computed(move || props.collapsed.get().unwrap_or_else(|| own_collapsed.get()));
    if let Some(context) = &context {
        let context_for_limits = context.clone();
        effect(move || {
            let is_collapsed = props.collapsible.get() && collapsed.get();
            let min_size = if is_collapsed {
                24.0
            } else {
                props.min_size.get().max(0.0)
            };
            let max_size = props.max_size.get().map(|max| max.max(0.0));
            untracked(|| {
                context_for_limits.set_limits(index, PanelLimits { min_size, max_size });
            });
        });
    }
    let remember_key = props.remember_key;
    let remembered = signal(
        remember_key
            .get_untracked()
            .as_deref()
            .and_then(load_panel_size),
    );
    let base_size = props.size;
    let context_for_effective = context.clone();
    let effective_size = move || {
        if let Some(context) = &context_for_effective
            && let Some(size) = context
                .sizes
                .get()
                .and_then(|sizes| sizes.get(index).copied())
        {
            return Some(px(size));
        }
        base_size.get().map(px).or_else(|| remembered.get().map(px))
    };
    let collapsible = props.collapsible;
    let title = props.title;
    let context_for_resize = context.clone();
    let context_for_panel = context.clone();
    let context_for_layout = context.clone();
    let panel_size = move || {
        if collapsible.get() && collapsed.get() {
            return Some(px(24.0));
        }
        let reset = context_for_panel
            .as_ref()
            .is_none_or(|context| context.reset_on_double_click.get());
        if !reset
            && let Some(context) = &context_for_panel
            && let Some(size) = context
                .sizes
                .get()
                .and_then(|sizes| sizes.get(index).copied())
        {
            return Some(px(size));
        }
        effective_size()
    };
    let panel_visible = move || props.visible.get() && (collapsible.get() || !collapsed.get());
    let min_size = move || {
        px(if collapsible.get() && collapsed.get() {
            24.0
        } else {
            props.min_size.get().max(0.0)
        })
    };
    nsh_base::resizable_panel()
        .size(panel_size)
        .min_size(min_size)
        .max_size(move || props.max_size.get().map(px))
        .fixed(props.fixed)
        .visible(panel_visible)
        .on_resize(move |size: &Points| {
            let value = size.0;
            untracked(|| remembered.set(Some(value)));
            if let Some(key) = remember_key.get_untracked() {
                store_panel_size(key.as_str(), value);
            }
            if let Some(context) = &context_for_resize {
                let mut sizes = context.current_sizes().unwrap_or_default();
                if sizes.len() <= index {
                    sizes.resize(index + 1, DEFAULT_MIN_SIZE);
                }
                if sizes.get(index).copied() != Some(value) {
                    sizes[index] = value;
                    untracked(|| context.sizes.set(Some(sizes)));
                }
            }
            cx.emit(ResizablePanelEvent::Resize(value));
        })
        .app_class(Some(SharedString::from(PANEL)))
        .child(
            view()
                .app_class(Some(SharedString::from(PANEL_BODY)))
                .on_layout(move |frame: &Bounds<Points>| {
                    let Some(context) = &context_for_layout else {
                        return;
                    };
                    let value = match context.axis.get_untracked() {
                        Axis::Horizontal => frame.size.width.0,
                        Axis::Vertical => frame.size.height.0,
                    };
                    if !value.is_finite() || value <= 0.0 {
                        return;
                    }
                    let mut live = context.live_sizes.get_untracked();
                    if live.len() <= index {
                        live.resize(index + 1, 0.0);
                    }
                    if (live[index] - value).abs() > 0.5 {
                        live[index] = value;
                        untracked(|| context.live_sizes.set(live));
                    }
                })
                .child(dynamic(move || {
                    if !collapsible.get() {
                        return None;
                    }
                    let now = collapsed.get();
                    let label = title.get().unwrap_or_else(|| SharedString::from("Panel"));
                    let action = if now {
                        format!("Expand {label}")
                    } else {
                        format!("Collapse {label}")
                    };
                    let mut bar = view().app_class(Some(SharedString::from(if now {
                        COLLAPSE_BAR_RAIL
                    } else {
                        COLLAPSE_BAR
                    })));
                    if !now {
                        bar = bar
                            .child(text(label).app_class(Some(SharedString::from(COLLAPSE_TITLE))));
                    }
                    Some(
                        bar.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(action.clone())
                                .tooltip(nsh_base::tooltip().child(text(action.clone())))
                                .focusable(true)
                                .accessibility_state(move || AccessibilityState {
                                    expanded: Some(!collapsed.get()),
                                    ..AccessibilityState::default()
                                })
                                .app_class(Some(SharedString::from(if now {
                                    COLLAPSE_RAIL_BUTTON
                                } else {
                                    COLLAPSE_BUTTON
                                })))
                                .on_press(move |_: &()| {
                                    let next = !collapsed.get_untracked();
                                    if props.collapsed.get_untracked().is_none() {
                                        untracked(|| own_collapsed.set(next));
                                    }
                                    cx.emit(ResizablePanelEvent::CollapseChange(next));
                                })
                                .child(text(if now { "▸" } else { "▾ Collapse" })),
                        )
                        .into_element(),
                    )
                }))
                .child(
                    view()
                        .accessibility_elements_hidden(false)
                        .style_when(
                            move || collapsible.get() && collapsed.get(),
                            |style| style.hidden(),
                        )
                        .app_class(Some(SharedString::from(PANEL_CONTENT)))
                        .child(props.children),
                ),
        )
}

/// Props for the standalone `ResizableHandle`.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ResizableHandleProps {
    /// Drag axis.
    #[prop(default)]
    pub orientation: Prop<ResizableOrientation>,
    /// Locks dragging.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Points moved by a keyboard step.
    #[prop(default = DEFAULT_STEP)]
    pub step: Prop<f32>,
    /// Spoken handle label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Visible indicator content.
    pub children: Prop<Children>,
}

/// Events emitted by the standalone [`ResizableHandle`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResizableHandleEvent {
    /// The pointer began a drag.
    DragStart,
    /// The pointer moved along the axis.
    #[args(offset)]
    DragMove(Points),
    /// The pointer released the handle.
    #[args(offset)]
    DragEnd(Points),
    /// A keyboard step asked for a size delta.
    #[args(delta)]
    Step(f32),
}

/// A standalone resize band for custom layouts.
#[component]
pub fn ResizableHandle(
    props: ResizableHandleProps,
    cx: Scope<ResizableHandleEvent>,
) -> impl IntoElement {
    let step = props.step;
    let is_terminal = !Dialect::current().has_pixel();
    nsh_base::resize_handle()
        .axis(props.orientation.get_untracked().axis())
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .thumb_class(Some(SharedString::from(THUMB)))
        .child(props.children)
        .child(when(
            move || !is_terminal,
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .focusable(move || !props.disabled.get())
                    .on_key_down(move |event: &KeyEvent| {
                        if event.is_composing || props.disabled.get_untracked() {
                            return;
                        }
                        let delta = match (props.orientation.get_untracked(), event.key.as_str()) {
                            (ResizableOrientation::Horizontal, "ArrowLeft") => {
                                -step.get_untracked()
                            }
                            (ResizableOrientation::Horizontal, "ArrowRight") => {
                                step.get_untracked()
                            }
                            (ResizableOrientation::Vertical, "ArrowUp") => -step.get_untracked(),
                            (ResizableOrientation::Vertical, "ArrowDown") => step.get_untracked(),
                            _ => return,
                        };
                        cx.emit(ResizableHandleEvent::Step(delta));
                    })
            },
        ))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<ResizablePanelGroup>()
        .register::<ResizablePanel>()
        .register::<ResizableHandle>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            GROUP,
            PANEL,
            HANDLE,
            THUMB,
            GRIP_FRAME_VERTICAL,
            GRIP_FRAME_HORIZONTAL,
            GRIP_GRID,
            GRIP_ROW,
            GRIP_DOT,
            READOUT,
            COLLAPSE_BAR,
            COLLAPSE_BAR_RAIL,
            COLLAPSE_TITLE,
            COLLAPSE_BUTTON,
            COLLAPSE_RAIL_BUTTON,
            PANEL_BODY,
            PANEL_CONTENT,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn step_nudge_keeps_both_panels_above_the_minimum() {
        let limits = [PanelLimits::default(), PanelLimits::default()];
        let mut moved = vec![180.0, 200.0];
        assert!(nudge_sizes(&mut moved, 20.0, &limits));
        assert_eq!(moved, vec![200.0, 180.0]);
        let mut clamped = vec![180.0, 200.0];
        assert!(nudge_sizes(&mut clamped, 500.0, &limits));
        assert_eq!(clamped[0], 280.0);
        assert_eq!(clamped[1], 100.0);
        let mut single = vec![180.0];
        assert!(!nudge_sizes(&mut single, 20.0, &limits));
    }

    #[test]
    fn home_and_end_respect_declared_panel_limits() {
        let limits = [
            PanelLimits {
                min_size: 140.0,
                max_size: Some(260.0),
            },
            PanelLimits {
                min_size: 120.0,
                max_size: Some(320.0),
            },
        ];
        let mut sizes = vec![200.0, 260.0];
        assert!(edge_sizes(&mut sizes, true, &limits));
        assert_eq!(sizes, vec![140.0, 320.0]);
        assert!(edge_sizes(&mut sizes, false, &limits));
        assert_eq!(sizes, vec![260.0, 200.0]);
        let mut narrow = vec![180.0, 200.0];
        assert!(edge_sizes(&mut narrow, true, &limits));
        assert_eq!(narrow, vec![140.0, 240.0]);
    }

    #[test]
    fn narrow_layout_stacks_before_the_breakpoint() {
        assert_eq!(
            current_axis(ResizableOrientation::Horizontal, Some(640.0), 500.0, 2),
            Axis::Vertical
        );
        assert_eq!(
            current_axis(ResizableOrientation::Horizontal, Some(640.0), 800.0, 2),
            Axis::Horizontal
        );
        assert_eq!(
            current_axis(ResizableOrientation::Horizontal, Some(640.0), 500.0, 1),
            Axis::Horizontal
        );
    }
}
