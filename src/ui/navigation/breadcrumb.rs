//! ASCII breadcrumb navigation.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex";
const LIST: &str = "flex flex-row flex-wrap items-center gap-2 font-mono text-xs";
const ITEM: &str = "inline-flex items-center gap-2";
const LINK: &str = "cursor-pointer font-mono text-xs text-muted-foreground \
    hover:text-foreground hover:underline focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const PAGE: &str = "font-mono text-xs font-bold text-foreground";
const SEPARATOR: &str = "font-mono text-xs text-muted-foreground";
const ELLIPSIS: &str = "font-mono text-xs text-muted-foreground";
const LINK_UNREACHABLE: &str = "cursor-pointer font-mono text-xs text-destructive \
    hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const SEGMENT_BUTTON: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-xs \
    text-muted-foreground hover:text-foreground hover:underline \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ELLIPSIS_BUTTON: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-xs \
    text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const COPY_BUTTON: &str = "inline-flex cursor-pointer flex-row items-center gap-1 border-0 \
    bg-transparent p-0 font-mono text-[11px] text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const COPIED: &str = "font-mono text-[11px] font-bold text-primary";
const UNREACHABLE_MARK: &str = "font-mono text-[11px] font-bold text-destructive";
const PATH_BAD: &str = "font-mono text-xs font-bold text-destructive";

/// Props shared by breadcrumb containers.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPartProps {
    /// Nested content.
    pub children: Prop<Children>,
}

/// Props for [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// A path to render as an automatic trail with middle truncation.
    pub path: Prop<Option<SharedString>>,
    /// Shows the copy control next to the last segment.
    #[prop(default)]
    pub copyable: Prop<bool>,
    /// Segments kept before middle truncation; the default keeps the first
    /// segment, an ellipsis and the last two.
    #[prop(default = 4)]
    pub max_segments: Prop<u32>,
    /// Spoken label of the copy control.
    pub copy_label: Prop<Option<SharedString>>,
    /// Feedback shown briefly after copy.
    pub copied_label: Prop<Option<SharedString>>,
    /// A segment or full prefix that cannot be opened.
    pub unreachable: Prop<Option<SharedString>>,
    /// The reason shown for an unreachable segment.
    pub unreachable_reason: Prop<Option<SharedString>>,
    /// Custom trail parts when `path` is not set.
    pub children: Prop<Children>,
}

/// Events emitted by [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbEvent {
    /// An ancestor segment was chosen.
    #[args(path)]
    Navigate(SharedString),
    /// The full path was copied.
    #[args(path)]
    Copy(SharedString),
}

fn path_segments(path: &str) -> (bool, Vec<&str>) {
    let leading = path.starts_with('/');
    let segments = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    (leading, segments)
}

fn segment_prefix(leading: bool, segments: &[&str], index: usize) -> String {
    let joined = segments[..=index].join("/");
    if leading {
        format!("/{joined}")
    } else {
        joined
    }
}

/// A navigation landmark.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, cx: Scope<BreadcrumbEvent>) -> impl IntoElement {
    let copied = signal(false);
    let expanded = signal(false);
    let copy_seq = signal(0u64);
    let last_path = stored(props.path.get_untracked().unwrap_or_default());
    effect(move || {
        let next = props.path.get().unwrap_or_default();
        if last_path.replace(next.clone()) != next {
            untracked(|| {
                copied.set(false);
                expanded.set(false);
                copy_seq.update(|value| *value = value.wrapping_add(1));
            });
        }
    });
    let path_present = computed(move || props.path.get().is_some());
    let path_unreachable = props.unreachable;
    let unreachable_reason = props.unreachable_reason;
    let copyable = props.copyable;
    let max_segments = props.max_segments;
    let copy_label = props.copy_label;
    let copied_label = props.copied_label;
    view()
        .role(AccessibilityRole::Navigation)
        .label("Breadcrumb")
        .app_class(Some(SharedString::from(ROOT)))
        .child(when(move || !path_present.get(), move || props.children))
        .child(when(
            move || path_present.get(),
            move || {
                let Some(path) = props.path.get() else {
                    return view().into_element();
                };
                let (leading, segments) = path_segments(path.as_str());
                let max = max_segments.get().max(4) as usize;
                let truncated = segments.len() > max;
                let show_all = expanded.get() || !truncated;
                let visible: Vec<(usize, bool)> = if show_all {
                    segments
                        .iter()
                        .enumerate()
                        .map(|(index, _)| (index, false))
                        .collect()
                } else {
                    let head = max.saturating_sub(3).max(1);
                    let tail_start = segments.len().saturating_sub(2);
                    let mut visible = Vec::new();
                    for index in 0..head.min(tail_start) {
                        visible.push((index, false));
                    }
                    visible.push((usize::MAX, true));
                    for index in tail_start..segments.len() {
                        visible.push((index, false));
                    }
                    visible
                };
                let mut row = view().app_class(Some(SharedString::from(LIST)));
                if truncated {
                    row = row.tooltip(nsh_base::tooltip().child(text(path.clone())));
                }
                for (slot, (index, ellipsis)) in visible.into_iter().enumerate() {
                    if slot > 0 {
                        row = row.child(
                            view()
                                .accessibility_elements_hidden(true)
                                .app_class(Some(SharedString::from(SEPARATOR)))
                                .child(text("/")),
                        );
                    }
                    if ellipsis {
                        let expand = expanded;
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label("Show full path")
                                .focusable(true)
                                .app_class(Some(SharedString::from(ELLIPSIS_BUTTON)))
                                .on_press(move |_: &()| untracked(|| expand.set(true)))
                                .child(text("…")),
                        );
                        continue;
                    }
                    let prefix = segment_prefix(leading, &segments, index);
                    let segment = segments[index];
                    let bad = path_unreachable
                        .get()
                        .is_some_and(|value| value.as_str() == segment || value.as_str() == prefix);
                    let is_last = index + 1 == segments.len();
                    let reason = unreachable_reason.get();
                    let segment_label = if is_last {
                        SharedString::from(segment.to_owned())
                    } else {
                        SharedString::from(format!("Open {prefix}"))
                    };
                    if is_last {
                        row = row.child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(if bad {
                                    text(format!("[!] {segment}"))
                                        .app_class(Some(SharedString::from(PATH_BAD)))
                                        .into_element()
                                } else {
                                    text(SharedString::from(segment.to_owned()))
                                        .app_class(Some(SharedString::from(PAGE)))
                                        .into_element()
                                })
                                .child(dynamic(move || {
                                    if !bad {
                                        return None;
                                    }
                                    reason.clone().map(|reason| {
                                        text(format!("· {reason}"))
                                            .app_class(Some(SharedString::from(UNREACHABLE_MARK)))
                                            .into_element()
                                    })
                                })),
                        );
                        if copyable.get() {
                            let full = path.clone();
                            row = row.child(dynamic(move || {
                                if copied.get() {
                                    let label = copied_label
                                        .get()
                                        .unwrap_or_else(|| SharedString::from("[OK] Copied"));
                                    return Some(
                                        text(label)
                                            .app_class(Some(SharedString::from(COPIED)))
                                            .into_element(),
                                    );
                                }
                                let label = copy_label
                                    .get()
                                    .unwrap_or_else(|| SharedString::from("Copy path"));
                                let emit = full.clone();
                                Some(
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .label(label.clone())
                                        .focusable(true)
                                        .app_class(Some(SharedString::from(COPY_BUTTON)))
                                        .on_press(move |_: &()| {
                                            cx.emit(BreadcrumbEvent::Copy(emit.clone()));
                                            let seq = copy_seq.get_untracked().wrapping_add(1);
                                            untracked(|| {
                                                copy_seq.set(seq);
                                                copied.set(true);
                                            });
                                            set_timeout(Duration::from_millis(1500), move || {
                                                if copy_seq.get_untracked() == seq {
                                                    untracked(|| copied.set(false));
                                                }
                                            });
                                        })
                                        .child(if Dialect::current().has_pixel() {
                                            pixel_icon_inline(
                                                "copy",
                                                PixelIconSize::Xs,
                                                PixelIconTone::Muted,
                                            )
                                        } else {
                                            text("Copy").into_element()
                                        })
                                        .into_element(),
                                )
                            }));
                        }
                    } else {
                        let emit = SharedString::from(prefix);
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Link)
                                .label(segment_label)
                                .focusable(!bad)
                                .app_class(Some(SharedString::from(if bad {
                                    LINK_UNREACHABLE
                                } else {
                                    SEGMENT_BUTTON
                                })))
                                .on_press(move |_: &()| {
                                    if !bad {
                                        cx.emit(BreadcrumbEvent::Navigate(emit.clone()));
                                    }
                                })
                                .child(if bad {
                                    text(format!("[!] {segment}"))
                                } else {
                                    text(SharedString::from(segment.to_owned()))
                                }),
                        );
                    }
                }
                row.into_element()
            },
        ))
}

/// The ordered trail.
#[component]
pub fn BreadcrumbList(props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .app_class(Some(SharedString::from(LIST)))
        .child(props.children)
}

/// One trail item.
#[component]
pub fn BreadcrumbItem(props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ITEM)))
        .child(props.children)
}

/// Props for [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbLinkProps {
    /// Visible and spoken label.
    pub label: Prop<Option<SharedString>>,
    /// Destination.
    pub href: Prop<Option<SharedString>>,
    /// Marks the destination unreachable.
    #[prop(default)]
    pub unreachable: Prop<bool>,
    /// Why the destination cannot be opened.
    pub unreachable_reason: Prop<Option<SharedString>>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// Events emitted by [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbLinkEvent {
    /// The link was pressed.
    Press,
}

/// A clickable ancestor.
#[component]
pub fn BreadcrumbLink(
    props: BreadcrumbLinkProps,
    cx: Scope<BreadcrumbLinkEvent>,
) -> impl IntoElement {
    let label = props.label;
    let unreachable = props.unreachable;
    let reason = props.unreachable_reason;
    nsh_base::link()
        .href(props.href)
        .accessibility_label(move || label.get())
        .app_class(move || {
            Some(SharedString::from(if unreachable.get() {
                LINK_UNREACHABLE
            } else {
                LINK
            }))
        })
        .on_press(move || {
            if !unreachable.get_untracked() {
                cx.emit(BreadcrumbLinkEvent::Press)
            }
        })
        .child(dynamic(move || {
            label.get().map(|label| {
                if unreachable.get() {
                    text(format!("[!] {label}")).into_element()
                } else {
                    text(label).into_element()
                }
            })
        }))
        .child(dynamic(move || {
            (unreachable.get() && reason.get().is_some()).then(|| {
                let reason = reason.get().unwrap_or_default();
                text(format!("· {reason}")).app_class(Some(SharedString::from(UNREACHABLE_MARK)))
            })
        }))
        .child(props.children)
}

/// Props for [`BreadcrumbPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPageProps {
    /// Current page label.
    pub label: Prop<Option<SharedString>>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// The current page at the end of the trail.
#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .role(AccessibilityRole::Text)
        .label(move || label.get().unwrap_or_default())
        .app_class(Some(SharedString::from(PAGE)))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

/// Props for [`BreadcrumbSeparator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbSeparatorProps {
    /// ASCII separator; `/` by default.
    pub symbol: Prop<Option<SharedString>>,
}

/// A decorative separator between trail items.
#[component]
pub fn BreadcrumbSeparator(
    props: BreadcrumbSeparatorProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(SEPARATOR)))
        .child(dynamic(move || {
            Some(match props.symbol.get() {
                Some(sym) => text(sym).into_element(),
                None => pixel_icon_inline("chevron-right", PixelIconSize::Xs, PixelIconTone::Muted),
            })
        }))
}

impl BreadcrumbSeparatorElement {
    /// `.symbol("::")`.
    pub fn with_symbol(self, symbol: impl Into<SharedString>) -> Self {
        self.symbol(Some(symbol.into()))
    }
}

/// A collapsed middle segment in a long breadcrumb trail.
#[component]
pub fn BreadcrumbEllipsis(_props: BreadcrumbPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(true)
        .app_class(Some(SharedString::from(ELLIPSIS)))
        .child(pixel_icon_inline(
            "more-horizontal",
            PixelIconSize::Sm,
            PixelIconTone::Muted,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            LIST,
            ITEM,
            LINK,
            PAGE,
            SEPARATOR,
            ELLIPSIS,
            LINK_UNREACHABLE,
            SEGMENT_BUTTON,
            ELLIPSIS_BUTTON,
            COPY_BUTTON,
            COPIED,
            UNREACHABLE_MARK,
            PATH_BAD,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
