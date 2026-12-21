//! Grouped settings rows with left labels, right controls, search and row states.

use std::{cell::RefCell, rc::Rc};

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::actions::{ToggleGroupType, toggle_group, toggle_group_item};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::forms_ext::switch::switch;
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col gap-4 bg-background font-mono text-foreground";
const HEADER: &str = "flex min-w-0 flex-col gap-1";
const TITLE: &str = "font-mono text-[20px] leading-tight font-bold text-foreground";
const PURPOSE: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const SEARCH_WRAP: &str = "relative flex w-full min-w-0 flex-row items-center";
const SEARCH_ICON: &str = "pointer-events-none absolute left-2 z-10 flex items-center";
const SEARCH_INPUT: &str = "h-8 w-full min-w-0 border border-input bg-card px-2 pl-7 pr-8 \
    font-mono text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const SEARCH_CLEAR: &str = "absolute right-1 z-10 flex size-6 cursor-pointer items-center \
    justify-center border-0 bg-transparent text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const GROUPS: &str = "flex min-w-0 flex-col gap-4";
const GROUP: &str = "flex min-w-0 flex-col";
const GROUP_TITLE: &str = "pb-1 font-mono text-[11px] font-bold uppercase tracking-[0.12em] \
    text-muted-foreground";
const ROWS: &str = "flex min-w-0 flex-col";
const ROW: &str = "flex min-w-0 flex-col gap-2 border-b border-border py-2.5 \
    last:border-b-0 sm:flex-row sm:items-center sm:justify-between sm:gap-4";
const ROW_OFF: &str = "text-muted-foreground";
const LEFT: &str = "flex min-w-0 flex-1 flex-col gap-0.5";
const LABEL: &str = "min-w-0 font-mono text-[13px] leading-snug text-foreground";
const LABEL_OFF: &str = "min-w-0 font-mono text-[13px] leading-snug text-muted-foreground";
const DESCRIPTION: &str = "min-w-0 max-h-10 overflow-hidden font-mono text-[13px] leading-snug \
    text-muted-foreground";
const REASON: &str = "min-w-0 font-mono text-[11px] text-muted-foreground";
const ERROR: &str = "min-w-0 font-mono text-[11px] font-bold text-destructive";
const SAVING: &str = "min-w-0 font-mono text-[11px] text-accent-foreground";
const CONTROL: &str = "flex shrink-0 flex-row flex-wrap items-center gap-2 sm:justify-end";
const VALUE: &str = "font-mono text-[11px] tabular-nums text-muted-foreground";
const LINK: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border-0 bg-transparent px-1 font-mono text-[11px] font-bold text-accent-foreground \
    hover:text-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none disabled:text-muted-foreground";
const EMPTY: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border \
    px-1 py-3 font-mono text-[13px] text-muted-foreground";

/// The right-hand control rendered for a [`SettingsRow`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SettingsControlKind {
    /// No control.
    #[default]
    None,
    /// A dot-matrix switch with a 3×7 track and 3×3 thumb.
    Switch,
    /// A segmented toggle group.
    Segmented,
    /// An outlined action button.
    Button,
    /// A quiet link-style action.
    Link,
    /// A read-only value.
    Value,
}

/// One choice in a segmented [`SettingsControl`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SettingsOption {
    /// Value emitted when selected.
    pub value: SharedString,
    /// Visible segment label.
    pub label: SharedString,
}

impl SettingsOption {
    /// A segment with a value and label.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// The control slot drawn at the right of a settings row.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SettingsControl {
    /// Which control to draw.
    #[prop(default)]
    pub kind: SettingsControlKind,
    /// Switch state.
    #[prop(default)]
    pub checked: bool,
    /// Selected segment or read-only value.
    #[prop(skip_none)]
    pub value: Option<SharedString>,
    /// Segmented choices.
    #[prop(default)]
    pub options: Vec<SettingsOption>,
    /// Button or link label.
    #[prop(skip_none)]
    pub label: Option<SharedString>,
}

impl SettingsControl {
    /// A switch control.
    pub fn switch(checked: bool) -> Self {
        Self {
            kind: SettingsControlKind::Switch,
            checked,
            ..Self::default()
        }
    }

    /// A segmented control.
    pub fn segmented(value: impl Into<SharedString>, options: Vec<SettingsOption>) -> Self {
        Self {
            kind: SettingsControlKind::Segmented,
            value: Some(value.into()),
            options,
            ..Self::default()
        }
    }

    /// An outlined action button.
    pub fn button(label: impl Into<SharedString>) -> Self {
        Self {
            kind: SettingsControlKind::Button,
            label: Some(label.into()),
            ..Self::default()
        }
    }

    /// A quiet link-style action.
    pub fn link(label: impl Into<SharedString>) -> Self {
        Self {
            kind: SettingsControlKind::Link,
            label: Some(label.into()),
            ..Self::default()
        }
    }

    /// A read-only value.
    pub fn value(value: impl Into<SharedString>) -> Self {
        Self {
            kind: SettingsControlKind::Value,
            value: Some(value.into()),
            ..Self::default()
        }
    }
}

/// One label/description row with a right-side control and optional states.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SettingsRow {
    /// Stable row identifier reported in change events.
    pub id: SharedString,
    /// Row name.
    pub label: SharedString,
    /// One-line description under the name.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Extra search terms.
    #[prop(default)]
    pub keywords: Vec<SharedString>,
    /// The right-hand control.
    #[prop(default)]
    pub control: SettingsControl,
    /// Disables the control and mutes the row.
    #[prop(default)]
    pub disabled: bool,
    /// Why the row is disabled.
    #[prop(skip_none)]
    pub disabled_reason: Option<SharedString>,
    /// The host is saving this row.
    #[prop(default)]
    pub saving: bool,
    /// A save failed and the host rolled the row back.
    #[prop(skip_none)]
    pub error: Option<SharedString>,
}

impl SettingsRow {
    /// A row with an id and name.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Adds a description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds search keywords.
    pub fn keywords(mut self, keywords: Vec<SharedString>) -> Self {
        self.keywords = keywords;
        self
    }

    /// Sets the right-hand control.
    pub fn control(mut self, control: SettingsControl) -> Self {
        self.control = control;
        self
    }

    /// Disables the row with a visible reason.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = true;
        self.disabled_reason = Some(reason.into());
        self
    }
}

/// A titled group of [`SettingsRow`]s.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct SettingsGroup {
    /// Group heading, drawn as `:: {title}` when present.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// Rows in this group.
    #[prop(default)]
    pub rows: Vec<SettingsRow>,
}

impl SettingsGroup {
    /// A group with a heading.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            rows: Vec::new(),
        }
    }

    /// Adds a row.
    pub fn row(mut self, row: SettingsRow) -> Self {
        self.rows.push(row);
        self
    }
}

/// Props for [`SettingsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SettingsListProps {
    /// Page title.
    pub title: Prop<Option<SharedString>>,
    /// One-line page purpose.
    pub purpose: Prop<Option<SharedString>>,
    /// Grouped rows.
    #[prop(default)]
    pub groups: Prop<Vec<SettingsGroup>>,
    /// Ungrouped rows rendered after the groups.
    #[prop(default)]
    pub rows: Prop<Vec<SettingsRow>>,
    /// Controlled search query; `None` uses the local query.
    pub search: Prop<Option<SharedString>>,
}

/// Events emitted by [`SettingsList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SettingsListEvent {
    /// A row control changed. Switches report `"true"` or `"false"`, segmented
    /// controls report the selected value, and buttons/links report `"press"`.
    #[args(id, value)]
    Change(SharedString, SharedString),
    /// The in-page search query changed.
    #[args(query)]
    SearchChange(SharedString),
}

fn matches_query(text: &str, query: &str) -> bool {
    text.to_lowercase().contains(query)
}

fn row_matches(row: &SettingsRow, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    matches_query(row.label.as_str(), query)
        || row
            .description
            .as_ref()
            .is_some_and(|text| matches_query(text.as_str(), query))
        || row
            .keywords
            .iter()
            .any(|keyword| matches_query(keyword.as_str(), query))
}

fn move_focus(refs: &Rc<RefCell<Vec<ElementRef>>>, index: usize, forward: bool) {
    let refs = refs.borrow();
    let target = if forward {
        index.checked_add(1).and_then(|next| refs.get(next))
    } else {
        index.checked_sub(1).and_then(|prev| refs.get(prev))
    };
    if let Some(target) = target {
        target.focus();
    }
}

/// A settings page primitive: title, purpose, searchable groups and rows.
#[component]
pub fn SettingsList(props: SettingsListProps, cx: Scope<SettingsListEvent>) -> impl IntoElement {
    let own_search = signal(SharedString::default());
    let search_ref = element_ref();
    let search_focused = signal(false);
    let row_refs = Rc::new(RefCell::new(Vec::<ElementRef>::new()));
    let query_now = move || props.search.get().unwrap_or_else(|| own_search.get());
    let clear_search: Rc<dyn Fn()> = Rc::new(move || {
        untracked(|| own_search.set(SharedString::default()));
        cx.emit(SettingsListEvent::SearchChange(SharedString::default()));
    });
    let clear_search_for_keys = clear_search.clone();
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.title)
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "/" && !search_focused.get() {
                search_ref.focus();
            } else if event.key.as_str() == "Escape" && search_focused.get() {
                (clear_search_for_keys)();
            }
        })
        .child(dynamic(move || {
            let mut root = view().flex_col().gap_4();
            let title = props.title.get();
            let purpose = props.purpose.get();
            if title.is_some() || purpose.is_some() {
                let mut header = view().app_class(Some(SharedString::from(HEADER)));
                if let Some(title) = title {
                    header = header.child(text(title).app_class(Some(SharedString::from(TITLE))));
                }
                if let Some(purpose) = purpose {
                    header =
                        header.child(text(purpose).app_class(Some(SharedString::from(PURPOSE))));
                }
                root = root.child(header);
            }
            let query = query_now();
            let needle = query.trim().to_lowercase();
            let clear_for_input = clear_search.clone();
            let mut search = view()
                .app_class(Some(SharedString::from(SEARCH_WRAP)))
                .child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(SEARCH_ICON)))
                        .child(pixel_icon_inline(
                            "search",
                            PixelIconSize::Xs,
                            PixelIconTone::Muted,
                        )),
                )
                .child(
                    nsh_base::input()
                        .element_ref(&search_ref)
                        .value(move || {
                            props
                                .search
                                .get()
                                .unwrap_or_else(|| own_search.get())
                                .to_string()
                        })
                        .placeholder(|| "Search settings...".to_owned())
                        .label(SharedString::from("Search settings"))
                        .app_class(Some(SharedString::from(SEARCH_INPUT)))
                        .on_change(move |value: &str| {
                            let value = SharedString::from(value.to_owned());
                            if props.search.get_untracked().is_none() {
                                untracked(|| own_search.set(value.clone()));
                            }
                            cx.emit(SettingsListEvent::SearchChange(value));
                        })
                        .on_focus(move || untracked(|| search_focused.set(true)))
                        .on_blur(move || untracked(|| search_focused.set(false)))
                        .on_key_press(move |key: &str| {
                            if key == "Escape" {
                                (clear_for_input)();
                            }
                        }),
                );
            if !query.is_empty() {
                let clear_for_button = clear_search.clone();
                search = search.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Clear settings search")
                        .focusable(true)
                        .app_class(Some(SharedString::from(SEARCH_CLEAR)))
                        .on_press(move |_: &()| clear_for_button())
                        .child(pixel_icon_inline(
                            "close",
                            PixelIconSize::Xs,
                            PixelIconTone::Muted,
                        )),
                );
            }
            root = root.child(search);
            let groups = props.groups.get();
            let ungrouped = props.rows.get();
            row_refs.borrow_mut().clear();
            let mut rendered = 0usize;
            let mut body = view().app_class(Some(SharedString::from(GROUPS)));
            for group in groups {
                let rows: Vec<SettingsRow> = group
                    .rows
                    .into_iter()
                    .filter(|row| row_matches(row, &needle))
                    .collect();
                if rows.is_empty() {
                    continue;
                }
                let mut section = view().app_class(Some(SharedString::from(GROUP)));
                if let Some(title) = group.title.filter(|title| !title.trim().is_empty()) {
                    section = section.child(
                        text(format!(":: {title}"))
                            .app_class(Some(SharedString::from(GROUP_TITLE))),
                    );
                }
                let mut rendered_rows = view().app_class(Some(SharedString::from(ROWS)));
                for row in rows {
                    rendered += 1;
                    rendered_rows = rendered_rows.child(row_view(row, cx, &row_refs));
                }
                body = body.child(section.child(rendered_rows));
            }
            let filtered: Vec<SettingsRow> = ungrouped
                .into_iter()
                .filter(|row| row_matches(row, &needle))
                .collect();
            if !filtered.is_empty() {
                let mut rendered_rows = view().app_class(Some(SharedString::from(ROWS)));
                for row in filtered {
                    rendered += 1;
                    rendered_rows = rendered_rows.child(row_view(row, cx, &row_refs));
                }
                body = body.child(
                    view()
                        .app_class(Some(SharedString::from(GROUP)))
                        .child(rendered_rows),
                );
            }
            if rendered == 0 {
                body = body.child(view().app_class(Some(SharedString::from(EMPTY))).child(
                    if needle.is_empty() {
                        SharedString::from("No settings configured")
                    } else {
                        SharedString::from(format!("No settings match \"{}\"", query.trim()))
                    },
                ));
            }
            root = root.child(body);
            Some(root.into_element())
        }))
}

fn row_view(
    row: SettingsRow,
    cx: Scope<SettingsListEvent>,
    refs: &Rc<RefCell<Vec<ElementRef>>>,
) -> AnyElement {
    let id = row.id.clone();
    let disabled = row.disabled;
    let mut root = view()
        .role(AccessibilityRole::Group)
        .label(row.label.clone())
        .app_class(Some(cn([ROW, if disabled { ROW_OFF } else { "" }])));
    let mut left =
        view()
            .app_class(Some(SharedString::from(LEFT)))
            .child(
                text(row.label.clone()).app_class(Some(SharedString::from(if disabled {
                    LABEL_OFF
                } else {
                    LABEL
                }))),
            );
    if let Some(description) = row.description.clone() {
        left = left.child(text(description).app_class(Some(SharedString::from(DESCRIPTION))));
    }
    if let Some(reason) = row.disabled_reason.clone() {
        left = left.child(
            text(format!("[i] Disabled · {reason}")).app_class(Some(SharedString::from(REASON))),
        );
    }
    if row.saving {
        left = left.child(text("[~] Saving...").app_class(Some(SharedString::from(SAVING))));
    }
    if let Some(error) = row.error.clone() {
        left =
            left.child(text(format!("[ERR] {error}")).app_class(Some(SharedString::from(ERROR))));
    }
    root = root.child(left);

    let control = row.control;
    let mut control_row = view().app_class(Some(SharedString::from(CONTROL)));
    match control.kind {
        SettingsControlKind::None => {}
        SettingsControlKind::Switch => {
            let id = id.clone();
            let checked = control.checked;
            let row_ref = element_ref();
            let index = {
                refs.borrow_mut().push(row_ref);
                refs.borrow().len().saturating_sub(1)
            };
            let refs_keys = refs.clone();
            let id_press = id.clone();
            control_row = control_row.child(
                view()
                    .on_key_down(move |event: &KeyEvent| {
                        if event.key.as_str() == "ArrowDown" {
                            move_focus(&refs_keys, index, true);
                        } else if event.key.as_str() == "ArrowUp" {
                            move_focus(&refs_keys, index, false);
                        }
                    })
                    .child(
                        switch()
                            .element_ref(&row_ref)
                            .checked(Some(checked))
                            .label(Some(row.label.clone()))
                            .disabled(disabled)
                            .on_checked_change(move |next: &bool| {
                                cx.emit(SettingsListEvent::Change(
                                    id_press.clone(),
                                    SharedString::from(if *next { "true" } else { "false" }),
                                ));
                            }),
                    ),
            );
            let _ = id;
        }
        SettingsControlKind::Segmented => {
            let row_ref = element_ref();
            let index = {
                refs.borrow_mut().push(row_ref);
                refs.borrow().len().saturating_sub(1)
            };
            let refs_keys = refs.clone();
            let selected = control.value.unwrap_or_default();
            let id_press = id.clone();
            let mut group = toggle_group(vec![])
                .r#type(ToggleGroupType::Single)
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Xs)
                .disabled(disabled)
                .value(Some(vec![selected.clone()]))
                .on_value_change(move |values: &Vec<SharedString>| {
                    if let Some(value) = values.first() {
                        cx.emit(SettingsListEvent::Change(id_press.clone(), value.clone()));
                    }
                });
            for option in control.options {
                group = group.child(toggle_group_item(option.value, option.label));
            }
            control_row = control_row.child(
                view()
                    .on_key_down(move |event: &KeyEvent| {
                        if event.key.as_str() == "ArrowDown" {
                            move_focus(&refs_keys, index, true);
                        } else if event.key.as_str() == "ArrowUp" {
                            move_focus(&refs_keys, index, false);
                        }
                    })
                    .child(group.element_ref(&row_ref)),
            );
        }
        SettingsControlKind::Button => {
            let row_ref = element_ref();
            let index = {
                refs.borrow_mut().push(row_ref);
                refs.borrow().len().saturating_sub(1)
            };
            let refs_keys = refs.clone();
            let id_press = id.clone();
            control_row = control_row.child(
                view()
                    .on_key_down(move |event: &KeyEvent| {
                        if event.key.as_str() == "ArrowDown" {
                            move_focus(&refs_keys, index, true);
                        } else if event.key.as_str() == "ArrowUp" {
                            move_focus(&refs_keys, index, false);
                        }
                    })
                    .child(
                        button()
                            .element_ref(&row_ref)
                            .label(Some(
                                control.label.unwrap_or_else(|| SharedString::from("Open")),
                            ))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .disabled(disabled)
                            .on_press(move || {
                                cx.emit(SettingsListEvent::Change(
                                    id_press.clone(),
                                    SharedString::from("press"),
                                ));
                            }),
                    ),
            );
        }
        SettingsControlKind::Link => {
            let row_ref = element_ref();
            let index = {
                refs.borrow_mut().push(row_ref);
                refs.borrow().len().saturating_sub(1)
            };
            let refs_keys = refs.clone();
            let id_press = id.clone();
            let label = control.label.unwrap_or_else(|| SharedString::from("Open"));
            control_row = control_row.child(
                view()
                    .on_key_down(move |event: &KeyEvent| {
                        if event.key.as_str() == "ArrowDown" {
                            move_focus(&refs_keys, index, true);
                        } else if event.key.as_str() == "ArrowUp" {
                            move_focus(&refs_keys, index, false);
                        }
                    })
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .element_ref(&row_ref)
                            .label(label.clone())
                            .focusable(!disabled)
                            .disabled(disabled)
                            .app_class(Some(SharedString::from(LINK)))
                            .on_press(move |_: &()| {
                                if !disabled {
                                    cx.emit(SettingsListEvent::Change(
                                        id_press.clone(),
                                        SharedString::from("press"),
                                    ));
                                }
                            })
                            .child(text(label))
                            .child(pixel_icon_inline(
                                "arrow-up-right",
                                PixelIconSize::Xs,
                                PixelIconTone::Inherit,
                            )),
                    ),
            );
        }
        SettingsControlKind::Value => {
            if let Some(value) = control.value {
                control_row =
                    control_row.child(text(value).app_class(Some(SharedString::from(VALUE))));
            }
        }
    }
    root.child(control_row).into_element()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SettingsList>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_matches_name_description_and_keywords() {
        let row = SettingsRow::new("theme", "Appearance")
            .description("Color and contrast")
            .keywords(vec![SharedString::from("dark")]);
        assert!(row_matches(&row, "appear"));
        assert!(row_matches(&row, "contrast"));
        assert!(row_matches(&row, "dark"));
        assert!(!row_matches(&row, "notifications"));
        assert!(row_matches(&row, ""));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            HEADER,
            TITLE,
            PURPOSE,
            SEARCH_WRAP,
            SEARCH_ICON,
            SEARCH_INPUT,
            SEARCH_CLEAR,
            GROUPS,
            GROUP,
            GROUP_TITLE,
            ROWS,
            ROW,
            ROW_OFF,
            LEFT,
            LABEL,
            LABEL_OFF,
            DESCRIPTION,
            REASON,
            ERROR,
            SAVING,
            CONTROL,
            VALUE,
            LINK,
            EMPTY,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
