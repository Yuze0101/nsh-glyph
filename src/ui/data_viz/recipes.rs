//! Reusable Plot-family chart recipes.
//!
//! These components compose the native `nsh_base::plot` engine into common
//! chart shapes: a waterfall, a funnel, candlesticks, a heatmap and a
//! radar. The plot owns its scales, hover and keyboard navigation,
//! accessibility, appearance and update motion, and geometry. These
//! recipes add typed entry points, terminal-paper defaults and the
//! mark/axis composition for each chart.

use std::sync::Arc;

use nsh_base::plot::{
    AppearKey, AxisPlacement, BandScale, BarBase, ColorScale, OrdinalScale, PlotMotion, Scale,
    SequentialScale, TickFormat,
};
use nsh_core::element::{RowAccessor, RowText, Rows};
use nsh_core::prelude::*;

use super::chart::{ChartEvent, ChartTone, format_value};
use super::plot::{bar, cell, grid, plot, plot_axis, radial_grid, radial_line, rule};

const CROSS_BAND: &str = "w-full bg-muted";
const FUNNEL_BAR: &str = "stroke-none fill-chart-1";
const FUNNEL_VALUE: &str = "font-mono text-[11px] font-bold text-foreground";
const HEAT_LABEL: &str = "font-mono text-[11px] font-bold text-foreground";
const HEAT_HOVER: &str = "outline outline-1 outline-foreground";
const RADAR_LABEL: &str = "bg-background px-1 py-0.5 font-mono text-[11px] font-bold \
    text-muted-foreground";
const RADAR_LEGEND: &str = "font-mono text-[11px] font-bold \
    text-muted-foreground";
const RADAR_SWATCH: &str = "h-2 w-3 border border-foreground";

fn color_class(prefix: &str, color: &str) -> String {
    let color = color.trim();
    if color.starts_with('#') {
        format!("{prefix}-[{color}]")
    } else {
        format!("{prefix}-{color}")
    }
}

fn token_color(name: &str) -> Hsla {
    tokens().color(name).map(color).unwrap_or_default()
}

fn band_scale<S>(labels: Vec<S>, padding_inner: f32, padding_outer: f32) -> Scale
where
    S: Into<SharedString>,
{
    let mut band = BandScale::default();
    band.padding_inner = Percentage(padding_inner);
    band.padding_outer = Percentage(padding_outer);
    if !labels.is_empty() {
        band.domain = Some(labels.into_iter().map(Into::into).collect());
    }
    Scale::Band(band)
}

fn waterfall_scale(explicit_categories: bool) -> ColorScale {
    let domain = match explicit_categories {
        true => Vec::new(),
        false => vec![
            SharedString::from("increase"),
            SharedString::from("decrease"),
            SharedString::from("flat"),
        ],
    };
    ColorScale::Ordinal(OrdinalScale::new(
        domain,
        [
            token_color("chart-1"),
            token_color("destructive"),
            token_color("foreground"),
            token_color("chart-2"),
        ],
    ))
}

fn candle_scale(explicit_direction: bool) -> ColorScale {
    let domain = match explicit_direction {
        true => Vec::new(),
        false => vec![SharedString::from("up"), SharedString::from("down")],
    };
    ColorScale::Ordinal(OrdinalScale::new(
        domain,
        [token_color("foreground"), token_color("destructive")],
    ))
}

fn heat_scale() -> ColorScale {
    ColorScale::Sequential(SequentialScale::new([
        token_color("muted"),
        token_color("ring"),
        token_color("foreground"),
    ]))
}

fn source_text(
    rows: Prop<Rows>,
    text: Prop<Option<RowText>>,
) -> Signal<Option<Arc<[SharedString]>>> {
    let out = signal(None::<Arc<[SharedString]>>);
    let generation = stored(0_u64);
    effect(move || {
        let (rows, text) = (rows.get(), text.get());
        let run = generation.get() + 1;
        generation.replace(run);
        let Some(text) = text else {
            untracked(|| out.set(None));
            return;
        };
        match text.texts_now(&rows) {
            Some(texts) => untracked(|| out.set(Some(texts))),
            None => {
                spawn(async move {
                    let texts = text.texts(&rows).await;
                    if generation.get() == run {
                        untracked(|| out.set(Some(texts)));
                    }
                });
            }
        }
    });
    out
}

/// One row of a [`WaterfallChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct WaterfallRow {
    /// The row's category label.
    pub label: SharedString,
    /// The start of the bar's range.
    pub start: f64,
    /// The end of the bar's range.
    pub end: f64,
    /// An optional category used by an ordinal color scale.
    #[prop(skip_none)]
    pub category: Option<SharedString>,
}

impl WaterfallRow {
    /// A row from `start` to `end`, labelled `label`.
    pub fn new(label: impl Into<SharedString>, start: f64, end: f64) -> Self {
        Self {
            label: label.into(),
            start,
            end,
            category: None,
        }
    }

    /// The same row in `category`, for an ordinal color scale.
    pub fn category(mut self, category: impl Into<SharedString>) -> Self {
        self.category = Some(category.into());
        self
    }
}

fn waterfall_rows(rows: &[WaterfallRow]) -> Rows {
    Rows::from_columns(
        rows.len(),
        [
            (
                SharedString::from("start"),
                rows.iter().map(|row| row.start).collect(),
            ),
            (
                SharedString::from("end"),
                rows.iter().map(|row| row.end).collect(),
            ),
        ],
    )
}

fn waterfall_category(rows: &[WaterfallRow]) -> RowText {
    let categories: Arc<[SharedString]> = rows
        .iter()
        .map(|row| {
            row.category
                .clone()
                .unwrap_or_else(|| match row.end - row.start {
                    delta if delta > 0.0 => "increase".into(),
                    delta if delta < 0.0 => "decrease".into(),
                    _ => "flat".into(),
                })
        })
        .collect();
    RowText::from_fn(move |index| categories.get(index).cloned().unwrap_or_default())
}

/// Props for [`WaterfallChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WaterfallChartProps {
    /// The waterfall rows, one per step.
    #[prop(default)]
    pub rows: Prop<Vec<WaterfallRow>>,
    /// A color scale for categories. The default maps increases to chart-1,
    /// decreases to destructive, and flat steps to foreground; categories
    /// supplied on the rows take the palette in first-seen order.
    #[prop(default)]
    pub color_scale: Prop<Option<ColorScale>>,
    /// Draws horizontal grid lines at the y scale's ticks.
    #[prop(default = true)]
    pub show_grid: Prop<bool>,
    /// Draws the x-axis labels.
    #[prop(default = true)]
    pub show_x_axis: Prop<bool>,
    /// Draws the y-axis labels.
    #[prop(default = true)]
    pub show_y_axis: Prop<bool>,
    /// Enables pointer and keyboard inspection on the native plot.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// The plot motion for appearance, updates and hover.
    #[prop(default)]
    pub motion: Prop<Option<PlotMotion>>,
    /// Restarts the native appearance motion when this key changes.
    #[prop(default)]
    pub appear_generation: Prop<Option<AppearKey>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A bridge chart with range bars over a band x scale.
#[component]
pub fn WaterfallChart(props: WaterfallChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    let rows = props.rows;
    let data = computed(move || waterfall_rows(&rows.get()));
    let show_grid = props.show_grid;
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;

    view()
        .w_full()
        .pl(move || px(if show_y_axis.get() { 42.0 } else { 4.0 }))
        .pb(move || px(if show_x_axis.get() { 28.0 } else { 4.0 }))
        .child(
            plot()
                .data(data)
                .x_scale(move || {
                    Some(band_scale(
                        rows.with(|rows| rows.iter().map(|row| row.label.clone()).collect()),
                        0.14,
                        0.04,
                    ))
                })
                .color_scale(move || {
                    let explicit = rows.with(|rows| rows.iter().any(|row| row.category.is_some()));
                    props
                        .color_scale
                        .get()
                        .or_else(|| Some(waterfall_scale(explicit)))
                })
                .accessibility_label(props.accessibility_label)
                .interactive(props.interactive)
                .motion(props.motion)
                .appear_generation(props.appear_generation)
                .cross_line_class(Some(SharedString::from(CROSS_BAND)))
                .on_hover_change(move |index: &Option<u32>| {
                    cx.emit(ChartEvent::HoverChange(*index));
                })
                .h(px(256.0))
                .child(dynamic(move || {
                    show_grid.get().then(|| grid().into_element())
                }))
                .child(
                    bar()
                        .value(Some(RowAccessor::key("end")))
                        .base(BarBase::Row(RowAccessor::key("start")))
                        .color(move || Some(waterfall_category(&rows.get())))
                        .stagger(Percentage(0.45)),
                )
                .child(dynamic(move || {
                    if !show_x_axis.get() {
                        return None;
                    }
                    Some(
                        plot_axis()
                            .placement(AxisPlacement::Bottom)
                            .format(Some(TickFormat::from_fn(move |value, _| {
                                rows.with(|rows| {
                                    rows.get(value as usize)
                                        .map(|row| row.label.clone())
                                        .unwrap_or_default()
                                })
                            })))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    if !show_y_axis.get() {
                        return None;
                    }
                    Some(plot_axis().placement(AxisPlacement::Left).into_element())
                })),
        )
}

/// One stage of a [`FunnelChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FunnelStage {
    /// The stage label.
    pub label: SharedString,
    /// The stage value, which determines its bar width.
    pub value: f64,
}

impl FunnelStage {
    /// A stage labelled `label` with `value`.
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}

fn funnel_max(stages: &[FunnelStage], explicit: Option<f64>) -> f64 {
    explicit
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or_else(|| {
            stages
                .iter()
                .map(|stage| stage.value)
                .filter(|value| value.is_finite() && *value > 0.0)
                .fold(0.0_f64, f64::max)
        })
        .max(1.0)
}

fn funnel_half(stages: &[FunnelStage], max: f64, index: usize) -> f64 {
    let value = stages
        .get(index)
        .map(|stage| stage.value)
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(0.0)
        .min(max);
    0.45 * value / max
}

/// Props for [`FunnelChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FunnelChartProps {
    /// The funnel stages, from the widest to the narrowest.
    #[prop(default)]
    pub stages: Prop<Vec<FunnelStage>>,
    /// The largest value used for bar widths; the widest stage when absent.
    #[prop(default)]
    pub max: Prop<Option<f64>>,
    /// Draws stage labels along the left edge.
    #[prop(default = true)]
    pub show_stage_labels: Prop<bool>,
    /// Draws each stage's value beside its bar.
    #[prop(default = true)]
    pub show_stage_values: Prop<bool>,
    /// Draws a vertical line through the funnel's center.
    #[prop(default = true)]
    pub show_grid: Prop<bool>,
    /// Enables pointer and keyboard inspection on the native plot.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// The plot motion for appearance, updates and hover.
    #[prop(default)]
    pub motion: Prop<Option<PlotMotion>>,
    /// Restarts the native appearance motion when this key changes.
    #[prop(default)]
    pub appear_generation: Prop<Option<AppearKey>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A centered, proportional conversion funnel over band rows.
#[component]
pub fn FunnelChart(props: FunnelChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    let stages = props.stages;
    let max = props.max;
    let show_stage_labels = props.show_stage_labels;
    let show_stage_values = props.show_stage_values;
    let show_grid = props.show_grid;
    let data = computed(move || {
        let stages = stages.get();
        Rows::from_columns(
            stages.len(),
            [(
                SharedString::from("value"),
                stages.iter().map(|stage| stage.value).collect(),
            )],
        )
    });

    view()
        .w_full()
        .pl(move || px(if show_stage_labels.get() { 104.0 } else { 8.0 }))
        .pr(px(36.0))
        .child(
            plot()
                .data(data)
                .x_scale(Some(Scale::Linear {
                    domain: Some([-0.5, 0.5]),
                    reverse: false,
                }))
                .y_scale(move || {
                    Some(band_scale(
                        stages.with(|stages| {
                            stages.iter().map(|stage| stage.label.clone()).collect()
                        }),
                        0.22,
                        0.06,
                    ))
                })
                .accessibility_label(props.accessibility_label)
                .interactive(props.interactive)
                .motion(props.motion)
                .appear_generation(props.appear_generation)
                .cross_line_class(Some(SharedString::from(CROSS_BAND)))
                .on_hover_change(move |index: &Option<u32>| {
                    cx.emit(ChartEvent::HoverChange(*index));
                })
                .h(px(264.0))
                .child(dynamic(move || {
                    show_grid
                        .get()
                        .then(|| grid().x(Some(vec![0.0])).into_element())
                }))
                .child(
                    bar()
                        .value(move || {
                            let stages = stages.get();
                            let max = funnel_max(&stages, max.get());
                            Some(RowAccessor::from_fn(move |index| {
                                funnel_half(&stages, max, index)
                            }))
                        })
                        .base(move || {
                            let stages = stages.get();
                            let max = funnel_max(&stages, max.get());
                            BarBase::Row(RowAccessor::from_fn(move |index| {
                                -funnel_half(&stages, max, index)
                            }))
                        })
                        .label(move || {
                            if !show_stage_values.get() {
                                return None;
                            }
                            let stages = stages.get();
                            Some(RowText::from_fn(move |index| {
                                stages
                                    .get(index)
                                    .map(|stage| SharedString::from(format_value(stage.value)))
                                    .unwrap_or_default()
                            }))
                        })
                        .label_class(Some(SharedString::from(FUNNEL_VALUE)))
                        .stagger(Percentage(0.55))
                        .app_class(Some(SharedString::from(FUNNEL_BAR))),
                )
                .child(dynamic(move || {
                    if !show_stage_labels.get() {
                        return None;
                    }
                    Some(
                        plot_axis()
                            .placement(AxisPlacement::Left)
                            .format(Some(TickFormat::from_fn(move |value, _| {
                                stages.with(|stages| {
                                    stages
                                        .get(value as usize)
                                        .map(|stage| stage.label.clone())
                                        .unwrap_or_default()
                                })
                            })))
                            .into_element(),
                    )
                })),
        )
}

/// One row of a [`CandlestickChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct CandlestickRow {
    /// The row's x-axis label.
    pub label: SharedString,
    /// The candle's opening value.
    pub open: f64,
    /// The candle's highest value.
    pub high: f64,
    /// The candle's lowest value.
    pub low: f64,
    /// The candle's closing value.
    pub close: f64,
    /// An optional direction used by an ordinal color scale. When absent,
    /// `close >= open` is `up` and every other row is `down`.
    #[prop(skip_none)]
    pub direction: Option<SharedString>,
}

impl CandlestickRow {
    /// A candle labelled `label` from its open, high, low and close.
    pub fn new(label: impl Into<SharedString>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self {
            label: label.into(),
            open,
            high,
            low,
            close,
            direction: None,
        }
    }

    /// The same candle in `direction`.
    pub fn direction(mut self, direction: impl Into<SharedString>) -> Self {
        self.direction = Some(direction.into());
        self
    }
}

fn candlestick_rows(rows: &[CandlestickRow]) -> Rows {
    Rows::from_columns(
        rows.len(),
        [
            (
                SharedString::from("open"),
                rows.iter().map(|row| row.open).collect(),
            ),
            (
                SharedString::from("high"),
                rows.iter().map(|row| row.high).collect(),
            ),
            (
                SharedString::from("low"),
                rows.iter().map(|row| row.low).collect(),
            ),
            (
                SharedString::from("close"),
                rows.iter().map(|row| row.close).collect(),
            ),
        ],
    )
}

fn candlestick_direction(rows: &[CandlestickRow]) -> RowText {
    let directions: Arc<[SharedString]> = rows
        .iter()
        .map(|row| {
            row.direction.clone().unwrap_or_else(|| {
                if row.close >= row.open {
                    "up".into()
                } else {
                    "down".into()
                }
            })
        })
        .collect();
    RowText::from_fn(move |index| directions.get(index).cloned().unwrap_or_default())
}

/// Props for [`CandlestickChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CandlestickChartProps {
    /// The candlestick rows, one candle per row.
    #[prop(default)]
    pub rows: Prop<Vec<CandlestickRow>>,
    /// A color scale for directions. The default maps `up` to foreground
    /// and `down` to destructive; directions supplied on the rows take the
    /// palette in first-seen order.
    #[prop(default)]
    pub color_scale: Prop<Option<ColorScale>>,
    /// Draws horizontal grid lines at the y scale's ticks.
    #[prop(default = true)]
    pub show_grid: Prop<bool>,
    /// Draws the x-axis labels.
    #[prop(default = true)]
    pub show_x_axis: Prop<bool>,
    /// Draws the y-axis labels.
    #[prop(default = true)]
    pub show_y_axis: Prop<bool>,
    /// Enables pointer and keyboard inspection on the native plot.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// The plot motion for appearance, updates and hover.
    #[prop(default)]
    pub motion: Prop<Option<PlotMotion>>,
    /// Restarts the native appearance motion when this key changes.
    #[prop(default)]
    pub appear_generation: Prop<Option<AppearKey>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Open-to-close bodies over high-low wicks on a band x scale.
#[component]
pub fn CandlestickChart(props: CandlestickChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    let rows = props.rows;
    let data = computed(move || candlestick_rows(&rows.get()));
    let show_grid = props.show_grid;
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;

    view()
        .w_full()
        .pl(move || px(if show_y_axis.get() { 46.0 } else { 4.0 }))
        .pb(move || px(if show_x_axis.get() { 28.0 } else { 4.0 }))
        .child(
            plot()
                .data(data)
                .x_scale(move || {
                    Some(band_scale(
                        rows.with(|rows| rows.iter().map(|row| row.label.clone()).collect()),
                        0.18,
                        0.04,
                    ))
                })
                .color_scale(move || {
                    let explicit = rows.with(|rows| rows.iter().any(|row| row.direction.is_some()));
                    props
                        .color_scale
                        .get()
                        .or_else(|| Some(candle_scale(explicit)))
                })
                .accessibility_label(props.accessibility_label)
                .interactive(props.interactive)
                .motion(props.motion)
                .appear_generation(props.appear_generation)
                .cross_line_class(Some(SharedString::from(CROSS_BAND)))
                .on_hover_change(move |index: &Option<u32>| {
                    cx.emit(ChartEvent::HoverChange(*index));
                })
                .h(px(288.0))
                .child(dynamic(move || {
                    show_grid.get().then(|| grid().into_element())
                }))
                .child(
                    rule()
                        .value(Some(RowAccessor::key("high")))
                        .base(BarBase::Row(RowAccessor::key("low")))
                        .color(move || Some(candlestick_direction(&rows.get())))
                        .stagger(Percentage(0.5)),
                )
                .child(
                    bar()
                        .value(Some(RowAccessor::key("close")))
                        .base(BarBase::Row(RowAccessor::key("open")))
                        .color(move || Some(candlestick_direction(&rows.get())))
                        .stagger(Percentage(0.5)),
                )
                .child(dynamic(move || {
                    if !show_x_axis.get() {
                        return None;
                    }
                    Some(
                        plot_axis()
                            .placement(AxisPlacement::Bottom)
                            .format(Some(TickFormat::from_fn(move |value, _| {
                                rows.with(|rows| {
                                    rows.get(value as usize)
                                        .map(|row| row.label.clone())
                                        .unwrap_or_default()
                                })
                            })))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    if !show_y_axis.get() {
                        return None;
                    }
                    Some(plot_axis().placement(AxisPlacement::Left).into_element())
                })),
        )
}

/// Props for [`HeatmapChart`].
#[derive(Debug, Clone, PartialEq, Props)]
#[props(generic)]
pub struct HeatmapChartProps {
    /// The typed cells, one row per x/y intersection.
    pub data: Prop<Rows>,
    /// The row field giving each cell's x category; the `x` field when
    /// absent.
    #[prop(default)]
    pub x: Prop<Option<RowText>>,
    /// The row field giving each cell's y category; the `y` field when
    /// absent.
    #[prop(default)]
    pub y: Prop<Option<RowText>>,
    /// The row field giving each cell's numeric value; the `value` field
    /// when absent.
    #[prop(default)]
    pub value: Prop<Option<RowAccessor>>,
    /// The row field or function giving each cell's text. When absent, a
    /// field-name value is used as the label and function values are not
    /// labelled.
    #[prop(default)]
    pub label: Prop<Option<RowText>>,
    /// A sequential color scale for values. The default runs from muted
    /// through ring to foreground.
    #[prop(default)]
    pub color_scale: Prop<Option<ColorScale>>,
    /// Draws cell labels where they fit.
    #[prop(default = true)]
    pub show_labels: Prop<bool>,
    /// Draws the x-axis category labels.
    #[prop(default = true)]
    pub show_x_axis: Prop<bool>,
    /// Draws the y-axis category labels.
    #[prop(default = true)]
    pub show_y_axis: Prop<bool>,
    /// Enables pointer and keyboard inspection on the native plot.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// The plot motion for appearance, updates and hover.
    #[prop(default)]
    pub motion: Prop<Option<PlotMotion>>,
    /// Restarts the native appearance motion when this key changes.
    #[prop(default)]
    pub appear_generation: Prop<Option<AppearKey>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A categorical heatmap with band scales on both axes.
#[component]
pub fn HeatmapChart(props: HeatmapChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    let x = props.x;
    let y = props.y;
    let value = props.value;
    let label = props.label;
    let show_labels = props.show_labels;
    let show_x_axis = props.show_x_axis;
    let show_y_axis = props.show_y_axis;

    view()
        .w_full()
        .pl(move || px(if show_y_axis.get() { 50.0 } else { 4.0 }))
        .pb(move || px(if show_x_axis.get() { 30.0 } else { 4.0 }))
        .child(
            plot()
                .data(props.data)
                .x_scale(Some(band_scale(Vec::<SharedString>::new(), 0.06, 0.03)))
                .y_scale(Some(band_scale(Vec::<SharedString>::new(), 0.06, 0.03)))
                .color_scale(move || props.color_scale.get().or_else(|| Some(heat_scale())))
                .accessibility_label(props.accessibility_label)
                .interactive(props.interactive)
                .motion(props.motion)
                .appear_generation(props.appear_generation)
                .on_hover_change(move |index: &Option<u32>| {
                    cx.emit(ChartEvent::HoverChange(*index));
                })
                .h(px(288.0))
                .child(
                    cell()
                        .x(move || Some(x.get().unwrap_or_else(|| RowText::key("x"))))
                        .y(move || Some(y.get().unwrap_or_else(|| RowText::key("y"))))
                        .value(move || {
                            Some(value.get().unwrap_or_else(|| RowAccessor::key("value")))
                        })
                        .label(move || {
                            if !show_labels.get() {
                                return None;
                            }
                            label.get().or_else(|| {
                                value.get().and_then(|value| match value {
                                    RowAccessor::Key(key) => Some(RowText::key(key)),
                                    RowAccessor::Js(_) | RowAccessor::Rust(_) => None,
                                })
                            })
                        })
                        .label_class(Some(SharedString::from(HEAT_LABEL)))
                        .hover_cell_class(Some(SharedString::from(HEAT_HOVER)))
                        .stagger(Percentage(0.35)),
                )
                .child(dynamic(move || {
                    if !show_x_axis.get() {
                        return None;
                    }
                    Some(plot_axis().placement(AxisPlacement::Bottom).into_element())
                }))
                .child(dynamic(move || {
                    if !show_y_axis.get() {
                        return None;
                    }
                    Some(plot_axis().placement(AxisPlacement::Left).into_element())
                })),
        )
}

/// One series of a [`RadarChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct RadarSeries {
    /// The numeric row field the series reads.
    pub key: SharedString,
    /// The human-readable series name.
    pub label: SharedString,
    /// A theme color token (`chart-1`) or hex color (`#2563eb`); empty
    /// uses [`Self::tone`].
    #[prop(default)]
    pub color: SharedString,
    /// The semantic fallback color when `color` is empty.
    #[prop(default)]
    pub tone: ChartTone,
}

impl RadarSeries {
    /// A series reading `key`, named `label`.
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color: SharedString::default(),
            tone: ChartTone::Default,
        }
    }

    /// The same series with a semantic fallback color.
    pub fn with_tone(mut self, tone: ChartTone) -> Self {
        self.tone = tone;
        self
    }

    /// The same series with an explicit theme color token or hex color.
    pub fn with_color(mut self, color: impl Into<SharedString>) -> Self {
        self.color = color.into();
        self
    }

    /// The label, falling back to the key when empty.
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

fn default_radar_series(rows: &Rows) -> Vec<RadarSeries> {
    rows.keys()
        .enumerate()
        .map(|(index, key)| {
            let tone = match index % 3 {
                0 => ChartTone::Default,
                1 => ChartTone::Accent,
                _ => ChartTone::Muted,
            };
            RadarSeries::new(key.to_owned(), key.to_owned()).with_tone(tone)
        })
        .collect()
}

fn radar_series(rows: &Rows, configured: &[RadarSeries]) -> Vec<RadarSeries> {
    match configured {
        [] => default_radar_series(rows),
        series => series.to_vec(),
    }
}

fn radar_max(rows: &Rows, series: &[RadarSeries], explicit: Option<f64>) -> f64 {
    explicit
        .filter(|value| value.is_finite() && *value > 0.0)
        .or_else(|| {
            series
                .iter()
                .filter_map(|series| rows.column(&series.key))
                .flat_map(|values| values.iter().copied())
                .filter(|value| value.is_finite())
                .fold(None, |largest: Option<f64>, value| {
                    Some(largest.map_or(value, |largest| largest.max(value)))
                })
        })
        .unwrap_or(1.0)
        .max(1.0)
}

fn radar_classes(color: &str) -> String {
    format!(
        "{} {} stroke-2",
        color_class("fill", color),
        color_class("stroke", color)
    )
}

fn radar_dot(color: &str) -> String {
    format!(
        "size-2 {} border border-background",
        color_class("bg", color)
    )
}

fn radar_swatch(color: &str) -> String {
    format!("{RADAR_SWATCH} {}", color_class("bg", color))
}

/// Props for [`RadarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
#[props(generic)]
pub struct RadarChartProps {
    /// The typed rows, one value per radar axis and series.
    pub data: Prop<Rows>,
    /// The row field or function giving each axis label. A missing value
    /// labels axes by their one-based index.
    #[prop(default)]
    pub label: Prop<Option<RowText>>,
    /// The numeric row fields to draw. When empty, every numeric row field
    /// becomes a series.
    #[prop(default)]
    pub series: Prop<Vec<RadarSeries>>,
    /// The top of the radial value scale; the largest configured value when
    /// absent.
    #[prop(default)]
    pub max: Prop<Option<f64>>,
    /// The ring values, as values of the radial scale. The default uses
    /// 25%, 50%, 75% and 100% of `max`.
    #[prop(default)]
    pub rings: Prop<Vec<f64>>,
    /// Draws a spoke from the center for each axis.
    #[prop(default = true)]
    pub show_spokes: Prop<bool>,
    /// Draws a dot at each series point.
    #[prop(default = true)]
    pub show_points: Prop<bool>,
    /// Draws axis labels around the chart.
    #[prop(default = true)]
    pub show_labels: Prop<bool>,
    /// Shows the series legend below the chart.
    #[prop(default = true)]
    pub show_legend: Prop<bool>,
    /// Enables pointer and keyboard inspection on the native plot.
    #[prop(default = true)]
    pub interactive: Prop<bool>,
    /// The plot motion for appearance, updates and hover.
    #[prop(default)]
    pub motion: Prop<Option<PlotMotion>>,
    /// Restarts the native appearance motion when this key changes.
    #[prop(default)]
    pub appear_generation: Prop<Option<AppearKey>>,
    /// What screen readers say about the chart.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A radar chart with one or more native radial lines and a theme-token grid.
#[component]
pub fn RadarChart(props: RadarChartProps, cx: Scope<ChartEvent>) -> impl IntoElement {
    let data = props.data;
    let configured_series = props.series;
    let max = props.max;
    let rings = props.rings;
    let show_spokes = props.show_spokes;
    let show_points = props.show_points;
    let show_labels = props.show_labels;
    let show_legend = props.show_legend;
    let label = props.label;
    let labels = source_text(data, label);

    let series = move || {
        let rows = data.get();
        radar_series(&rows, &configured_series.get())
    };
    let axis_count = move || data.with(|rows| rows.len());
    let label_list = move || {
        let count = axis_count();
        labels
            .get()
            .map(|labels| labels.to_vec())
            .unwrap_or_else(|| {
                (0..count)
                    .map(|index| SharedString::from(format!("{}", index + 1)))
                    .collect()
            })
    };

    view()
        .flex()
        .flex_col()
        .gap_2()
        .w_full()
        .items_center()
        .child(
            view()
                .relative()
                .w_full()
                .max_w(px(288.0))
                .aspect_square()
                .child(
                    plot()
                        .data(data)
                        .y_scale(move || {
                            let rows = data.get();
                            let series = radar_series(&rows, &configured_series.get());
                            Some(Scale::Linear {
                                domain: Some([0.0, radar_max(&rows, &series, max.get())]),
                                reverse: false,
                            })
                        })
                        .accessibility_label(props.accessibility_label)
                        .interactive(props.interactive)
                        .motion(props.motion)
                        .appear_generation(props.appear_generation)
                        .on_hover_change(move |index: &Option<u32>| {
                            cx.emit(ChartEvent::HoverChange(*index));
                        })
                        .absolute()
                        .inset_0()
                        .child(
                            radial_grid()
                                .rings(move || {
                                    let configured = rings.get();
                                    if !configured.is_empty() {
                                        return configured;
                                    }
                                    let rows = data.get();
                                    let series = radar_series(&rows, &configured_series.get());
                                    let max = radar_max(&rows, &series, max.get());
                                    vec![max * 0.25, max * 0.5, max * 0.75, max]
                                })
                                .spokes(show_spokes)
                                .outer_radius(DefiniteLength::Fraction(Percentage(0.82))),
                        )
                        .child(dynamic(move || {
                            let mut marks = view();
                            for series in series() {
                                let color = series.resolved_color();
                                marks = marks.child(
                                    radial_line()
                                        .radius(RowAccessor::key(series.key))
                                        .closed(true)
                                        .dot(show_points)
                                        .outer_radius(DefiniteLength::Fraction(Percentage(0.82)))
                                        .dot_class(Some(SharedString::from(radar_dot(&color))))
                                        .hover_dot_class(Some(SharedString::from(radar_dot(
                                            &color,
                                        ))))
                                        .app_class(Some(SharedString::from(radar_classes(&color)))),
                                );
                            }
                            Some(marks.into_element())
                        })),
                )
                .child(dynamic(move || {
                    if !show_labels.get() {
                        return None;
                    }
                    let labels = label_list();
                    let count = labels.len();
                    if count == 0 {
                        return None;
                    }
                    let mut layer = view()
                        .absolute()
                        .inset_0()
                        .pointer_events(PointerEvents::None);
                    for (index, label) in labels.into_iter().enumerate() {
                        let angle = std::f32::consts::TAU * index as f32 / count as f32;
                        let x = 0.5 + angle.sin() * 0.38;
                        let y = 0.5 - angle.cos() * 0.38;
                        layer = layer.child(
                            view()
                                .absolute()
                                .left(relative(x))
                                .top(relative(y))
                                .translate_x(relative(-0.5))
                                .translate_y(relative(-0.5))
                                .child(
                                    text(label).app_class(Some(SharedString::from(RADAR_LABEL))),
                                ),
                        );
                    }
                    Some(layer.into_element())
                })),
        )
        .child(dynamic(move || {
            if !show_legend.get() {
                return None;
            }
            let mut legend = view()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_3();
            for series in series() {
                let color = series.resolved_color();
                legend = legend.child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(view().app_class(Some(SharedString::from(radar_swatch(&color)))))
                        .child(
                            text(series.display_label())
                                .app_class(Some(SharedString::from(RADAR_LEGEND))),
                        ),
                );
            }
            Some(legend.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<WaterfallChart>()
        .register::<FunnelChart>()
        .register::<CandlestickChart>()
        .register::<HeatmapChart>()
        .register::<RadarChart>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{ComponentSpec, Registry};

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = [
            CROSS_BAND,
            FUNNEL_BAR,
            FUNNEL_VALUE,
            HEAT_LABEL,
            HEAT_HOVER,
            RADAR_LABEL,
            RADAR_LEGEND,
            RADAR_SWATCH,
        ]
        .join(" ");
        for color in [
            "chart-1",
            "chart-2",
            "chart-3",
            "chart-4",
            "chart-5",
            "muted-foreground",
            "destructive",
        ] {
            all.push(' ');
            all.push_str(&radar_classes(color));
            all.push(' ');
            all.push_str(&radar_dot(color));
            all.push(' ');
            all.push_str(&radar_swatch(color));
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn recipe_components_are_exported() {
        let mut registry = Registry::ui_set("nsh-glyph");
        register(&mut registry);
        let mut specs: Vec<ComponentSpec> = registry
            .specs()
            .into_iter()
            .map(|spec| (*spec).clone())
            .collect();
        specs.sort_by(|a, b| a.export.cmp(&b.export));
        assert_eq!(
            specs
                .iter()
                .map(|spec| spec.export.as_str())
                .collect::<Vec<_>>(),
            [
                "CandlestickChart",
                "FunnelChart",
                "HeatmapChart",
                "RadarChart",
                "WaterfallChart",
            ]
        );
        for spec in specs {
            assert!(
                spec.props
                    .iter()
                    .any(|prop| prop.name == "accessibilityLabel"),
                "{} has no accessibility label",
                spec.export
            );
            assert!(
                spec.events.iter().any(|event| event.name == "hoverChange"),
                "{} forwards the native hover event",
                spec.export
            );
        }
    }

    #[test]
    fn recipes_are_reexported_from_the_crate_root() {
        let _: Option<crate::WaterfallChartProps> = None;
        let _: Option<crate::FunnelChartProps> = None;
        let _: Option<crate::CandlestickChartProps> = None;
        let _: Option<crate::HeatmapChartProps> = None;
        let _: Option<crate::RadarChartProps> = None;
        let _: Option<crate::WaterfallRow> = None;
        let _: Option<crate::FunnelStage> = None;
        let _: Option<crate::CandlestickRow> = None;
        let _: Option<crate::RadarSeries> = None;
        let _ = crate::waterfall_chart;
        let _ = crate::funnel_chart;
        let _ = crate::candlestick_chart;
        let _ = crate::heatmap_chart;
        let _ = crate::radar_chart;
    }

    #[test]
    fn funnel_widths_are_centered_and_clamped_to_the_chart_half_width() {
        let stages = [
            FunnelStage::new("Visits", 200.0),
            FunnelStage::new("Funded", 50.0),
            FunnelStage::new("Invalid", -10.0),
        ];
        let max = funnel_max(&stages, None);
        assert_eq!(max, 200.0);
        assert_eq!(funnel_half(&stages, max, 0), 0.45);
        assert_eq!(funnel_half(&stages, max, 1), 0.1125);
        assert_eq!(funnel_half(&stages, max, 2), 0.0);
    }

    #[test]
    fn waterfall_categories_follow_the_range_direction() {
        let rows = [
            WaterfallRow::new("Revenue", 10.0, 30.0),
            WaterfallRow::new("Costs", 30.0, 20.0),
            WaterfallRow::new("Flat", 20.0, 20.0),
        ];
        let text = waterfall_category(&rows);
        let data = waterfall_rows(&rows);
        let texts = text.texts_now(&data).expect("Rust categories");
        assert_eq!(
            texts.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
            ["increase", "decrease", "flat"]
        );
        assert_eq!(data.column("start"), Some(&[10.0, 30.0, 20.0][..]));
    }

    #[test]
    fn candlestick_directions_default_from_open_and_close() {
        let rows = [
            CandlestickRow::new("M", 10.0, 13.0, 9.0, 12.0),
            CandlestickRow::new("T", 20.0, 21.0, 17.0, 18.0),
            CandlestickRow::new("W", 15.0, 16.0, 14.0, 15.0),
        ];
        let text = candlestick_direction(&rows);
        let data = candlestick_rows(&rows);
        let texts = text.texts_now(&data).expect("Rust directions");
        assert_eq!(
            texts.iter().map(AsRef::as_ref).collect::<Vec<_>>(),
            ["up", "down", "up"]
        );
        assert_eq!(data.column("high"), Some(&[13.0, 21.0, 16.0][..]));
    }
}
