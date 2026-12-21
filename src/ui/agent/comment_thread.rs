//! An anchored inline comment thread with resolve, reopen and quote actions.

use nsh_core::prelude::*;

use crate::cn::cn;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2 border-l-2 py-1 pl-3 \
    font-mono text-foreground";
const PENDING_EDGE: &str = "border-l-primary";
const RESOLVED_EDGE: &str = "border-l-border";
const ANCHOR_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const ANCHOR: &str = "font-mono text-[11px] font-bold text-foreground";
const EXCERPT: &str = "min-w-0 flex-1 truncate font-mono text-[11px] text-muted-foreground";
const COMMENT: &str = "flex min-w-0 flex-col gap-1";
const COMMENT_HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const AUTHOR: &str = "font-mono text-[13px] font-bold text-foreground";
const TIME: &str = "font-mono text-[11px] tabular-nums text-muted-foreground";
const PENDING: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const RESOLVED: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const DRIFT: &str = "font-mono text-[11px] text-accent-foreground";
const BODY: &str = "font-mono text-[13px] leading-relaxed text-foreground";
const ACTIONS: &str = "flex flex-row flex-wrap items-center gap-2";
const ACTION: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border-0 bg-transparent px-1 font-mono text-[11px] font-bold text-muted-foreground \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const INPUT_ROW: &str = "flex min-w-0 flex-row items-center gap-2 border-b border-border py-1";
const PLUS: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const INPUT: &str = "h-8 min-w-0 flex-1 border-0 bg-transparent px-1 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:ring-2 focus-visible:ring-ring";
const READONLY: &str = "font-mono text-[11px] text-muted-foreground";

/// One comment anchored to a line or file range.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct CommentItem {
    /// Stable comment identifier.
    pub id: SharedString,
    /// Comment author.
    pub author: SharedString,
    /// Timestamp or relative time.
    pub time: SharedString,
    /// Comment body.
    pub body: SharedString,
    /// Resolved comments collapse to a single line.
    #[prop(default)]
    pub resolved: bool,
    /// The anchor moved after edits.
    #[prop(default)]
    pub drifted: bool,
    /// Optional per-comment anchor override.
    #[prop(skip_none)]
    pub anchor: Option<SharedString>,
    /// Optional excerpt quoted into the composer.
    #[prop(skip_none)]
    pub excerpt: Option<SharedString>,
}

impl CommentItem {
    /// A new unresolved comment.
    pub fn new(
        id: impl Into<SharedString>,
        author: impl Into<SharedString>,
        time: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            author: author.into(),
            time: time.into(),
            body: body.into(),
            resolved: false,
            drifted: false,
            anchor: None,
            excerpt: None,
        }
    }
}

/// Props for [`CommentThread`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommentThreadProps {
    /// Comments in display order.
    #[prop(default)]
    pub comments: Prop<Vec<CommentItem>>,
    /// Controlled draft comment.
    pub draft_value: Prop<Option<SharedString>>,
    /// The line or file:line this thread is anchored to.
    pub anchor: Prop<Option<SharedString>>,
    /// The quoted code excerpt for this anchor.
    pub excerpt: Prop<Option<SharedString>>,
    /// Hides the add-comment row for read-only threads.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Spoken thread name.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`CommentThread`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommentThreadEvent {
    /// A new comment was submitted; it was not sent to any model automatically.
    #[args(value)]
    Submit(SharedString),
    /// A comment was resolved.
    #[args(id)]
    Resolve(SharedString),
    /// A resolved comment was reopened.
    #[args(id)]
    Reopen(SharedString),
    /// Quote this anchor and excerpt into the composer.
    #[args(anchor, excerpt)]
    Quote(SharedString, SharedString),
    /// The draft text changed.
    #[args(value)]
    DraftChange(SharedString),
}

fn excerpt_from_comment(comment: &CommentItem, fallback: Option<&SharedString>) -> SharedString {
    if let Some(excerpt) = comment.excerpt.as_ref() {
        return excerpt.clone();
    }
    if let Some(excerpt) = fallback {
        return excerpt.clone();
    }
    let first_line = comment.body.lines().next().unwrap_or("");
    SharedString::from(first_line.chars().take(80).collect::<String>())
}

/// An anchored comment list with inline add, resolve/reopen and quote actions.
#[component]
pub fn CommentThread(props: CommentThreadProps, cx: Scope<CommentThreadEvent>) -> impl IntoElement {
    let own_draft = signal(SharedString::default());
    let draft_now = move || props.draft_value.get().unwrap_or_else(|| own_draft.get());
    let input_for_clear = own_draft;
    let root_edge = move || {
        let unresolved = props.comments.get().iter().any(|comment| !comment.resolved);
        if unresolved {
            PENDING_EDGE
        } else {
            RESOLVED_EDGE
        }
    };
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(move || Some(cn([ROOT, root_edge()])))
        .child(dynamic(move || {
            let comments = props.comments.get();
            let top_anchor = props
                .anchor
                .get()
                .or_else(|| comments.iter().find_map(|comment| comment.anchor.clone()));
            let top_excerpt = props.excerpt.get();
            let mut column = view().flex_col().gap_2();
            if top_anchor.is_some() || top_excerpt.is_some() {
                let mut anchor_row = view().app_class(Some(SharedString::from(ANCHOR_ROW)));
                if let Some(anchor) = top_anchor.clone() {
                    anchor_row =
                        anchor_row.child(text(anchor).app_class(Some(SharedString::from(ANCHOR))));
                }
                if let Some(excerpt) = top_excerpt.clone() {
                    anchor_row = anchor_row
                        .child(text(excerpt).app_class(Some(SharedString::from(EXCERPT))));
                }
                column = column.child(anchor_row);
            }
            for comment in comments {
                let id = comment.id.clone();
                let quote_anchor = comment
                    .anchor
                    .clone()
                    .or_else(|| top_anchor.clone())
                    .unwrap_or_default();
                let quote_excerpt = excerpt_from_comment(&comment, top_excerpt.as_ref());
                let quote_anchor_press = quote_anchor.clone();
                let quote_excerpt_press = quote_excerpt.clone();
                let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
                if comment.resolved {
                    let reopen_id = id.clone();
                    actions = actions.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Reopen comment by {}", comment.author))
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION)))
                            .on_press(move |_: &()| {
                                cx.emit(CommentThreadEvent::Reopen(reopen_id.clone()))
                            })
                            .child(text("Reopen")),
                    );
                } else {
                    let resolve_id = id.clone();
                    actions = actions.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Resolve comment by {}", comment.author))
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION)))
                            .on_press(move |_: &()| {
                                cx.emit(CommentThreadEvent::Resolve(resolve_id.clone()))
                            })
                            .child(text("Resolve")),
                    );
                }
                actions = actions.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Quote comment into composer")
                        .focusable(true)
                        .app_class(Some(SharedString::from(ACTION)))
                        .on_press(move |_: &()| {
                            cx.emit(CommentThreadEvent::Quote(
                                quote_anchor_press.clone(),
                                quote_excerpt_press.clone(),
                            ))
                        })
                        .child(text("↵ Quote")),
                );
                if comment.resolved {
                    let mut header = view()
                        .app_class(Some(SharedString::from(COMMENT_HEADER)))
                        .child(text("[✓] Resolved").app_class(Some(SharedString::from(RESOLVED))))
                        .child(
                            text(comment.author.clone())
                                .app_class(Some(SharedString::from(AUTHOR))),
                        )
                        .child(
                            text(comment.time.clone()).app_class(Some(SharedString::from(TIME))),
                        );
                    if comment.drifted {
                        header = header.child(
                            text("[~] Position changed").app_class(Some(SharedString::from(DRIFT))),
                        );
                    }
                    column = column.child(
                        view().app_class(Some(SharedString::from(COMMENT))).child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(header)
                                .child(actions),
                        ),
                    );
                } else {
                    let mut header = view()
                        .app_class(Some(SharedString::from(COMMENT_HEADER)))
                        .child(text("● Pending").app_class(Some(SharedString::from(PENDING))))
                        .child(
                            text(comment.author.clone())
                                .app_class(Some(SharedString::from(AUTHOR))),
                        )
                        .child(
                            text(comment.time.clone()).app_class(Some(SharedString::from(TIME))),
                        );
                    if comment.drifted {
                        header = header.child(
                            text("[~] Position changed").app_class(Some(SharedString::from(DRIFT))),
                        );
                    }
                    column = column.child(
                        view()
                            .app_class(Some(SharedString::from(COMMENT)))
                            .child(header)
                            .child(
                                text(comment.body.clone())
                                    .app_class(Some(SharedString::from(BODY))),
                            )
                            .child(actions),
                    );
                }
            }
            if props.readonly.get() {
                if props.comments.get().is_empty() {
                    column = column.child(
                        text("Read-only comments").app_class(Some(SharedString::from(READONLY))),
                    );
                }
            } else {
                let anchor_label = top_anchor
                    .clone()
                    .unwrap_or_else(|| SharedString::from("this line"));
                column = column.child(
                    view()
                        .app_class(Some(SharedString::from(INPUT_ROW)))
                        .child(text("+").app_class(Some(SharedString::from(PLUS))))
                        .child(
                            nsh_base::input()
                                .value(move || draft_now().to_string())
                                .placeholder(move || "Add a comment on this line...".to_owned())
                                .label(SharedString::from(format!("Add comment on {anchor_label}")))
                                .app_class(Some(SharedString::from(INPUT)))
                                .on_change(move |value: &str| {
                                    let value = SharedString::from(value.to_owned());
                                    if props.draft_value.get_untracked().is_none() {
                                        untracked(|| input_for_clear.set(value.clone()));
                                    }
                                    cx.emit(CommentThreadEvent::DraftChange(value));
                                })
                                .on_submit(move |value: &str| {
                                    let value = value.trim();
                                    if value.is_empty() {
                                        return;
                                    }
                                    if props.draft_value.get_untracked().is_none() {
                                        untracked(|| input_for_clear.set(SharedString::default()));
                                    }
                                    cx.emit(CommentThreadEvent::Submit(SharedString::from(
                                        value.to_owned(),
                                    )));
                                }),
                        ),
                );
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
    registry.register::<CommentThread>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpt_falls_back_to_the_first_body_line() {
        let comment = CommentItem::new("c1", "reviewer", "2m", "first line\nsecond line");
        assert_eq!(excerpt_from_comment(&comment, None).as_str(), "first line");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            PENDING_EDGE,
            RESOLVED_EDGE,
            ANCHOR_ROW,
            ANCHOR,
            EXCERPT,
            COMMENT,
            COMMENT_HEADER,
            AUTHOR,
            TIME,
            PENDING,
            RESOLVED,
            DRIFT,
            BODY,
            ACTIONS,
            ACTION,
            INPUT_ROW,
            PLUS,
            INPUT,
            READONLY,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
