//! A dense terminal-grid table built on `nsh/base` table semantics.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::motion::{Glow, Rung, motion_active};

const TABLE: &str = "flex w-full flex-col overflow-hidden rounded-none border \
    border-border bg-card font-mono text-foreground";
const HEADER: &str = "border-b border-border bg-muted text-muted-foreground";
const BODY: &str = "flex flex-col";
const FOOTER: &str = "border-t border-border bg-secondary";
const ROW: &str = "flex flex-row border-b border-l-2 border-l-transparent border-border \
    hover:bg-secondary hover:text-foreground";
const ROW_SELECTED: &str = "border-l-2 border-l-primary bg-secondary text-foreground";
const HEAD: &str = "flex-1 items-center justify-start border-r border-border px-3 py-2 \
    text-[11px] font-bold";
const CELL: &str = "flex-1 items-center justify-start border-r border-border px-3 py-2 text-[13px]";
const CAPTION: &str = "border-t border-border px-3 py-2 text-[11px] text-muted-foreground";

/// Props for [`Table`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableProps {
    /// What screen readers call the table.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its header, body, rows and cells.
    pub children: Prop<Children>,
}

/// Props for the table's content-only parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TablePartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`TableRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableRowProps {
    /// Selected rows use the secondary fill and a left rule.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// The row's cells.
    pub children: Prop<Children>,
}

/// Props for [`TableHead`] and [`TableCell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCellProps {
    /// Text placed in the cell.
    pub text: Prop<Option<SharedString>>,
    /// Additional content after the text.
    pub children: Prop<Children>,
}

/// A table with a two-point outer grid.
#[component]
pub fn Table(props: TableProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::table()
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(TABLE)))
        .child(props.children)
}

/// The column-header row group.
#[component]
pub fn TableHeader(props: TablePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::table_header()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The data-row group.
#[component]
pub fn TableBody(props: TablePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::table_body()
        .app_class(Some(SharedString::from(BODY)))
        .child(props.children)
}

/// The summary-row group.
#[component]
pub fn TableFooter(props: TablePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::table_footer()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

/// One row of cells.
#[component]
pub fn TableRow(props: TableRowProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let glow = Glow::new();
    let last = stored(props.selected.get_untracked());
    effect(move || {
        let now = props.selected.get();
        if last.replace(now) != now {
            glow.pulse(motion_active(true));
        }
    });
    nsh_base::table_row()
        .app_class(move || {
            let rung = glow.rung();
            Some(if rung == Rung::Rest {
                cn([
                    ROW,
                    if props.selected.get() {
                        ROW_SELECTED
                    } else {
                        ""
                    },
                ])
            } else {
                cn([ROW, rung.surface(), rung.ink()])
            })
        })
        .child(props.children)
}

/// One column header.
#[component]
pub fn TableHead(props: TableCellProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    nsh_base::table_head()
        .app_class(Some(SharedString::from(HEAD)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// One table cell.
#[component]
pub fn TableCell(props: TableCellProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    nsh_base::table_cell()
        .app_class(Some(SharedString::from(CELL)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// The table's title or note.
#[component]
pub fn TableCaption(props: TablePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::table_caption()
        .app_class(Some(SharedString::from(CAPTION)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Table>();
    registry.register::<TableHeader>();
    registry.register::<TableBody>();
    registry.register::<TableFooter>();
    registry.register::<TableRow>();
    registry.register::<TableHead>();
    registry.register::<TableCell>();
    registry.register::<TableCaption>();
}

#[cfg(test)]
mod tests {
    use nsh_core::element::Registry;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            super::TABLE,
            super::HEADER,
            super::BODY,
            super::FOOTER,
            super::ROW,
            super::ROW_SELECTED,
            super::HEAD,
            super::CELL,
            super::CAPTION,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_native_set_exports_the_caption() {
        let mut registry = Registry::ui_set("nsh-glyph");
        super::register(&mut registry);
        assert!(
            registry
                .specs()
                .iter()
                .any(|spec| spec.export == "TableCaption")
        );
    }
}
