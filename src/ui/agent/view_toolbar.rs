//! A transcript view toolbar with search, filters, show-all and export.

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::{Checked, LiveRegion};

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col gap-1 bg-background px-3 py-2 \
    font-mono text-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-1.5";
const SEARCH_WRAP: &str = "relative flex min-w-[170px] flex-1 flex-row items-center";
const SEARCH_ICON: &str = "pointer-events-none absolute left-2 z-10 flex items-center";
const INPUT: &str = "h-8 w-full min-w-0 border border-input bg-card px-2 pl-7 font-mono \
    text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const COUNT: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const COUNT_EMPTY: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-destructive";
const ACTION: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center gap-1.5 \
    border border-border bg-card px-2 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:border-border \
    disabled:bg-muted disabled:text-muted-foreground";
const ACTION_ON: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center gap-1.5 \
    border border-foreground bg-foreground px-2 font-mono text-[11px] font-bold \
    text-background hover:border-primary hover:bg-primary hover:text-primary-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const FILTER_TRIGGER: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center gap-1.5 \
    border border-border bg-card px-2 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const MENU_POPUP: &str = "border border-border bg-popover font-mono text-popover-foreground";
const MENU_ITEM: &str = "flex w-full cursor-default flex-row items-center gap-2 px-2 py-1.5 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground";
const ACTIONS: &str = "ml-auto flex shrink-0 flex-row items-center gap-1.5";
const HIDE_WIDE: &str = "hidden sm:flex";
const SHOW_ALWAYS: &str = "flex";

/// One filter choice in a [`ViewToolbar`] menu.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ViewFilter {
    /// Stable filter id; empty means no filter.
    pub id: SharedString,
    /// Visible menu label.
    pub label: SharedString,
}

impl ViewFilter {
    /// A new filter choice.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Props for [`ViewToolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ViewToolbarProps {
    /// Controlled search query.
    pub query: Prop<Option<SharedString>>,
    /// Filter choices.
    #[prop(default)]
    pub filters: Prop<Vec<ViewFilter>>,
    /// Active filter id; empty means all.
    pub active_filter: Prop<Option<SharedString>>,
    /// Controlled show-all state.
    pub show_all: Prop<Option<bool>>,
    /// Match count for the current query, when searching.
    pub match_count: Prop<Option<u32>>,
    /// One-based current match index.
    pub current_index: Prop<Option<u32>>,
    /// Extra controls at the right edge.
    pub actions: Prop<Option<Slot>>,
}

/// Events emitted by [`ViewToolbar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ViewToolbarEvent {
    /// Search text changed; empty means the search is closed.
    #[args(query)]
    QueryChange(SharedString),
    /// The filter menu changed; none means all.
    #[args(filter)]
    FilterChange(Option<SharedString>),
    /// Show-all was toggled.
    #[args(show_all)]
    ShowAllChange(bool),
    /// Export was requested.
    Export,
}

fn label_wrapper() -> &'static str {
    if Dialect::current().has_pixel() {
        HIDE_WIDE
    } else {
        SHOW_ALWAYS
    }
}

/// A single-line transcript toolbar; Show all never alters the transcript data.
#[component]
pub fn ViewToolbar(props: ViewToolbarProps, cx: Scope<ViewToolbarEvent>) -> impl IntoElement {
    let own_query = signal(None::<SharedString>);
    let own_show_all = signal(None::<bool>);
    let search_ref = element_ref();
    let search_focused = signal(false);
    let exporting = signal(false);
    effect(move || {
        if exporting.get() {
            let task = set_timeout(Duration::from_millis(1200), move || {
                untracked(|| exporting.set(false));
            });
            cleanup(move || task.cancel());
        }
    });
    let current_query = move || {
        props
            .query
            .get()
            .or_else(|| own_query.get())
            .unwrap_or_default()
    };
    let current_show_all = move || {
        props
            .show_all
            .get()
            .or_else(|| own_show_all.get())
            .unwrap_or(false)
    };
    let clear_query = move || {
        untracked(|| own_query.set(Some(SharedString::default())));
        cx.emit(ViewToolbarEvent::QueryChange(SharedString::default()));
    };
    view()
        .role(AccessibilityRole::Toolbar)
        .label("Transcript view toolbar")
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "/" && !search_focused.get() {
                search_ref.focus();
            } else if event.key.as_str() == "Escape" && !search_focused.get() {
                clear_query();
            }
        })
        .child(dynamic(move || {
            let query = current_query();
            let show_all = current_show_all();
            let active_filter = props.active_filter.get();
            let filters = props.filters.get();
            let active_label = active_filter
                .as_ref()
                .and_then(|id| filters.iter().find(|filter| &filter.id == id))
                .map(|filter| filter.label.clone())
                .unwrap_or_else(|| SharedString::from("Filter"));
            let mut row = view().app_class(Some(SharedString::from(ROW)));
            let search_placeholder = SharedString::from("Find in transcript...");
            row = row.child(
                view()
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
                            .placeholder({
                                let placeholder = search_placeholder.clone();
                                move || placeholder.to_string()
                            })
                            .label(SharedString::from("Find in transcript"))
                            .app_class(Some(SharedString::from(INPUT)))
                            .on_change(move |value: &str| {
                                let value = SharedString::from(value.to_owned());
                                if props.query.get_untracked().is_none() {
                                    untracked(|| own_query.set(Some(value.clone())));
                                }
                                cx.emit(ViewToolbarEvent::QueryChange(value));
                            })
                            .on_key_press(move |key: &str| {
                                if key == "Escape" {
                                    clear_query();
                                }
                            })
                            .on_focus(move || untracked(|| search_focused.set(true)))
                            .on_blur(move || untracked(|| search_focused.set(false))),
                    ),
            );
            if let Some(count) = props.match_count.get() {
                let empty = count == 0;
                let current = if empty {
                    0
                } else {
                    props.current_index.get().unwrap_or(1).clamp(1, count)
                };
                row = row.child(
                    text(format!("{current}/{count}"))
                        .accessibility_live_region(|| LiveRegion::Polite)
                        .label(format!("Match {current} of {count}"))
                        .app_class(Some(SharedString::from(if empty {
                            COUNT_EMPTY
                        } else {
                            COUNT
                        }))),
                );
            }
            let active_filter_for_all = active_filter.clone();
            let mut menu = nsh_base::menu()
                .popup_class(Some(SharedString::from(MENU_POPUP)))
                .trigger(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Filter: {active_label}"))
                        .app_class(Some(SharedString::from(FILTER_TRIGGER)))
                        .child(pixel_icon_inline(
                            "filter",
                            PixelIconSize::Xs,
                            PixelIconTone::Muted,
                        ))
                        .child(
                            view()
                                .app_class(Some(SharedString::from(label_wrapper())))
                                .child(text(active_label)),
                        )
                        .child(pixel_icon_inline(
                            "chevron-down",
                            PixelIconSize::Xs,
                            PixelIconTone::Muted,
                        )),
                );
            let select_none = cx;
            menu = menu.child(
                nsh_base::menu_item()
                    .app_class(Some(SharedString::from(MENU_ITEM)))
                    .on_select(move || select_none.emit(ViewToolbarEvent::FilterChange(None)))
                    .child(text(format!(
                        "{}All",
                        if active_filter_for_all.is_none() {
                            "[✓] "
                        } else {
                            ""
                        }
                    ))),
            );
            for filter in filters {
                let selected = active_filter
                    .as_ref()
                    .is_some_and(|active| active == &filter.id);
                let id = filter.id.clone();
                menu = menu.child(
                    nsh_base::menu_item()
                        .app_class(Some(SharedString::from(MENU_ITEM)))
                        .on_select(move || {
                            cx.emit(ViewToolbarEvent::FilterChange(Some(id.clone())))
                        })
                        .child(text(format!(
                            "{}{}",
                            if selected { "[✓] " } else { "" },
                            filter.label
                        ))),
                );
            }
            row = row.child(menu);
            row = row.child(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Show all collapsed blocks")
                    .focusable(true)
                    .accessibility_state(move || AccessibilityState {
                        pressed: Some(if current_show_all() {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(if show_all {
                        ACTION_ON
                    } else {
                        ACTION
                    })))
                    .on_press(move |_: &()| {
                        let next = !current_show_all();
                        if props.show_all.get_untracked().is_none() {
                            untracked(|| own_show_all.set(Some(next)));
                        }
                        cx.emit(ViewToolbarEvent::ShowAllChange(next));
                    })
                    .child(pixel_icon_inline(
                        "chevrons-vertical",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ))
                    .child(
                        view()
                            .app_class(Some(SharedString::from(label_wrapper())))
                            .child(text("Show all")),
                    ),
            );
            let is_exporting = exporting.get();
            row = row.child(
                view()
                    .role(AccessibilityRole::Button)
                    .label(if is_exporting { "Exporting" } else { "Export" })
                    .disabled(is_exporting)
                    .focusable(!is_exporting)
                    .accessibility_state(move || AccessibilityState {
                        busy: exporting.get(),
                        disabled: exporting.get(),
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(ACTION)))
                    .on_press(move |_: &()| {
                        if !untracked(|| exporting.get()) {
                            untracked(|| exporting.set(true));
                            cx.emit(ViewToolbarEvent::Export);
                        }
                    })
                    .child(pixel_icon_inline(
                        "download",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ))
                    .child(
                        view()
                            .app_class(Some(SharedString::from(label_wrapper())))
                            .child(text(if is_exporting {
                                "Exporting..."
                            } else {
                                "Export"
                            })),
                    ),
            );
            if props.actions.get().is_some() {
                row = row.child(
                    view()
                        .app_class(Some(SharedString::from(ACTIONS)))
                        .child(props.actions.place(|slot| slot)),
                );
            }
            Some(row.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ViewToolbar>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROW,
            SEARCH_WRAP,
            SEARCH_ICON,
            INPUT,
            COUNT,
            COUNT_EMPTY,
            ACTION,
            ACTION_ON,
            FILTER_TRIGGER,
            MENU_POPUP,
            MENU_ITEM,
            ACTIONS,
            HIDE_WIDE,
            SHOW_ALWAYS,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
