//! A dense terminal-grid data table on `nsh/base`.
//!
//! The wrapper keeps the complete upstream prop, event and ref surface.
//! `nsh/base` owns virtualization, selection, sorting requests, resizing,
//! moving, fixed columns, loading and clipboard behavior; this crate
//! supplies square terminal-paper defaults which the app can override
//! through `classes` and `styles`.
//!
//! Sorting indicators are drawn by `nsh/base` with Unicode chevrons because
//! its `DataTableClasses` API can style the indicator nodes but cannot
//! replace their glyphs. This is an upstream rendering detail, not a
//! missing data-table capability.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{
    Component, ComponentElement, IntoElement, Length, Methods, Prop, Props, Scope, SharedString,
};
use nsh_core::prelude::*;

pub use nsh_base::data_table::ColumnFixed;
pub use nsh_base::{
    DataTableAlign, DataTableApi, DataTableCell, DataTableCellClass, DataTableCellPosition,
    DataTableCellRange, DataTableClasses, DataTableColumn, DataTableColumnGroup,
    DataTableColumnMove, DataTableColumnPress, DataTableContextMenu, DataTableDump, DataTableEvent,
    DataTableHeaderCell, DataTablePart, DataTablePress, DataTableProps, DataTableRange,
    DataTableRows, DataTableSelection, DataTableSort, DataTableSortDirection, DataTableStyles,
    DataTableTarget, SelectValue,
};

use crate::cn::cn;
use crate::ui::foundation::style::sx;

const ROOT: &str = sx!["flex-1 w-full border", line, card_bg, mono, ink];
const ROW_HEIGHT: f32 = 32.0;
const HEADER_HEIGHT: f32 = 32.0;
const TABLE_BORDER: f32 = 4.0;
const MIN_HEIGHT: f32 = 68.0;
const MAX_HEIGHT: f32 = 320.0;

const HEADER: &str = sx![muted_bg, muted_ink];
const GROUP_CELL: &str = sx!["border-r border-b", line, "px-2 py-1", meta, "font-bold"];
const HEADER_CELL: &str = sx!["border-r border-b", line, "px-2 py-1", meta, "font-bold"];
const HEADER_CONTENT: &str = "flex flex-row items-center justify-between gap-2";
const HEADER_DRAGGING: &str = sx!["border-dashed", signal_line, well_bg, ink];
const HEADER_SORTED: &str = sx![accent_fill];
const HEADER_SELECTED: &str = sx![signal_fill];
const SORT_INDICATOR: &str = sx!["shrink-0", mono, meta, "font-bold"];
const SORT_ASCENDING: &str = sx![signal_ink];
const SORT_DESCENDING: &str = sx![signal_ink];
const RESIZE_HANDLE: &str = sx![line_bg];
const MOVE_INDICATOR: &str = sx![signal_bg];
const ROW: &str = sx!["border-b", line];
const ROW_ODD: &str = sx![muted_bg];
const ROW_HOVER: &str = sx![well_bg];
const ROW_SELECTED: &str = sx![accent_fill];
const ROW_ACTIVE: &str = "outline outline-1 outline-primary";
const CELL: &str = sx!["border-b", line, "px-2 py-1", body];
const CELL_SELECTED: &str = sx![signal_fill];
const CELL_ACTIVE: &str = "outline outline-1 outline-primary";
const CELL_COLUMN_SELECTED: &str = sx![accent_bg];
const ROW_HEADER: &str = sx!["border-r border-b", line, muted_bg, "px-2", body, muted_ink];
const ROW_HEADER_HIGHLIGHTED: &str = sx![accent_fill];
const ROW_HEADER_CORNER: &str = sx!["border-r border-b", line, muted_bg];
const FIXED_EDGE: &str = sx!["border-r", line];
const SELECTION_FILL: &str = sx![accent_bg];
const SELECTION_OUTLINE: &str = sx!["border", signal_line];
const EMPTY: &str = sx!["p-8 text-center", body, muted_ink];

fn table_min_height(rows: usize) -> f32 {
    (HEADER_HEIGHT + TABLE_BORDER + rows as f32 * ROW_HEIGHT).clamp(MIN_HEIGHT, MAX_HEIGHT)
}

fn join(default: &str, extra: &Option<SharedString>) -> Option<SharedString> {
    Some(cn([default, extra.as_deref().unwrap_or("")]))
}

fn merge_classes(user: &DataTableClasses) -> DataTableClasses {
    let mut out = user.clone();
    macro_rules! defaults {
        ($($field:ident => $class:expr),* $(,)?) => {
            $(
                out.$field = join($class, &out.$field);
            )*
        };
    }
    defaults! {
        root => ROOT,
        header => HEADER,
        group_cell => GROUP_CELL,
        header_cell => HEADER_CELL,
        header_content => HEADER_CONTENT,
        header_cell_dragging => HEADER_DRAGGING,
        header_cell_sorted => HEADER_SORTED,
        header_cell_selected => HEADER_SELECTED,
        sort_indicator => SORT_INDICATOR,
        sort_ascending => SORT_ASCENDING,
        sort_descending => SORT_DESCENDING,
        resize_handle => RESIZE_HANDLE,
        move_indicator => MOVE_INDICATOR,
        row => ROW,
        row_odd => ROW_ODD,
        row_hover => ROW_HOVER,
        row_selected => ROW_SELECTED,
        row_active => ROW_ACTIVE,
        cell => CELL,
        cell_selected => CELL_SELECTED,
        cell_active => CELL_ACTIVE,
        cell_column_selected => CELL_COLUMN_SELECTED,
        row_header => ROW_HEADER,
        row_header_highlighted => ROW_HEADER_HIGHLIGHTED,
        row_header_corner => ROW_HEADER_CORNER,
        fixed_edge => FIXED_EDGE,
        selection_fill => SELECTION_FILL,
        selection_outline => SELECTION_OUTLINE,
        empty => EMPTY,
    }
    out
}

/// An `nsh-glyph` data-table element.
pub type DataTableElement = ComponentElement<DataTable>;

/// A sortable, selectable terminal data table.
///
/// The upstream view runs in this component's scope, so every
/// `nsh/base` prop, event and `DataTableApi` ref method is preserved.
#[derive(Debug, Default, Clone, Copy)]
pub struct DataTable;

impl Component for DataTable {
    type Props = DataTableProps;
    type Event = DataTableEvent;

    const METHODS: Methods = Methods::of::<DataTableApi>();
    const DOC: &'static str = "A dense terminal data table with the complete nsh/base prop, \
        event and ref surface, plus square monospace defaults.";

    fn view(mut props: Self::Props, cx: Scope<Self::Event>) -> impl IntoElement {
        let rows = props.data;
        let classes = props.classes;
        props.classes = Prop::bind(move || merge_classes(&classes.get()));
        view()
            .grid()
            .flex()
            .w_full()
            .min_h(move || Length::from(px(table_min_height(rows.with(|rows| rows.len())))))
            .child(<nsh_base::DataTable as Component>::view(props, cx))
    }
}

/// An empty data table.
pub fn data_table() -> DataTableElement {
    DataTable::element(DataTableProps::initial())
}

/// A data table over `columns` and `data`.
pub fn data_table_with(columns: Vec<DataTableColumn>, data: DataTableRows) -> DataTableElement {
    let mut props = DataTableProps::initial();
    props.columns = Prop::new(columns);
    props.data = Prop::new(data);
    DataTable::element(props)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DataTable>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::ComponentSpec;

    #[test]
    fn every_class_is_known_to_nsh() {
        let classes = merge_classes(&DataTableClasses::default());
        let mut all = Vec::new();
        macro_rules! collect {
            ($($field:ident),* $(,)?) => {
                $(
                    if let Some(class) = classes.$field.as_deref() {
                        all.push(class);
                    }
                )*
            };
        }
        collect!(
            root,
            header,
            group_cell,
            header_cell,
            header_content,
            header_cell_dragging,
            header_cell_sorted,
            header_cell_selected,
            sort_indicator,
            sort_ascending,
            sort_descending,
            resize_handle,
            move_indicator,
            row,
            row_odd,
            row_hover,
            row_selected,
            row_active,
            cell,
            cell_selected,
            cell_active,
            cell_column_selected,
            row_header,
            row_header_highlighted,
            row_header_corner,
            fixed_edge,
            selection_fill,
            selection_outline,
            empty,
        );
        let unknown = crate::cn::unknown_classes(&all.join(" "));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn app_classes_are_appended_after_the_ascii_defaults() {
        let mut classes = DataTableClasses::default();
        classes.root = Some(SharedString::from("custom-root"));
        let merged = merge_classes(&classes);
        let root = merged.root.as_deref().expect("a root class");
        assert!(root.starts_with(ROOT));
        assert!(root.ends_with("custom-root"));
    }

    #[test]
    fn minimum_height_tracks_rows_up_to_the_scroll_cap() {
        assert_eq!(table_min_height(0), MIN_HEIGHT);
        assert_eq!(table_min_height(1), MIN_HEIGHT);
        assert_eq!(table_min_height(4), 164.0);
        assert_eq!(table_min_height(100), MAX_HEIGHT);
    }

    #[test]
    fn the_full_upstream_surface_is_preserved() {
        let mut ours = Registry::ui_set("nsh-glyph");
        register(&mut ours);
        let ours = surface(&ours, "DataTable");

        let mut upstream = Registry::ui_set("nsh/base");
        upstream.register::<nsh_base::DataTable>();
        let upstream = surface(&upstream, "DataTable");

        assert_eq!(ours.props, upstream.props);
        assert_eq!(ours.events, upstream.events);
        assert_eq!(ours.methods, upstream.methods);
        assert!(
            ours.methods
                .iter()
                .any(|method| method.starts_with("fitColumn:"))
        );
        assert!(
            ours.methods
                .iter()
                .any(|method| method.starts_with("dump:"))
        );
    }

    #[derive(Debug, PartialEq)]
    struct Surface {
        props: Vec<String>,
        events: Vec<String>,
        methods: Vec<String>,
    }

    fn surface(registry: &Registry, export: &str) -> Surface {
        let spec: ComponentSpec = (*registry
            .specs()
            .into_iter()
            .find(|spec| spec.export == export)
            .unwrap_or_else(|| panic!("{export} is registered")))
        .clone();
        Surface {
            props: spec
                .props
                .into_iter()
                .map(|prop| format!("{}:{}:{:?}", prop.name, prop.ts, prop.kind))
                .collect(),
            events: spec
                .events
                .into_iter()
                .map(|event| format!("{}:{}:{}", event.name, event.arg, event.data))
                .collect(),
            methods: spec
                .methods
                .into_iter()
                .map(|method| {
                    let params = method
                        .params
                        .iter()
                        .map(|(name, ts, _)| format!("{name}:{ts}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(
                        "{}:{}:{}:{:?}",
                        method.name, method.doc, params, method.returns
                    )
                })
                .collect(),
        }
    }
}
