//! ASCII charts on `nsh_base::plot`.
//!
//! [`Chart`] is a complete chart container: it owns typed rows, per-series
//! config, scales, axes, a grid, a hover tooltip and an optional legend. Its
//! children are registered marks such as [`ChartBar`], [`ChartArea`] and
//! [`ChartLine`], built in Rust with [`chart_bar`], [`chart_area`] and
//! [`chart_line`].
//!
//! [`Sparkline`] draws the compact multi-line ASCII sparkline.

use std::sync::Arc;

use nsh_base::plot::{AxisPlacement, BandScale, Curve, Scale, TickFormat, TooltipPlacement};
use nsh_core::element::{RowAccessor, Rows};
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const CHART_ROOT: &str = sx![
    "relative flex min-h-56 w-full flex-col justify-center border",
    line,
    card_bg,
    "p-3",
    mono,
    body,
    ink,
];
const PLOT: &str = sx!["relative min-h-40 w-full flex-1", mono, ink];
const TICK: &str = sx!["pt-2", meta, "font-bold", muted_ink];
const Y_TICK: &str = sx!["pr-2", meta, "font-bold", muted_ink];
const GRID: &str = "stroke-border";
const CURSOR_BAND: &str = sx![muted_bg];
const CURSOR_LINE: &str = sx!["h-full w-px", line_bg];
const HOVER_DOT: &str = "size-2";

const SPARK_ROOT: &str = sx![
    "flex flex-col gap-3 border",
    line,
    card_bg,
    "p-3",
    mono,
    ink
];
const SPARK_ROW: &str = "flex flex-row items-center gap-3";
const SPARK_LABEL: &str = sx!["w-24 shrink-0 truncate", meta, "font-bold"];
const SPARK: &str = "min-w-0 flex-1 whitespace-nowrap text-xs";
const SPARK_VALUE: &str = sx!["w-12 shrink-0 text-right", body, "font-bold"];

const LEGEND: &str = sx![
    "flex flex-row flex-wrap items-center justify-center gap-4",
    mono,
    meta,
    "font-bold",
    muted_ink
];
const LEGEND_ITEM: &str = "flex items-center gap-1.5";
const LEGEND_SWATCH: &str = sx!["h-2 w-3 shrink-0 border", ink_line];

const TOOLTIP: &str = sx![
    "grid w-fit min-w-[8rem] items-start gap-1.5 border",
    line,
    popover_bg,
    "p-2",
    mono,
    body,
    popover_ink,
];
const TOOLTIP_ROW: &str = "flex w-full flex-wrap items-stretch gap-2";
const TOOLTIP_TEXT: &str = "flex flex-1 items-center justify-between leading-none";
const SINGLE_VALUE_TOOLTIP: &str = sx![
    "flex w-fit flex-col gap-1 border",
    line,
    popover_bg,
    "p-2",
    mono,
    popover_ink
];

/// The semantic tone of a chart series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartTone {
    /// The first chart palette color.
    #[default]
    Default,
    /// The second chart palette color.
    Accent,
    /// Muted metadata.
    Muted,
    /// Destructive.
    Danger,
}

impl ChartTone {
    /// The theme color token used when a series has no explicit color.
    pub fn color_token(self) -> &'static str {
        match self {
            ChartTone::Default => "chart-1",
            ChartTone::Accent => "chart-2",
            ChartTone::Muted => "muted-foreground",
            ChartTone::Danger => "destructive",
        }
    }

    fn text_class(self) -> &'static str {
        match self {
            ChartTone::Default => sx![ink],
            ChartTone::Accent => sx![signal_ink],
            ChartTone::Muted => sx![muted_ink],
            ChartTone::Danger => sx![danger_ink],
        }
    }
}

/// One configured series of a [`Chart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChartConfigItem {
    /// The row field the series reads.
    pub key: SharedString,
    /// The human-readable series name.
    pub label: SharedString,
    /// A theme color token (`chart-1`) or hex color (`#2563eb`); empty uses
    /// [`Self::tone`].
    #[prop(default)]
    pub color: SharedString,
    /// The semantic fallback color when `color` is empty.
    #[prop(default)]
    pub tone: ChartTone,
}

impl ChartConfigItem {
    /// The series `key`, called `label`, in `color`.
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        color: impl Into<SharedString>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: color.into(),
            tone: ChartTone::Default,
        }
    }

    /// The same series with a semantic color fallback.
    pub fn with_tone(mut self, tone: ChartTone) -> Self {
        self.tone = tone;
        self
    }

    /// The label, falling back to the key when the label is empty.
    pub fn display_label(&self) -> SharedString {
        if self.label.is_empty() {
            self.key.clone()
        } else {
            self.label.clone()
        }
    }

    /// The explicit color, or the tone's theme token.
    pub fn resolved_color(&self) -> SharedString {
        if self.color.is_empty() {
            self.tone.color_token().into()
        } else {
            self.color.clone()
        }
    }
}

/// One row of a [`ChartTooltip`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChartTooltipItem {
    /// The series name.
    pub name: SharedString,
    /// The numeric value, formatted for display.
    pub value: f64,
    /// A theme color token or hex color; empty uses `tone` or matching
    /// chart config.
    #[prop(default)]
    pub color: SharedString,
    /// The semantic fallback color.
    #[prop(default)]
    pub tone: ChartTone,
}

impl ChartTooltipItem {
    /// `name`: `value`, in `color`.
    pub fn new(name: impl Into<SharedString>, value: f64, color: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            value,
            color: color.into(),
            tone: ChartTone::Default,
        }
    }

    /// The same row with a semantic color fallback.
    pub fn with_tone(mut self, tone: ChartTone) -> Self {
        self.tone = tone;
        self
    }
}

/// A line in a [`Sparkline`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChartSeries {
    /// The series name.
    pub label: SharedString,
    /// The sampled values, left to right.
    pub values: Vec<f32>,
    /// The semantic color.
    #[prop(default)]
    pub tone: ChartTone,
}

/// The inline mark used before each [`ChartTooltip`] row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartTooltipIndicator {
    /// A square.
    #[default]
    Dot,
    /// A solid vertical line.
    Line,
    /// A dashed vertical line.
    Dashed,
}

impl ChartTooltipIndicator {
    fn classes(self) -> &'static str {
        match self {
            ChartTooltipIndicator::Dot => "h-2 w-2",
            ChartTooltipIndicator::Line => "min-h-3 w-1",
            ChartTooltipIndicator::Dashed => {
                sx!["min-h-3 w-0 border-[1.5px] border-dashed", clear_bg]
            }
        }
    }
}

/// Where a [`ChartLegend`] sits relative to its chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartLegendAlign {
    /// Above the chart.
    Top,
    /// Below the chart.
    #[default]
    Bottom,
}

impl ChartLegendAlign {
    fn classes(self) -> &'static str {
        match self {
            ChartLegendAlign::Top => "pb-3",
            ChartLegendAlign::Bottom => "pt-3",
        }
    }
}

/// The text alignment inside a [`ChartTooltip`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChartTooltipAlign {
    /// Left aligned.
    #[default]
    Start,
    /// Centered.
    Center,
    /// Right aligned.
    End,
}

impl ChartTooltipAlign {
    fn classes(self) -> &'static str {
        match self {
            ChartTooltipAlign::Start => "text-left",
            ChartTooltipAlign::Center => "text-center",
            ChartTooltipAlign::End => "text-right",
        }
    }
}

/// Props for [`Chart`].
#[derive(Debug, Clone, PartialEq, Props)]
#[props(generic)]
pub struct ChartProps {
    /// The configured series, their labels and colors.
    #[prop(default)]
    pub config: Prop<Vec<ChartConfigItem>>,
    /// The typed rows: one object per x value, with a field per series.
    pub data: Prop<Rows>,
    /// What each row is called in the tooltip.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// What places a row along a linear x scale; row index by default.
    pub x: Prop<Option<RowAccessor>>,
    /// The x-axis tick texts; `labels` are used when these are absent.
    pub x_axis_labels: Prop<Option<Vec<SharedString>>>,
    /// The y-axis tick texts, in tick order.
    pub y_axis_labels: Prop<Option<Vec<SharedString>>>,
    /// How the x axis places rows; the plot's point scale by default.
    pub x_scale: Prop<Option<Scale>>,
    /// How the y axis places values; a linear extent by default.
    pub y_scale: Prop<Option<Scale>>,
    /// Horizontal grid-line values.
    #[prop(default)]
    pub grid: Prop<Vec<f64>>,
    /// Shows the x axis.
    #[prop(default = true)]
    pub show_x_axis: Prop<bool>,
    /// Shows the y axis.
    #[prop(default = true)]
    pub show_y_axis: Prop<bool>,
    /// Shows the hover tooltip.
    #[prop(default = true)]
    pub tooltip: Prop<bool>,
    /// The tooltip's indicator.
    #[prop(default)]
    pub tooltip_indicator: Prop<ChartTooltipIndicator>,
    /// Hides the tooltip's row label.
    #[prop(default)]
    pub tooltip_hide_label: Prop<bool>,
    /// Hides the tooltip's color indicators.
    #[prop(default)]
    pub tooltip_hide_indicator: Prop<bool>,
    /// Draws the plot's hover cursor.
    #[prop(default = true)]
    pub cursor: Prop<bool>,
    /// Shows a legend under the chart.
    #[prop(default)]
    pub legend: Prop<bool>,
    /// Horizontal margin around the plot.
    #[prop(default = px(5.0))]
    pub margin_x: Prop<Points>,
    /// A controlled hover row; `None` follows the pointer.
    pub hovered_index: Prop<Option<u32>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The marks: [`ChartBar`], [`ChartArea`], [`ChartLine`], or plot marks.
    pub children: Prop<Children>,
}

/// What a [`Chart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartEvent {
    /// The hover moved to another row, or left (`None`).
    #[args(index)]
    HoverChange(Option<u32>),
}

#[derive(Clone)]
struct ChartContext {
    config: Prop<Vec<ChartConfigItem>>,
}

fn color_class(prefix: &str, color: &str) -> String {
    let color = color.trim();
    if color.starts_with('#') {
        format!("{prefix}-[{color}]")
    } else {
        format!("{prefix}-{color}")
    }
}

fn resolved_color(
    explicit: Option<SharedString>,
    tone: ChartTone,
    key: Option<&str>,
    config: Option<&ChartContext>,
) -> SharedString {
    if let Some(color) = explicit.filter(|color| !color.is_empty()) {
        return color;
    }
    if let Some(key) = key
        && let Some(item) = config.and_then(|chart| {
            chart
                .config
                .with(|items| items.iter().find(|item| item.key == key).cloned())
        })
    {
        return item.resolved_color();
    }
    tone.color_token().into()
}

fn mark_classes(prefix: &str, color: &SharedString) -> SharedString {
    color_class(prefix, color).into()
}

/// Formats a chart value with English grouping and up to three decimals.
pub fn format_value(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let negative = value < 0.0;
    let text = format!("{:.3}", value.abs());
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let fraction = fraction.trim_end_matches('0');
    if !fraction.is_empty() {
        grouped.push('.');
        grouped.push_str(fraction);
    }
    if negative && grouped != "0" {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// A complete chart with scales, axes, grid, tooltip and legend.
#[component]
pub fn Chart(props: ChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    provide_context(ChartContext {
        config: props.config,
    });
    let hovered = signal(None::<u32>);
    let active_index = move || props.hovered_index.get().or_else(|| hovered.get());
    let band = move || matches!(props.x_scale.get(), Some(Scale::Band(_)));
    let x_axis = move || props.show_x_axis.get();
    let y_axis = move || props.show_y_axis.get();

    let tooltip_items = move || {
        let index = active_index()? as usize;
        let data = props.data.get();
        let items = props
            .config
            .get()
            .into_iter()
            .filter_map(|item| {
                let value = *data.column(&item.key)?.get(index)?;
                if value.is_nan() {
                    return None;
                }
                Some(
                    ChartTooltipItem::new(item.display_label(), value, item.resolved_color())
                        .with_tone(item.tone),
                )
            })
            .collect::<Vec<_>>();
        let label = props.labels.get().get(index).cloned();
        Some((label, items))
    };

    let tooltip = chart_tooltip()
        .config(props.config)
        .indicator(props.tooltip_indicator)
        .hide_label(props.tooltip_hide_label)
        .hide_indicator(props.tooltip_hide_indicator)
        .label(move || tooltip_items().and_then(|(label, _)| label))
        .items(move || tooltip_items().map(|(_, items)| items).unwrap_or_default());

    let plot = nsh_base::plot::plot()
        .data(props.data)
        .x(props.x)
        .x_scale(props.x_scale)
        .y_scale(props.y_scale)
        .accessibility_label(props.accessibility_label)
        .cross_line_class(move || {
            (props.cursor.get() && !band()).then(|| SharedString::from(CURSOR_LINE))
        })
        .dot_class(Some(SharedString::from(HOVER_DOT)))
        .tooltip_placement(TooltipPlacement::Pointer)
        .tooltip_offset(px(10.0))
        .on_hover_change(move |index: &Option<u32>| {
            if props.hovered_index.get().is_none() {
                hovered.set(*index);
            }
            cx.emit(ChartEvent::HoverChange(*index));
        })
        .app_class(Some(SharedString::from(PLOT)))
        .flex_1()
        .mt(px(4.0))
        .mx(move || Length::from(props.margin_x.get()))
        .ml(move || px(if y_axis() { 36.0 } else { 4.0 }))
        .mb(move || px(if x_axis() { 30.0 } else { 4.0 }))
        .child(band_cursor(
            props.x_scale,
            props.cursor,
            props.data,
            props.hovered_index,
            hovered,
        ))
        .child(dynamic(move || {
            let lines = props.grid.get();
            (!lines.is_empty()).then(|| {
                nsh_base::plot::grid()
                    .y(Some(lines))
                    .app_class(Some(SharedString::from(GRID)))
                    .into_element()
            })
        }))
        .child(props.children)
        .child(dynamic(move || {
            if !props.show_x_axis.get() {
                return None;
            }
            let labels = props
                .x_axis_labels
                .get()
                .unwrap_or_else(|| props.labels.get());
            let mut axis = nsh_base::plot::plot_axis()
                .placement(AxisPlacement::Bottom)
                .label_class(Some(SharedString::from(TICK)));
            if !labels.is_empty() {
                let labels: Arc<[SharedString]> = labels.into();
                axis = axis.format(Some(TickFormat::from_fn(move |value, _| {
                    labels.get(value as usize).cloned().unwrap_or_default()
                })));
            }
            Some(axis.into_element())
        }))
        .child(dynamic(move || {
            if !props.show_y_axis.get() {
                return None;
            }
            let mut axis = nsh_base::plot::plot_axis()
                .placement(AxisPlacement::Left)
                .label_class(Some(SharedString::from(Y_TICK)));
            if let Some(labels) = props.y_axis_labels.get() {
                let labels: Arc<[SharedString]> = labels.into();
                axis = axis.format(Some(TickFormat::from_fn(move |_, index| {
                    labels.get(index).cloned().unwrap_or_default()
                })));
            }
            Some(axis.into_element())
        }))
        .tooltip_content(tooltip.style_when(move || !props.tooltip.get(), |style| style.hidden()));

    view()
        .app_class(Some(SharedString::from(CHART_ROOT)))
        .child(plot)
        .child(dynamic(move || {
            props.legend.get().then(|| {
                chart_legend()
                    .config(props.config)
                    .align(ChartLegendAlign::Bottom)
                    .into_element()
            })
        }))
}

/// The reference library's name for the chart container.
#[component]
pub fn ChartContainer(props: ChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from("flex w-full flex-col gap-3")))
        .child(Chart::element(props).on_event(move |event: &ChartEvent| cx.emit(event.clone())))
}

fn band_cursor(
    scale: Prop<Option<Scale>>,
    cursor: Prop<bool>,
    data: Prop<Rows>,
    controlled: Prop<Option<u32>>,
    hovered: Signal<Option<u32>>,
) -> View {
    let width = signal(0.0_f32);
    let rect = move || {
        let Some(Scale::Band(band)) = scale.get() else {
            return None;
        };
        if !cursor.get() {
            return None;
        }
        let index = controlled.get().or_else(|| hovered.get())? as f32;
        let count = data.with(|rows| rows.len()).max(1) as f32;
        let (inner, outer) = (band.padding_inner.0, band.padding_outer.0);
        let step = width.get() / (count - inner + 2.0 * outer).max(1.0);
        let start = (width.get() - step * (count - inner)) / 2.0;
        Some((start + index * step, step * (1.0 - inner)))
    };
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width.0))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || Length::from(px(rect().map_or(0.0, |rect| rect.0))))
                .w(move || Length::from(px(rect().map_or(0.0, |rect| rect.1))))
                .style_when(move || rect().is_none(), |style| style.hidden())
                .app_class(Some(SharedString::from(CURSOR_BAND))),
        )
}

/// A band x scale suitable for grouped bars.
pub fn chart_band_scale() -> Scale {
    let mut band = BandScale::default();
    band.padding_inner = Percentage(0.1);
    band.padding_outer = Percentage(0.05);
    band.group_padding = Percentage(0.04);
    Scale::Band(band)
}

/// A linear y scale from `low` to `high`.
pub fn chart_linear_scale(low: f64, high: f64) -> Scale {
    Scale::Linear {
        domain: Some([low, high]),
        reverse: false,
    }
}

/// Props for the registered [`ChartBar`] mark.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartBarProps {
    /// The row field to draw.
    pub data_key: Prop<Option<SharedString>>,
    /// A color override; the chart config's color is used without one.
    pub color: Prop<Option<SharedString>>,
    /// A color fallback when neither `color` nor chart config sets one.
    #[prop(default)]
    pub tone: Prop<ChartTone>,
    /// The stack this series belongs to.
    pub stack: Prop<Option<SharedString>>,
}

/// A registered bar mark for a [`Chart`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ChartBar;

/// The element for [`ChartBar`].
pub type ChartBarElement = ComponentElement<ChartBar>;

impl Component for ChartBar {
    type Props = ChartBarProps;
    type Event = NoEvent;

    const DOC: &'static str = "An ASCII chart bar series. `dataKey` selects the row field and inherits the chart \
         config's color when `color` is absent.";

    fn view(props: Self::Props, _cx: Scope<NoEvent>) -> impl IntoElement {
        let chart = use_context::<ChartContext>();
        let fill = computed(move || {
            let color = resolved_color(
                props.color.get(),
                props.tone.get(),
                props.data_key.get().as_deref(),
                chart.as_ref(),
            );
            mark_classes("fill", &color)
        });
        nsh_base::plot::bar()
            .value(move || props.data_key.get().map(RowAccessor::key))
            .stack(props.stack)
            .app_class(move || Some(fill.get()))
    }
}

/// Props for the registered [`ChartArea`] mark.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartAreaProps {
    /// The row field to draw.
    pub data_key: Prop<Option<SharedString>>,
    /// A color override; the chart config's color is used without one.
    pub color: Prop<Option<SharedString>>,
    /// A color fallback when neither `color` nor chart config sets one.
    #[prop(default)]
    pub tone: Prop<ChartTone>,
    /// How its edges connect their points.
    #[prop(default)]
    pub curve: Prop<Curve>,
}

/// A registered area mark for a [`Chart`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ChartArea;

/// The element for [`ChartArea`].
pub type ChartAreaElement = ComponentElement<ChartArea>;

impl Component for ChartArea {
    type Props = ChartAreaProps;
    type Event = NoEvent;

    const DOC: &'static str = "An ASCII chart area series. `dataKey` selects the row field; fill and stroke colors \
         come from the mark, chart config, or tone.";

    fn view(props: Self::Props, _cx: Scope<NoEvent>) -> impl IntoElement {
        let chart = use_context::<ChartContext>();
        let color = computed(move || {
            resolved_color(
                props.color.get(),
                props.tone.get(),
                props.data_key.get().as_deref(),
                chart.as_ref(),
            )
        });
        let fill = computed(move || {
            SharedString::from(format!("{}/40", color_class("fill", &color.get())))
        });
        let stroke = computed(move || SharedString::from(color_class("stroke", &color.get())));
        let hover = computed(move || {
            Some(SharedString::from(format!(
                "size-2 {}",
                color_class("bg", &color.get())
            )))
        });
        nsh_base::plot::area()
            .y1(move || props.data_key.get().map(RowAccessor::key))
            .curve(props.curve)
            .hover_dot_class(hover)
            .app_class(move || Some(cn([fill.get().as_ref(), stroke.get().as_ref()])))
    }
}

/// Props for the registered [`ChartLine`] mark.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLineProps {
    /// The row field to draw.
    pub data_key: Prop<Option<SharedString>>,
    /// A color override; the chart config's color is used without one.
    pub color: Prop<Option<SharedString>>,
    /// A color fallback when neither `color` nor chart config sets one.
    #[prop(default)]
    pub tone: Prop<ChartTone>,
    /// How it connects its points.
    #[prop(default)]
    pub curve: Prop<Curve>,
    /// Draws a dot on every point.
    #[prop(default)]
    pub dot: Prop<bool>,
}

/// A registered line mark for a [`Chart`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ChartLine;

/// The element for [`ChartLine`].
pub type ChartLineElement = ComponentElement<ChartLine>;

impl Component for ChartLine {
    type Props = ChartLineProps;
    type Event = NoEvent;

    const DOC: &'static str = "An ASCII chart line series. `dataKey` selects the row field; the stroke color comes \
         from the mark, chart config, or tone.";

    fn view(props: Self::Props, _cx: Scope<NoEvent>) -> impl IntoElement {
        let chart = use_context::<ChartContext>();
        let color = computed(move || {
            resolved_color(
                props.color.get(),
                props.tone.get(),
                props.data_key.get().as_deref(),
                chart.as_ref(),
            )
        });
        let stroke = computed(move || {
            SharedString::from(format!("{} stroke-2", color_class("stroke", &color.get())))
        });
        let hover = computed(move || {
            Some(SharedString::from(format!(
                "size-2 {}",
                color_class("bg", &color.get())
            )))
        });
        nsh_base::plot::line()
            .y(move || props.data_key.get().map(RowAccessor::key))
            .curve(props.curve)
            .dot(props.dot)
            .hover_dot_class(hover)
            .app_class(move || Some(stroke.get()))
    }
}

/// A bar mark for a [`Chart`], reading `key` in `color`.
pub fn chart_bar(key: impl Into<SharedString>, color: impl Into<SharedString>) -> ChartBarElement {
    ChartBar::element(ChartBarProps {
        data_key: Some(key.into()).into(),
        color: Some(color.into()).into(),
        tone: ChartTone::Default.into(),
        stack: None.into(),
    })
}

/// An area mark for a [`Chart`], reading `key` in `color`.
pub fn chart_area(
    key: impl Into<SharedString>,
    color: impl Into<SharedString>,
) -> ChartAreaElement {
    ChartArea::element(ChartAreaProps {
        data_key: Some(key.into()).into(),
        color: Some(color.into()).into(),
        tone: ChartTone::Default.into(),
        curve: Curve::Natural.into(),
    })
}

/// A line mark for a [`Chart`], reading `key` in `color`.
pub fn chart_line(
    key: impl Into<SharedString>,
    color: impl Into<SharedString>,
) -> ChartLineElement {
    ChartLine::element(ChartLineProps {
        data_key: Some(key.into()).into(),
        color: Some(color.into()).into(),
        tone: ChartTone::Default.into(),
        curve: Curve::Natural.into(),
        dot: false.into(),
    })
}

/// Props for [`ChartLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendProps {
    /// The series to show; empty uses the chart's config.
    #[prop(default)]
    pub config: Prop<Vec<ChartConfigItem>>,
    /// An explicit subset of series; empty uses `config`.
    #[prop(default)]
    pub items: Prop<Vec<ChartConfigItem>>,
    /// The series to show in the compact sparkline-series form.
    #[prop(default)]
    pub series: Prop<Vec<ChartSeries>>,
    /// Above or below the chart.
    #[prop(default)]
    pub align: Prop<ChartLegendAlign>,
    /// Hides the color swatches.
    #[prop(default)]
    pub hide_indicator: Prop<bool>,
    /// What screen readers call the legend.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A complete chart legend for configured series.
#[component]
pub fn ChartLegend(props: ChartLegendProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let chart = use_context::<ChartContext>();
    view()
        .role(AccessibilityRole::List)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .app_class(move || Some(cn([LEGEND, props.align.get().classes()])))
        .child(dynamic(move || {
            let mut items = props.items.get();
            if items.is_empty() {
                items = props.config.get();
            }
            if items.is_empty()
                && let Some(chart) = &chart
            {
                items = chart.config.get();
            }
            if items.is_empty() {
                items = props
                    .series
                    .get()
                    .into_iter()
                    .map(|series| ChartConfigItem {
                        key: series.label.clone(),
                        label: series.label,
                        color: SharedString::default(),
                        tone: series.tone,
                    })
                    .collect();
            }
            items
                .into_iter()
                .map(|item| {
                    let mut row = view()
                        .role(AccessibilityRole::Group)
                        .app_class(Some(SharedString::from(LEGEND_ITEM)));
                    if !props.hide_indicator.get() {
                        row = row.child(view().app_class(Some(cn([
                            LEGEND_SWATCH,
                            &color_class("bg", &item.resolved_color()),
                        ]))));
                    }
                    row.child(text(item.display_label())).into_element()
                })
                .collect::<Vec<_>>()
        }))
}

/// The reference library's name for the configured legend.
#[component]
pub fn ChartLegendContent(props: ChartLegendProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let config = props.config;
    let items = props.items;
    let series = props.series;
    let align = props.align;
    let hide_indicator = props.hide_indicator;
    let label = props.accessibility_label;
    let chart = use_context::<ChartContext>();
    view()
        .role(AccessibilityRole::List)
        .label(move || label.get().unwrap_or_default())
        .app_class(move || Some(cn([LEGEND, align.get().classes()])))
        .child(dynamic(move || {
            let mut rows = items.get();
            if rows.is_empty() {
                rows = config.get();
            }
            if rows.is_empty()
                && let Some(chart) = &chart
            {
                rows = chart.config.get();
            }
            if rows.is_empty() {
                rows = series
                    .get()
                    .into_iter()
                    .map(|value| ChartConfigItem {
                        key: value.label.clone(),
                        label: value.label,
                        color: SharedString::default(),
                        tone: value.tone,
                    })
                    .collect();
            }
            let hide = hide_indicator.get();
            rows.into_iter()
                .map(|item| {
                    let mut row = view()
                        .role(AccessibilityRole::Group)
                        .app_class(Some(SharedString::from(LEGEND_ITEM)));
                    if !hide {
                        row = row.child(view().app_class(Some(cn([
                            LEGEND_SWATCH,
                            &color_class("bg", &item.resolved_color()),
                        ]))));
                    }
                    row.child(text(item.display_label())).into_element()
                })
                .collect::<Vec<_>>()
        }))
}

/// Props for [`ChartTooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipProps {
    /// The configured series; used to resolve item colors.
    #[prop(default)]
    pub config: Prop<Vec<ChartConfigItem>>,
    /// The rows: one per series.
    #[prop(default)]
    pub items: Prop<Vec<ChartTooltipItem>>,
    /// The row's label.
    pub label: Prop<Option<SharedString>>,
    /// The indicator before each row.
    #[prop(default)]
    pub indicator: Prop<ChartTooltipIndicator>,
    /// The tooltip's text alignment.
    #[prop(default)]
    pub align: Prop<ChartTooltipAlign>,
    /// Hides `label`.
    #[prop(default)]
    pub hide_label: Prop<bool>,
    /// Hides the row indicators.
    #[prop(default)]
    pub hide_indicator: Prop<bool>,
    /// Single-value tooltip title.
    pub title: Prop<Option<SharedString>>,
    /// Single-value tooltip value.
    pub value: Prop<Option<SharedString>>,
    /// Single-value tooltip description.
    pub description: Prop<Option<SharedString>>,
    /// Single-value tooltip tone.
    #[prop(default)]
    pub tone: Prop<ChartTone>,
}

fn item_color(item: &ChartTooltipItem, config: &[ChartConfigItem]) -> SharedString {
    if !item.color.is_empty() {
        return item.color.clone();
    }
    if let Some(configured) = config
        .iter()
        .find(|entry| entry.key == item.name || entry.label == item.name)
    {
        return configured.resolved_color();
    }
    item.tone.color_token().into()
}

fn indicator_classes(indicator: ChartTooltipIndicator, color: &SharedString) -> SharedString {
    cn([
        "shrink-0 border",
        &color_class("border", color),
        &color_class("bg", color),
        indicator.classes(),
    ])
}

/// A complete chart tooltip for one row of series values.
#[component]
pub fn ChartTooltip(props: ChartTooltipProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let chart = use_context::<ChartContext>();
    let single_value = computed(move || {
        props.items.with(Vec::is_empty)
            && (props.value.get().is_some() || props.description.get().is_some())
    });
    view()
        .app_class(move || {
            Some(if single_value.get() {
                SharedString::from(SINGLE_VALUE_TOOLTIP)
            } else {
                cn([TOOLTIP, props.align.get().classes()])
            })
        })
        .child(dynamic(move || {
            let title = props.title;
            let value = props.value;
            let description = props.description;
            let tone = props.tone;
            if single_value.get() {
                let mut body = view().gap_1();
                if let Some(title) = title.get() {
                    body = body.child(
                        text(title).app_class(Some(SharedString::from(sx![meta, "font-bold"]))),
                    );
                }
                if let Some(value) = value.get() {
                    body =
                        body.child(text(value).app_class(Some(cn([
                            sx![body, "font-bold"],
                            tone.get().text_class(),
                        ]))));
                }
                if let Some(description) = description.get() {
                    body = body.child(text(description).app_class(Some(SharedString::from(sx![
                        meta,
                        "leading-relaxed",
                        muted_ink
                    ]))));
                }
                return body.into_element();
            }

            let mut config = props.config.get();
            if config.is_empty()
                && let Some(chart) = &chart
            {
                config = chart.config.get();
            }
            let items = props.items.get();
            let indicator = props.indicator.get();
            let mut body = view().gap_1();
            if !props.hide_label.get()
                && let Some(label) = props.label.get()
            {
                body = body.child(text(label).app_class(Some(SharedString::from(sx![
                    meta,
                    "font-bold",
                    muted_ink
                ]))));
            }
            for item in &items {
                let color = item_color(item, &config);
                let mut row = view()
                    .app_class(Some(SharedString::from(TOOLTIP_ROW)))
                    .style_when(
                        move || indicator == ChartTooltipIndicator::Dot,
                        |style| style.items_center(),
                    );
                if !props.hide_indicator.get() {
                    row = row.child(view().app_class(Some(indicator_classes(indicator, &color))));
                }
                row =
                    row.child(
                        view()
                            .app_class(Some(SharedString::from(TOOLTIP_TEXT)))
                            .child(
                                text(item.name.clone())
                                    .app_class(Some(SharedString::from(sx![meta, muted_ink]))),
                            )
                            .child(text(format_value(item.value)).app_class(Some(
                                SharedString::from(sx![mono, body, "font-bold tabular-nums", ink]),
                            ))),
                    );
                body = body.child(row);
            }
            body.into_element()
        }))
}

/// The reference library's name for the configured tooltip.
#[component]
pub fn ChartTooltipContent(props: ChartTooltipProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let chart = use_context::<ChartContext>();
    let config = props.config;
    let items = props.items;
    let label = props.label;
    let indicator = props.indicator;
    let align = props.align;
    let hide_label = props.hide_label;
    let hide_indicator = props.hide_indicator;
    let title = props.title;
    let value = props.value;
    let description = props.description;
    let tone = props.tone;
    view()
        .app_class(move || Some(cn([TOOLTIP, align.get().classes()])))
        .child(dynamic(move || {
            let mut rows = items.get();
            if rows.is_empty()
                && let Some(chart) = &chart
            {
                let _ = chart;
            }
            let configured = config.get();
            let mut body = view().gap_1();
            if let Some(label) = label.get().filter(|_| !hide_label.get()) {
                body = body.child(text(label).app_class(Some(SharedString::from(sx![
                    meta,
                    "font-bold",
                    muted_ink
                ]))));
            }
            if rows.is_empty() {
                if let Some(title) = title.get() {
                    body = body.child(
                        text(title).app_class(Some(SharedString::from(sx![meta, "font-bold"]))),
                    );
                }
                if let Some(value) = value.get() {
                    body =
                        body.child(text(value).app_class(Some(cn([
                            sx![body, "font-bold"],
                            tone.get().text_class(),
                        ]))));
                }
                if let Some(description) = description.get() {
                    body = body.child(text(description).app_class(Some(SharedString::from(sx![
                        meta,
                        "leading-relaxed",
                        muted_ink
                    ]))));
                }
                return body.into_element();
            }
            for item in rows.drain(..) {
                let color = item_color(&item, &configured);
                let mut row = view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(view().app_class(Some(indicator_classes(indicator.get(), &color))));
                row = row.child(
                    text(item.name.clone())
                        .app_class(Some(SharedString::from(sx![meta, muted_ink]))),
                );
                row = row.child(
                    text(format_value(item.value)).app_class(Some(SharedString::from(sx![
                        "ml-auto",
                        body,
                        "font-bold"
                    ]))),
                );
                body = body.child(row);
            }
            body.into_element()
        }))
}

/// Props for [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// The lines to draw.
    #[prop(default)]
    pub series: Prop<Vec<ChartSeries>>,
    /// The value at the top of the vertical scale.
    pub max: Prop<Option<f32>>,
    /// The spoken name of the sparkline.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn sparkline_text(series: &ChartSeries, max: f32) -> String {
    const LEVELS: &[u8] = b" .:-=+*#";
    series
        .values
        .iter()
        .map(|value| {
            let scaled = (value.clamp(0.0, max) / max * (LEVELS.len() - 1) as f32).round() as usize;
            LEVELS[scaled.min(LEVELS.len() - 1)] as char
        })
        .collect()
}

/// A compact multi-line ASCII sparkline chart.
#[component]
pub fn Sparkline(props: SparklineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(SPARK_ROOT)))
        .role(AccessibilityRole::Image)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .child(dynamic(move || {
            let series = props.series.get();
            let computed_max = series
                .iter()
                .flat_map(|line| line.values.iter().copied())
                .fold(0.0_f32, f32::max)
                .max(1.0);
            let max = props.max.get().unwrap_or(computed_max).max(1.0);
            let mut rows = view().gap_2();
            for line in series {
                let spark = sparkline_text(&line, max);
                let last = line.values.last().copied().unwrap_or(0.0);
                rows = rows.child(
                    view()
                        .app_class(Some(SharedString::from(SPARK_ROW)))
                        .child(
                            text(line.label.clone())
                                .app_class(Some(SharedString::from(SPARK_LABEL))),
                        )
                        .child(text(spark).app_class(Some(cn([SPARK, line.tone.text_class()]))))
                        .child(
                            text(format!("{last:.0}"))
                                .app_class(Some(cn([SPARK_VALUE, line.tone.text_class()]))),
                        ),
                );
            }
            rows.into_element()
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<Chart>()
        .register::<ChartContainer>()
        .register::<ChartArea>()
        .register::<ChartBar>()
        .register::<ChartLegend>()
        .register::<ChartLegendContent>()
        .register::<ChartLine>()
        .register::<ChartTooltip>()
        .register::<ChartTooltipContent>()
        .register::<Sparkline>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_as_in_english() {
        assert_eq!(format_value(1286.0), "1,286");
        assert_eq!(format_value(12486.0), "12,486");
        assert_eq!(format_value(186.0), "186");
        assert_eq!(format_value(0.5), "0.5");
        assert_eq!(format_value(-1250.25), "-1,250.25");
        assert_eq!(format_value(f64::NAN), "");
    }

    #[test]
    fn config_colors_fall_back_to_tone() {
        let item = ChartConfigItem::new("desktop", "Desktop", "");
        assert_eq!(item.resolved_color().as_ref(), "chart-1");
        let item = item.with_tone(ChartTone::Danger);
        assert_eq!(item.resolved_color().as_ref(), "destructive");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all: Vec<SharedString> = [
            CHART_ROOT,
            PLOT,
            TICK,
            Y_TICK,
            GRID,
            CURSOR_BAND,
            CURSOR_LINE,
            HOVER_DOT,
            SPARK_ROOT,
            SPARK_ROW,
            SPARK_LABEL,
            SPARK,
            SPARK_VALUE,
            LEGEND,
            LEGEND_ITEM,
            LEGEND_SWATCH,
            TOOLTIP,
            TOOLTIP_ROW,
            TOOLTIP_TEXT,
            SINGLE_VALUE_TOOLTIP,
            "text-[11px] font-bold",
            "text-[11px] font-bold text-muted-foreground",
            "text-[11px] leading-relaxed text-muted-foreground",
            "text-[11px] text-muted-foreground",
            "text-[13px] font-bold",
            "ml-auto text-[13px] font-bold",
            "font-mono text-[13px] font-bold tabular-nums text-foreground",
        ]
        .into_iter()
        .map(SharedString::from)
        .collect();
        for tone in [
            ChartTone::Default,
            ChartTone::Accent,
            ChartTone::Muted,
            ChartTone::Danger,
        ] {
            all.push(tone.text_class().into());
        }
        for align in [
            ChartTooltipAlign::Start,
            ChartTooltipAlign::Center,
            ChartTooltipAlign::End,
        ] {
            all.push(align.classes().into());
        }
        for align in [ChartLegendAlign::Top, ChartLegendAlign::Bottom] {
            all.push(align.classes().into());
        }
        for color in [
            "chart-1",
            "chart-2",
            "muted-foreground",
            "destructive",
            "#2563eb",
        ] {
            for prefix in ["fill", "stroke", "bg", "border"] {
                all.push(color_class(prefix, color).into());
            }
            all.push(format!("{}/40", color_class("fill", color)).into());
            all.push(format!("{} stroke-2", color_class("stroke", color)).into());
            all.push(format!("size-2 {}", color_class("bg", color)).into());
            all.push(cn([LEGEND_SWATCH, &color_class("bg", color)]));
            for indicator in [
                ChartTooltipIndicator::Dot,
                ChartTooltipIndicator::Line,
                ChartTooltipIndicator::Dashed,
            ] {
                all.push(indicator_classes(indicator, &color.into()));
            }
        }
        let unknown: Vec<_> = all
            .iter()
            .flat_map(|classes| crate::cn::unknown_classes(classes))
            .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn registration_uses_local_wrapper_names() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let mut names: Vec<_> = registry
            .specs()
            .into_iter()
            .map(|spec| spec.export.clone())
            .collect();
        names.sort();
        assert_eq!(
            names,
            [
                "Chart",
                "ChartArea",
                "ChartBar",
                "ChartContainer",
                "ChartLegend",
                "ChartLegendContent",
                "ChartLine",
                "ChartTooltip",
                "ChartTooltipContent",
                "Sparkline",
            ]
        );
        let mut combined = Registry::ui_set("nsh-glyph");
        super::super::plot::register(&mut combined);
        register(&mut combined);
        let combined_names: Vec<_> = combined
            .specs()
            .into_iter()
            .map(|spec| spec.export.clone())
            .collect();
        assert!(combined_names.iter().any(|name| name == "Plot"));
        assert!(combined_names.iter().any(|name| name == "ChartLine"));
        assert!(combined_names.iter().any(|name| name == "ChartArea"));
        assert!(combined_names.iter().any(|name| name == "ChartBar"));
        let chart = registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == "Chart")
            .expect("the Chart wrapper");
        assert!(chart.props.iter().any(|prop| prop.name == "config"));
        assert!(chart.props.iter().any(|prop| prop.name == "data"));
        assert!(chart.props.iter().any(|prop| prop.name == "xScale"));
        assert!(chart.props.iter().any(|prop| prop.name == "yScale"));
        assert!(
            chart
                .props
                .iter()
                .any(|prop| prop.name == "accessibilityLabel")
        );
        assert!(chart.events.iter().any(|event| event.name == "hoverChange"));
    }
}
