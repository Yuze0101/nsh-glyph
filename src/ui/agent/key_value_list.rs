//! Left-label/right-value rows with groups, unknown values and dense mode.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "flex w-full min-w-0 flex-col bg-background font-mono text-foreground";
const GROUP: &str = "flex min-w-0 flex-col";
const GROUP_SEP: &str = "flex min-w-0 flex-col border-t border-border";
const GROUP_TITLE: &str = "px-2 py-1 font-mono text-[11px] font-bold tracking-[0.12em] \
    text-muted-foreground";
const ROW: &str = "flex min-w-0 flex-row items-center gap-3 bg-transparent px-2.5 py-1";
const ROW_DENSE: &str = "flex min-w-0 flex-row items-center gap-3 bg-transparent px-2 py-0.5";
const ROW_INTERACTIVE: &str = "cursor-pointer hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const LABEL_WRAP: &str = "flex min-w-0 flex-1 flex-col";
const LABEL: &str = "min-w-0 truncate font-mono text-xs text-foreground";
const NOTE: &str = "min-w-0 truncate font-mono text-[11px] text-muted-foreground";
const VALUE_WRAP: &str = "flex min-w-20 shrink-0 flex-row items-baseline justify-end gap-1 \
    text-right";
const VALUE: &str = "font-mono text-xs tabular-nums text-foreground";
const VALUE_UNKNOWN: &str = "font-mono text-xs tabular-nums text-muted-foreground";
const UNIT: &str = "font-mono text-[11px] text-muted-foreground";
const EMPTY: &str = "px-2.5 py-2 font-mono text-[11px] text-muted-foreground";
const FOOTER: &str = "border-t border-border px-2.5 py-1.5 font-mono text-[11px] \
    text-muted-foreground";

/// One left-label, right-value row.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct KeyValueItem {
    /// Row label.
    pub label: SharedString,
    /// Displayed value; ignored when `unknown` is true.
    pub value: SharedString,
    /// Optional unit rendered muted after the value.
    #[prop(skip_none)]
    pub unit: Option<SharedString>,
    /// Optional secondary note under the label.
    #[prop(skip_none)]
    pub note: Option<SharedString>,
    /// Renders an em dash and marks the value unknown.
    #[prop(default)]
    pub unknown: bool,
    /// Makes the row keyboard-focusable and emits `onRowPress`.
    #[prop(default)]
    pub interactive: bool,
}

impl KeyValueItem {
    /// A simple label/value row.
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            unit: None,
            note: None,
            unknown: false,
            interactive: false,
        }
    }

    /// Adds a unit.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Adds a secondary note.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Marks the value unknown.
    pub fn unknown(mut self) -> Self {
        self.unknown = true;
        self
    }

    /// Makes the row pressable.
    pub fn interactive(mut self) -> Self {
        self.interactive = true;
        self
    }
}

/// A titled group of rows.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct KeyValueGroup {
    /// Group heading; `:: {title}` is drawn when non-empty.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Rows in this group.
    #[prop(default)]
    pub rows: Vec<KeyValueItem>,
}

impl KeyValueGroup {
    /// A group with a heading.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn row(mut self, row: KeyValueItem) -> Self {
        self.rows.push(row);
        self
    }
}

/// Props for [`KeyValueList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyValueListProps {
    /// Grouped rows.
    #[prop(default)]
    pub groups: Prop<Vec<KeyValueGroup>>,
    /// Ungrouped rows rendered after the groups.
    #[prop(default)]
    pub rows: Prop<Vec<KeyValueItem>>,
    /// Machine-voice footer such as `Unknown unit price items 0`.
    pub footer: Prop<Option<SharedString>>,
    /// Compact row height.
    #[prop(default)]
    pub dense: Prop<bool>,
}

/// Events emitted by [`KeyValueList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyValueListEvent {
    /// An interactive row was activated.
    #[args(label)]
    RowPress(SharedString),
}

fn display_label(label: &str) -> SharedString {
    SharedString::from(Dialect::current().truncate_middle(label, 36))
}

fn row_view(item: KeyValueItem, dense: bool, cx: Scope<KeyValueListEvent>) -> AnyElement {
    let label = item.label.clone();
    let event_label = item.label.clone();
    let mut row = view()
        .role(if item.interactive {
            AccessibilityRole::Button
        } else {
            AccessibilityRole::Group
        })
        .label(if item.unknown {
            format!("{}: unknown", item.label)
        } else if let Some(unit) = item.unit.as_ref() {
            format!("{}: {} {unit}", item.label, item.value)
        } else {
            format!("{}: {}", item.label, item.value)
        })
        .app_class(Some(cn([
            if dense { ROW_DENSE } else { ROW },
            if item.interactive {
                ROW_INTERACTIVE
            } else {
                ""
            },
        ])));
    if item.interactive {
        row = row
            .focusable(true)
            .on_press(move |_: &()| cx.emit(KeyValueListEvent::RowPress(event_label.clone())));
    }
    let mut left = view()
        .app_class(Some(SharedString::from(LABEL_WRAP)))
        .child(text(display_label(label.as_str())).app_class(Some(SharedString::from(LABEL))));
    if let Some(note) = item.note {
        left = left.child(text(note).app_class(Some(SharedString::from(NOTE))));
    }
    let mut right = view().app_class(Some(SharedString::from(VALUE_WRAP)));
    if item.unknown {
        right = right.child(text("—").app_class(Some(SharedString::from(VALUE_UNKNOWN))));
    } else {
        right = right.child(text(item.value).app_class(Some(SharedString::from(VALUE))));
        if let Some(unit) = item.unit {
            right = right.child(text(unit).app_class(Some(SharedString::from(UNIT))));
        }
    }
    row.child(left).child(right).into_element()
}

/// A left-name/right-value list with optional groups, units and footer.
#[component]
pub fn KeyValueList(props: KeyValueListProps, cx: Scope<KeyValueListEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let groups = props.groups.get();
            let rows = props.rows.get();
            if groups.is_empty() && rows.is_empty() {
                return Some(
                    text(":: No data")
                        .app_class(Some(SharedString::from(EMPTY)))
                        .into_element(),
                );
            }
            let dense = props.dense.get();
            let mut column = view().flex_col();
            let mut rendered_any = false;
            for group in groups {
                let mut section = view().app_class(Some(SharedString::from(if rendered_any {
                    GROUP_SEP
                } else {
                    GROUP
                })));
                if let Some(title) = group.title.filter(|title| !title.trim().is_empty()) {
                    section = section.child(
                        text(format!(":: {title}"))
                            .app_class(Some(SharedString::from(GROUP_TITLE))),
                    );
                }
                for row in group.rows {
                    section = section.child(row_view(row, dense, cx));
                }
                column = column.child(section);
                rendered_any = true;
            }
            if !rows.is_empty() {
                let mut section = view().app_class(Some(SharedString::from(if rendered_any {
                    GROUP_SEP
                } else {
                    GROUP
                })));
                for row in rows {
                    section = section.child(row_view(row, dense, cx));
                }
                column = column.child(section);
            }
            if let Some(footer) = props.footer.get().filter(|value| !value.trim().is_empty()) {
                let label = if footer.starts_with("::") {
                    footer
                } else {
                    SharedString::from(format!(":: {footer}"))
                };
                column = column.child(text(label).app_class(Some(SharedString::from(FOOTER))));
            }
            Some(column.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<KeyValueList>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            GROUP,
            GROUP_SEP,
            GROUP_TITLE,
            ROW,
            ROW_DENSE,
            ROW_INTERACTIVE,
            LABEL_WRAP,
            LABEL,
            NOTE,
            VALUE_WRAP,
            VALUE,
            VALUE_UNKNOWN,
            UNIT,
            EMPTY,
            FOOTER,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
