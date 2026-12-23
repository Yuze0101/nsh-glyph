//! Advanced data visualization and hierarchy components.

pub mod chart;
pub mod data_table;
pub mod plot;
pub mod recipes;
pub mod tree;

#[cfg(test)]
use nsh_core::element::Registry;

pub(crate) const MICRO_LABEL: &str = sx![mono, meta, "font-bold", muted_ink];
pub(crate) const MICRO_MARK: &str = sx![mono, meta, "font-bold", ink];

use crate::ui::foundation::style::sx;
pub use chart::{
    Chart, ChartArea, ChartAreaElement, ChartAreaProps, ChartBar, ChartBarElement, ChartBarProps,
    ChartConfigItem, ChartContainer, ChartElement, ChartEvent, ChartLegend, ChartLegendAlign,
    ChartLegendContent, ChartLegendElement, ChartLegendProps, ChartLine, ChartLineElement,
    ChartLineProps, ChartProps, ChartSeries, ChartTone, ChartTooltip, ChartTooltipAlign,
    ChartTooltipContent, ChartTooltipElement, ChartTooltipIndicator, ChartTooltipItem,
    ChartTooltipProps, Sparkline, SparklineElement, SparklineProps, chart_area, chart_band_scale,
    chart_bar, chart_line, chart_linear_scale, format_value,
};
pub use data_table::{
    ColumnFixed, DataTable, DataTableAlign, DataTableApi, DataTableCell, DataTableCellClass,
    DataTableCellPosition, DataTableCellRange, DataTableClasses, DataTableColumn,
    DataTableColumnGroup, DataTableColumnMove, DataTableColumnPress, DataTableContextMenu,
    DataTableDump, DataTableElement, DataTableEvent, DataTableHeaderCell, DataTablePart,
    DataTablePress, DataTableProps, DataTableRange, DataTableRows, DataTableSelection,
    DataTableSort, DataTableSortDirection, DataTableStyles, DataTableTarget, data_table_with,
};
pub use nsh_base::{SelectValue, TreeEntry, TreeItem};
pub use plot::{
    AppearKey, Arc, ArcElement, ArcProps, Area, AreaElement, AreaProps, AreaY0, Axis,
    AxisLabelPlacement, AxisLabelStyle, AxisPlacement, BandScale, Bar, BarBase, BarCornerRadii,
    BarElement, BarLabelStyle, BarProps, Cell, CellElement, CellLabelStyle, CellProps, ColorScale,
    DivergingScale, Dot, DotElement, DotProps, DotRadius, Grid, GridElement, GridProps, Line,
    LineElement, LineProps, LinearScale, OrdinalScale, Pie, PieElement, PieLabelStyle, PieProps,
    Plot, PlotAccessibilityValue, PlotAppearScope, PlotAppearScopeElement, PlotAppearScopeProps,
    PlotAxis, PlotAxisElement, PlotAxisProps, PlotElement, PlotEvent, PlotLabel, PlotLabelElement,
    PlotLabelProps, PlotMotion, PlotProps, PlotText, PlotTextAlign, RadialGrid, RadialGridElement,
    RadialGridProps, RadialLine, RadialLineElement, RadialLineProps, RadiusScale, RowAccessor,
    RowClass, RowText, Rows, Rule, RuleElement, RuleProps, Sankey, SankeyAlign, SankeyElement,
    SankeyLinkClass, SankeyLinks, SankeyProps, SankeyValueLabel, SankeyValueScale, Scale,
    SequentialScale, SliceClass, TickFormat, TooltipPlacement, Treemap, TreemapElement,
    TreemapLabelPlacement, TreemapPadding, TreemapProps, TreemapSort, TreemapValueLabel,
    ValueScale, arc, area, axis, bar, cell, dot, grid, line, pie, plot, plot_appear_scope,
    plot_axis, plot_label, radial_grid, radial_line, rule, sankey, treemap,
};
pub use recipes::{
    CandlestickChart, CandlestickChartElement, CandlestickChartProps, CandlestickRow, FunnelChart,
    FunnelChartElement, FunnelChartProps, FunnelStage, HeatmapChart, HeatmapChartElement,
    HeatmapChartProps, RadarChart, RadarChartElement, RadarChartProps, RadarSeries, WaterfallChart,
    WaterfallChartElement, WaterfallChartProps, WaterfallRow, candlestick_chart, funnel_chart,
    heatmap_chart, radar_chart, waterfall_chart,
};
pub use tree::{Tree, TreeElement, TreeEvent, TreeFile, TreeFileFilter, TreeFileStatus, TreeProps};

/// A chart over configured `config` series.
pub fn chart(config: Vec<ChartConfigItem>) -> ChartElement {
    chart::chart().config(config)
}

/// A chart legend over configured series.
pub fn chart_legend(config: Vec<ChartConfigItem>) -> ChartLegendElement {
    chart::chart_legend().config(config)
}

/// A chart tooltip.
pub fn chart_tooltip() -> ChartTooltipElement {
    chart::chart_tooltip()
}

/// A compact multi-line ASCII sparkline over `series`.
pub fn sparkline(series: Vec<ChartSeries>) -> SparklineElement {
    chart::sparkline().series(series)
}

/// A data table over `columns` and `data`.
pub fn data_table(columns: Vec<DataTableColumn>, data: DataTableRows) -> DataTableElement {
    data_table_with(columns, data)
}

/// A tree over `items`.
pub fn tree(items: Vec<nsh_base::TreeItem>) -> TreeElement {
    tree::tree().items(items)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    chart::register(registry);
    data_table::register(registry);
    plot::register(registry);
    recipes::register(registry);
    tree::register(registry);
}
