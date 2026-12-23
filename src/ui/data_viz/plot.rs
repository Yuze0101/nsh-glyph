//! Square, monospace plot components on `nsh/base`'s native plot engine.
//!
//! This module is a thin presentation layer over
//! [`nsh_base::plot`](nsh_base::plot). The data model, scales, series
//! geometry, pointer and keyboard interaction, accessibility, animation and
//! chart mathematics stay in `nsh/base`; this crate contributes the
//! terminal-paper surface, square marks and theme-token defaults.
//!
//! Rust apps use the builders here, which start from the same props and
//! events as `nsh/base` and apply the `nsh-glyph` classes first. TSX apps
//! import the registered components from `nsh-glyph`; their wrappers delegate
//! to `nsh/base` with the same props, events and accessibility behavior.
//! App classes and styles still come last and win.
//!
//! ```ignore
//! use nsh_glyph::{area, grid, line, plot, plot_axis, Area, Line, Rows};
//! use nsh_core::element::RowAccessor;
//!
//! let rows = Rows::from_columns(
//!     4,
//!     [("value".into(), vec![3.0, 7.0, 5.0, 11.0])],
//! );
//!
//! plot()
//!     .data(rows)
//!     .y(RowAccessor::key("value"))
//!     .accessibility_label("Weekly builds")
//!     .h_48()
//!     .child(grid())
//!     .child(area())
//!     .child(line())
//!     .child(plot_axis());
//! ```
//!
//! The official names are preserved: `Plot`, `Line`, `Area`, `Bar`, `Rule`,
//! `Dot`, `Cell`, `Grid`, `Pie`, `Arc`, `RadialLine`, `RadialGrid`,
//! `PlotAxis`, `PlotLabel`, `Sankey` and `Treemap`. [`Axis`] and [`Label`]
//! are Rust-only aliases for the two `Plot`-prefixed names.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, NoEvent, Scope, SharedString};

use super::{MICRO_LABEL, MICRO_MARK};

use crate::ui::foundation::style::sx;
pub use nsh_base::plot::{
    AppearKey, Arc, ArcElement, ArcProps, Area, AreaElement, AreaProps, AreaY0, AxisLabelPlacement,
    AxisLabelStyle, AxisPlacement, BandScale, Bar, BarBase, BarCornerRadii, BarElement,
    BarLabelStyle, BarProps, Cell, CellElement, CellLabelStyle, CellProps, ColorScale, Curve,
    DivergingScale, Dot, DotElement, DotProps, DotRadius, Grid, GridElement, GridProps, Line,
    LineElement, LineProps, LinearScale, OrdinalScale, Pie, PieElement, PieLabelStyle, PieProps,
    Plot, PlotAccessibilityValue, PlotAppearScope, PlotAppearScopeElement, PlotAppearScopeProps,
    PlotAxis, PlotAxisElement, PlotAxisProps, PlotElement, PlotEvent, PlotLabel, PlotLabelElement,
    PlotLabelProps, PlotMotion, PlotProps, PlotText, PlotTextAlign, RadialGrid, RadialGridElement,
    RadialGridProps, RadialLine, RadialLineElement, RadialLineProps, RadiusScale, RowClass, Rule,
    RuleElement, RuleProps, Sankey, SankeyAlign, SankeyElement, SankeyLinkClass, SankeyLinks,
    SankeyProps, SankeyValueLabel, SankeyValueScale, Scale, SequentialScale, SliceClass,
    TickFormat, TooltipPlacement, Treemap, TreemapElement, TreemapLabelPlacement, TreemapPadding,
    TreemapProps, TreemapSort, TreemapValueLabel, ValueScale,
};
pub use nsh_core::element::{RowAccessor, RowText, Rows};

/// A Rust-friendly name for [`PlotAxis`].
pub type Axis = PlotAxis;

/// A Rust-friendly name for [`PlotLabel`].
pub type Label = PlotLabel;

const PLOT_ROOT: &str = sx![
    "relative w-full min-h-40",
    square,
    "border",
    line,
    card_bg,
    mono,
    body,
    ink
];
const AXIS_TEXT: &str = MICRO_LABEL;
const MARK_TEXT: &str = MICRO_MARK;
const LINE: &str = "fill-none stroke-2";
const AREA: &str = "stroke-2";
const BAR_OR_DOT: &str = "stroke-none";
const GRID: &str = "stroke-border stroke-1";
const RULE_MARK: &str = "stroke-2";
const RADIAL_LINE: &str = "fill-none stroke-foreground stroke-2";
const RADIAL_GRID: &str = "stroke-border stroke-1";
const PIE: &str = sx!["stroke-background stroke-1", mono, meta, "font-bold"];
const ARC: &str = "stroke-background stroke-2";
const TREEMAP: &str = sx!["stroke-background stroke-1", mono, meta, "font-bold"];
const SANKEY: &str = sx!["stroke-background", mono, meta, "font-bold"];

/// A plot with the terminal-paper surface and square default marks.
///
/// Data, scales, hover reporting and accessibility are [`Plot`]'s. Add marks
/// as children; their paint inherits from this root.
pub fn plot() -> PlotElement {
    nsh_base::plot::plot().app_class(Some(SharedString::from(PLOT_ROOT)))
}

/// A line mark on the plot's scales.
pub fn line() -> LineElement {
    nsh_base::plot::line().app_class(Some(SharedString::from(LINE)))
}

/// A filled area mark under its line.
pub fn area() -> AreaElement {
    nsh_base::plot::area().app_class(Some(SharedString::from(AREA)))
}

/// A bar mark, square by default.
pub fn bar() -> BarElement {
    nsh_base::plot::bar().app_class(Some(SharedString::from(BAR_OR_DOT)))
}

/// A straight rule mark, such as a candle wick or error bar.
pub fn rule() -> RuleElement {
    nsh_base::plot::rule().app_class(Some(SharedString::from(RULE_MARK)))
}

/// A scatter/bubble dot mark.
pub fn dot() -> DotElement {
    nsh_base::plot::dot().app_class(Some(SharedString::from(BAR_OR_DOT)))
}

/// A heatmap cell mark.
pub fn cell() -> CellElement {
    nsh_base::plot::cell().app_class(Some(SharedString::from(TREEMAP)))
}

/// Grid lines on the plot's scales.
pub fn grid() -> GridElement {
    nsh_base::plot::grid().app_class(Some(SharedString::from(GRID)))
}

/// The official `PlotAxis` builder with monospace tick labels.
pub fn plot_axis() -> PlotAxisElement {
    nsh_base::plot::plot_axis().app_class(Some(SharedString::from(AXIS_TEXT)))
}

/// A Rust-friendly alias for [`plot_axis`].
pub fn axis() -> PlotAxisElement {
    plot_axis()
}

/// The official `PlotLabel` builder with small terminal text.
pub fn plot_label() -> PlotLabelElement {
    nsh_base::plot::plot_label().app_class(Some(SharedString::from(MARK_TEXT)))
}

/// A Rust-friendly alias for [`plot_label`].
pub fn label() -> PlotLabelElement {
    plot_label()
}

/// A pie mark with square, separated slices by default.
pub fn pie() -> PieElement {
    nsh_base::plot::pie().app_class(Some(SharedString::from(PIE)))
}

/// A single arc or gauge track.
pub fn arc() -> ArcElement {
    nsh_base::plot::arc().app_class(Some(SharedString::from(ARC)))
}

/// A radar/spider series.
pub fn radial_line() -> RadialLineElement {
    nsh_base::plot::radial_line().app_class(Some(SharedString::from(RADIAL_LINE)))
}

/// A radar grid.
pub fn radial_grid() -> RadialGridElement {
    nsh_base::plot::radial_grid().app_class(Some(SharedString::from(RADIAL_GRID)))
}

/// A Sankey flow diagram.
pub fn sankey() -> SankeyElement {
    nsh_base::plot::sankey().app_class(Some(SharedString::from(SANKEY)))
}

/// A squarified treemap.
pub fn treemap() -> TreemapElement {
    nsh_base::plot::treemap().app_class(Some(SharedString::from(TREEMAP)))
}

/// Remembers which plot appearances finished inside it.
pub fn plot_appear_scope() -> PlotAppearScopeElement {
    nsh_base::plot::plot_appear_scope()
}

macro_rules! native_component {
    ($name:ident, $base:ty, $props:ty, $event:ty, $class:expr, $doc:expr $(,)?) => {
        #[derive(Debug, Default, Clone, Copy)]
        #[allow(dead_code)]
        pub(crate) struct $name;

        impl Component for $name {
            type Props = $props;
            type Event = $event;

            const DOC: &'static str = $doc;

            fn view(props: Self::Props, cx: Scope<Self::Event>) -> impl IntoElement {
                <$base as Component>::view(props, cx)
            }
        }
    };
}

pub(crate) mod native {
    use super::*;

    native_component!(
        Plot,
        nsh_base::plot::Plot,
        nsh_base::plot::PlotProps,
        nsh_base::plot::PlotEvent,
        PLOT_ROOT,
        "A square, monospace plot with the data, scales, hover, keyboard and \
         accessibility behavior of nsh/base."
    );

    native_component!(
        PlotAppearScope,
        nsh_base::plot::PlotAppearScope,
        nsh_base::plot::PlotAppearScopeProps,
        NoEvent,
        "",
        "Remembers finished plot appearances within an nsh-glyph list."
    );

    native_component!(
        Line,
        nsh_base::plot::Line,
        nsh_base::plot::LineProps,
        NoEvent,
        LINE,
        "A line series on an nsh-glyph Plot."
    );

    native_component!(
        Area,
        nsh_base::plot::Area,
        nsh_base::plot::AreaProps,
        NoEvent,
        AREA,
        "A filled area series on an nsh-glyph Plot."
    );

    native_component!(
        Bar,
        nsh_base::plot::Bar,
        nsh_base::plot::BarProps,
        NoEvent,
        BAR_OR_DOT,
        "A square bar series on an nsh-glyph Plot.",
    );

    native_component!(
        Rule,
        nsh_base::plot::Rule,
        nsh_base::plot::RuleProps,
        NoEvent,
        RULE_MARK,
        "A straight rule mark on an nsh-glyph Plot."
    );

    native_component!(
        Dot,
        nsh_base::plot::Dot,
        nsh_base::plot::DotProps,
        NoEvent,
        BAR_OR_DOT,
        "A dot or bubble series on an nsh-glyph Plot."
    );

    native_component!(
        Cell,
        nsh_base::plot::Cell,
        nsh_base::plot::CellProps,
        NoEvent,
        TREEMAP,
        "A heatmap cell series on an nsh-glyph Plot.",
    );

    native_component!(
        Grid,
        nsh_base::plot::Grid,
        nsh_base::plot::GridProps,
        NoEvent,
        GRID,
        "Theme-border grid lines on an nsh-glyph Plot."
    );

    native_component!(
        PlotAxis,
        nsh_base::plot::PlotAxis,
        nsh_base::plot::PlotAxisProps,
        NoEvent,
        AXIS_TEXT,
        "An axis on an nsh-glyph Plot with small monospace tick labels."
    );

    native_component!(
        PlotLabel,
        nsh_base::plot::PlotLabel,
        nsh_base::plot::PlotLabelProps,
        NoEvent,
        MARK_TEXT,
        "Point labels on an nsh-glyph Plot."
    );

    native_component!(
        Pie,
        nsh_base::plot::Pie,
        nsh_base::plot::PieProps,
        NoEvent,
        PIE,
        "A pie or donut on an nsh-glyph Plot with square, separated slices.",
    );

    native_component!(
        Arc,
        nsh_base::plot::Arc,
        nsh_base::plot::ArcProps,
        NoEvent,
        ARC,
        "An arc or gauge track on an nsh-glyph Plot."
    );

    native_component!(
        RadialLine,
        nsh_base::plot::RadialLine,
        nsh_base::plot::RadialLineProps,
        NoEvent,
        RADIAL_LINE,
        "A radar series on an nsh-glyph Plot."
    );

    native_component!(
        RadialGrid,
        nsh_base::plot::RadialGrid,
        nsh_base::plot::RadialGridProps,
        NoEvent,
        RADIAL_GRID,
        "Theme-border radar rings and spokes on an nsh-glyph Plot."
    );

    native_component!(
        Sankey,
        nsh_base::plot::Sankey,
        nsh_base::plot::SankeyProps,
        NoEvent,
        SANKEY,
        "A Sankey flow diagram on an nsh-glyph Plot.",
    );

    native_component!(
        Treemap,
        nsh_base::plot::Treemap,
        nsh_base::plot::TreemapProps,
        NoEvent,
        TREEMAP,
        "A squarified treemap on an nsh-glyph Plot.",
    );
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry
        .register::<native::Plot>()
        .register::<native::PlotAppearScope>()
        .register::<native::Line>()
        .register::<native::Area>()
        .register::<native::Bar>()
        .register::<native::Rule>()
        .register::<native::Dot>()
        .register::<native::Cell>()
        .register::<native::Grid>()
        .register::<native::PlotAxis>()
        .register::<native::PlotLabel>()
        .register::<native::Pie>()
        .register::<native::Arc>()
        .register::<native::RadialLine>()
        .register::<native::RadialGrid>()
        .register::<native::Sankey>()
        .register::<native::Treemap>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::geometry::px;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            PLOT_ROOT,
            AXIS_TEXT,
            MARK_TEXT,
            LINE,
            AREA,
            BAR_OR_DOT,
            GRID,
            RULE_MARK,
            RADIAL_LINE,
            RADIAL_GRID,
            PIE,
            ARC,
            TREEMAP,
            SANKEY,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_crate_root_reexports_the_plot_curve() {
        let _: crate::Curve = nsh_base::plot::Curve::Linear;
    }

    #[test]
    fn shared_plot_dataset_feeds_series_and_graph_marks() {
        let rows = Rows::from_columns(
            4,
            [
                ("month".into(), vec![0.0, 1.0, 2.0, 3.0]),
                ("value".into(), vec![12.0, 18.0, 9.0, 24.0]),
            ],
        );
        assert_eq!(rows.len(), 4);
        assert_eq!(
            RowAccessor::key("value").values_now(&rows).as_deref(),
            Some(&[12.0, 18.0, 9.0, 24.0][..])
        );
        let labels = RowText::from_fn(|i| format!("M{}", i + 1).into())
            .texts_now(&rows)
            .expect("labels");
        assert_eq!(labels[2].as_ref(), "M3");

        let links = SankeyLinks::new([(0, 1, 4.0), (1, 2, 3.0)]);
        assert_eq!(links.0.len(), 2);
        assert_eq!(
            links.0.column("value"),
            Some(&[4.0, 3.0][..]),
            "the same rows feed the Sankey link model"
        );
        assert_eq!(
            TreemapPadding::from([px(3.0), px(1.0)]).0,
            [px(3.0), px(1.0)]
        );
    }

    #[test]
    fn the_native_set_exports_the_whole_plot_family() {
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
                "Arc",
                "Area",
                "Bar",
                "Cell",
                "Dot",
                "Grid",
                "Line",
                "Pie",
                "Plot",
                "PlotAppearScope",
                "PlotAxis",
                "PlotLabel",
                "RadialGrid",
                "RadialLine",
                "Rule",
                "Sankey",
                "Treemap",
            ]
        );
        let plot = registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == "Plot")
            .expect("the Plot wrapper");
        let expected_props = [
            ("Arc", 5),
            ("Area", 11),
            ("Bar", 13),
            ("Cell", 12),
            ("Dot", 10),
            ("Grid", 4),
            ("Line", 11),
            ("Pie", 18),
            ("Plot", 21),
            ("PlotAppearScope", 2),
            ("PlotAxis", 12),
            ("PlotLabel", 2),
            ("RadialGrid", 7),
            ("RadialLine", 15),
            ("Rule", 6),
            ("Sankey", 21),
            ("Treemap", 29),
        ];
        for (name, count) in expected_props {
            let spec = registry
                .specs()
                .into_iter()
                .find(|spec| spec.export == name)
                .expect("a registered plot component");
            assert_eq!(spec.props.len(), count, "{name} props");
        }
        assert!(plot.props.iter().any(|prop| prop.name == "data"));
        assert!(
            plot.props
                .iter()
                .any(|prop| prop.name == "accessibilityLabel")
        );
        assert!(plot.events.iter().any(|event| event.name == "hoverChange"));
    }
}
