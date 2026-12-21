//! A session filter bar with scope segments, status chips, query and clear.

use std::rc::Rc;

use nsh_core::prelude::*;

use crate::ui::actions::{ToggleGroupType, toggle_group, toggle_group_item};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2 border-b border-border \
    bg-background px-3 py-2 font-mono text-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const LABEL: &str = "shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const SEARCH_WRAP: &str = "relative flex min-w-[180px] flex-1 flex-row items-center";
const SEARCH_ICON: &str = "pointer-events-none absolute left-2 z-10 flex items-center";
const INPUT: &str = "h-8 w-full min-w-0 border border-input bg-card px-2 pl-7 font-mono \
    text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const COUNT_BADGE: &str = "inline-flex h-5 min-w-5 items-center justify-center border \
    border-border bg-card px-1 font-mono text-[11px] font-bold tabular-nums \
    text-muted-foreground";
const EMPTY: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-1 py-1 \
    font-mono text-[11px] text-muted-foreground";

/// One value/label pair for filter segments.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FilterOption {
    /// Value emitted in change events.
    pub value: SharedString,
    /// Visible label.
    pub label: SharedString,
}

impl FilterOption {
    /// A new option.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Available scopes and status options.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FilterBarOptions {
    /// Scope segments.
    #[prop(default)]
    pub scopes: Vec<FilterOption>,
    /// Status filters.
    #[prop(default)]
    pub statuses: Vec<FilterOption>,
}

/// Copy overrides for a [`FilterBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct FilterBarLabels {
    /// Search placeholder.
    #[prop(skip_none)]
    pub placeholder: Option<SharedString>,
    /// Clear action label.
    #[prop(skip_none)]
    pub clear: Option<SharedString>,
    /// Text shown when the result list is empty.
    #[prop(skip_none)]
    pub empty: Option<SharedString>,
    /// Optional scope label.
    #[prop(skip_none)]
    pub scope: Option<SharedString>,
    /// Optional status label.
    #[prop(skip_none)]
    pub status: Option<SharedString>,
}

/// Props for [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterBarProps {
    /// Controlled scope.
    pub scope: Prop<Option<SharedString>>,
    /// Controlled selected statuses.
    pub status: Prop<Option<Vec<SharedString>>>,
    /// Controlled query.
    pub query: Prop<Option<SharedString>>,
    /// Available scopes and statuses.
    #[prop(default)]
    pub options: Prop<FilterBarOptions>,
    /// Copy overrides.
    #[prop(default)]
    pub labels: Prop<FilterBarLabels>,
    /// Whether the filtered result set is empty.
    #[prop(default)]
    pub empty: Prop<bool>,
}

/// Events emitted by [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterBarEvent {
    /// Scope, status or query changed.
    #[args(scope, status, query)]
    Change(SharedString, Vec<SharedString>, SharedString),
    /// All filters were cleared.
    Clear,
}

fn scope_options(options: &FilterBarOptions) -> Vec<FilterOption> {
    if options.scopes.is_empty() {
        vec![
            FilterOption::new("current", "Current project"),
            FilterOption::new("all", "All projects"),
            FilterOption::new("archived", "Archived"),
        ]
    } else {
        options.scopes.clone()
    }
}

fn status_options(options: &FilterBarOptions) -> Vec<FilterOption> {
    if options.statuses.is_empty() {
        vec![
            FilterOption::new("running", "Running"),
            FilterOption::new("failed", "Failed"),
            FilterOption::new("unread", "Unread"),
        ]
    } else {
        options.statuses.clone()
    }
}

/// A compact filter bar with `/` focus, Esc clear and immediate callbacks.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    let own_scope = signal(None::<SharedString>);
    let own_status = signal(Vec::<SharedString>::new());
    let own_query = signal(None::<SharedString>);
    let search_ref = element_ref();
    let search_focused = signal(false);
    let current_scope = move || {
        props
            .scope
            .get()
            .or_else(|| own_scope.get())
            .unwrap_or_else(|| {
                scope_options(&props.options.get_untracked())
                    .first()
                    .map(|option| option.value.clone())
                    .unwrap_or_else(|| SharedString::from("current"))
            })
    };
    let current_status = move || props.status.get().unwrap_or_else(|| own_status.get());
    let current_query = move || {
        props
            .query
            .get()
            .or_else(|| own_query.get())
            .unwrap_or_default()
    };
    let clear = Rc::new(move || {
        let default_scope = scope_options(&props.options.get_untracked())
            .first()
            .map(|option| option.value.clone())
            .unwrap_or_else(|| SharedString::from("current"));
        untracked(|| {
            own_scope.set(None);
            own_status.set(Vec::new());
            own_query.set(None);
        });
        cx.emit(FilterBarEvent::Clear);
        cx.emit(FilterBarEvent::Change(
            default_scope,
            Vec::new(),
            SharedString::from(""),
        ));
    });
    let clear_for_keys = clear.clone();
    view()
        .role(AccessibilityRole::Group)
        .label("Session filters")
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "/" && !search_focused.get() {
                search_ref.focus();
            } else if event.key.as_str() == "Escape" {
                clear_for_keys();
            }
        })
        .child(dynamic(move || {
            let options = props.options.get();
            let labels = props.labels.get();
            let scopes = scope_options(&options);
            let statuses = status_options(&options);
            let scope = current_scope();
            let selected_status = current_status();
            let query = current_query();
            let placeholder = labels
                .placeholder
                .unwrap_or_else(|| SharedString::from("Filter: title, content, model..."));
            let clear_label = labels.clear.unwrap_or_else(|| SharedString::from("Clear"));
            let empty_label = labels
                .empty
                .unwrap_or_else(|| SharedString::from("No matching sessions"));
            let default_scope = scopes
                .first()
                .map(|option| option.value.clone())
                .unwrap_or_else(|| SharedString::from("current"));
            let active_count = usize::from(scope != default_scope)
                + usize::from(!selected_status.is_empty())
                + usize::from(!query.trim().is_empty());
            let mut controls = view().app_class(Some(SharedString::from(ROW)));
            if let Some(label) = labels.scope {
                controls = controls.child(text(label).app_class(Some(SharedString::from(LABEL))));
            }
            let status_for_scope = selected_status.clone();
            let query_for_scope = query.clone();
            let mut scope_group = toggle_group(vec![])
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Xs)
                .value(Some(vec![scope.clone()]))
                .on_value_change(move |values: &Vec<SharedString>| {
                    if let Some(next) = values.first() {
                        untracked(|| own_scope.set(Some(next.clone())));
                        cx.emit(FilterBarEvent::Change(
                            next.clone(),
                            status_for_scope.clone(),
                            query_for_scope.clone(),
                        ));
                    }
                });
            for option in scopes {
                scope_group = scope_group.child(toggle_group_item(option.value, option.label));
            }
            controls = controls.child(scope_group);
            if let Some(label) = labels.status {
                controls = controls.child(text(label).app_class(Some(SharedString::from(LABEL))));
            }
            let scope_for_status = scope.clone();
            let query_for_status = query.clone();
            let mut status_group = toggle_group(vec![])
                .r#type(ToggleGroupType::Multiple)
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Xs)
                .value(Some(selected_status.clone()))
                .on_value_change(move |values: &Vec<SharedString>| {
                    untracked(|| own_status.set(values.clone()));
                    cx.emit(FilterBarEvent::Change(
                        scope_for_status.clone(),
                        values.clone(),
                        query_for_status.clone(),
                    ));
                });
            for option in statuses {
                status_group = status_group.child(toggle_group_item(option.value, option.label));
            }
            controls = controls.child(status_group);
            let scope_for_query = scope.clone();
            let status_for_query = selected_status.clone();
            let query_placeholder = placeholder.clone();
            let clear_for_input = clear.clone();
            let search = view()
                .app_class(Some(SharedString::from(SEARCH_WRAP)))
                .child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(SEARCH_ICON)))
                        .child(if Dialect::current().has_pixel() {
                            pixel_icon_inline("search", PixelIconSize::Xs, PixelIconTone::Muted)
                        } else {
                            text("/").into_element()
                        }),
                )
                .child(
                    nsh_base::input()
                        .element_ref(&search_ref)
                        .value(move || {
                            props
                                .query
                                .get()
                                .or_else(|| own_query.get())
                                .unwrap_or_default()
                                .to_string()
                        })
                        .placeholder(move || query_placeholder.to_string())
                        .label(SharedString::from("Filter sessions"))
                        .app_class(Some(SharedString::from(INPUT)))
                        .on_change(move |value: &str| {
                            let value = SharedString::from(value.to_owned());
                            if props.query.get_untracked().is_none() {
                                untracked(|| own_query.set(Some(value.clone())));
                            }
                            cx.emit(FilterBarEvent::Change(
                                scope_for_query.clone(),
                                status_for_query.clone(),
                                value,
                            ));
                        })
                        .on_focus(move || untracked(|| search_focused.set(true)))
                        .on_blur(move || untracked(|| search_focused.set(false)))
                        .on_key_press(move |key: &str| {
                            if key == "Escape" {
                                (clear_for_input)();
                            }
                        }),
                );
            controls = controls.child(search);
            if active_count > 0 {
                let clear_for_button = clear.clone();
                controls = controls
                    .child(
                        text(format!("{active_count}"))
                            .app_class(Some(SharedString::from(COUNT_BADGE))),
                    )
                    .child(
                        button()
                            .label(Some(clear_label.clone()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_press(move || clear_for_button()),
                    );
            }
            let mut root = view().flex_col().gap_2().child(controls);
            if props.empty.get() {
                let clear_label = clear_label.clone();
                let clear_for_empty = clear.clone();
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(EMPTY)))
                        .child(text(empty_label))
                        .child(
                            button()
                                .label(Some(clear_label))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(move || clear_for_empty()),
                        ),
                );
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<FilterBar>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn default_options_cover_scopes_and_statuses() {
        let options = FilterBarOptions::default();
        assert_eq!(scope_options(&options).len(), 3);
        assert_eq!(status_options(&options).len(), 3);
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROW,
            LABEL,
            SEARCH_WRAP,
            SEARCH_ICON,
            INPUT,
            COUNT_BADGE,
            EMPTY,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
