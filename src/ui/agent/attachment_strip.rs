//! A bounded strip of pending attachments with size, kind and removal state.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2 font-mono text-foreground";
const LIST: &str = "flex min-w-0 flex-row flex-wrap items-stretch gap-2";
const LIST_TERMINAL: &str = "flex min-w-0 flex-col gap-1";
const EMPTY: &str = "flex min-h-9 w-full items-center bg-background px-3 font-mono \
    text-[11px] text-muted-foreground";
const ITEM: &str = "relative flex min-h-12 min-w-0 max-w-[260px] flex-row items-center gap-2 \
    border-l-2 border-l-transparent bg-secondary px-2 py-1.5 hover:bg-accent \
    hover:text-accent-foreground focus-within:border-l-primary";
const ITEM_TERMINAL: &str = "relative flex min-h-12 w-full min-w-0 flex-row items-center gap-2 \
    border-l-2 border-l-transparent bg-secondary px-2 py-1.5 focus-within:border-l-primary";
const ITEM_ACTIVE: &str = "border-l-primary";
const ITEM_REJECTED: &str = "border-l-destructive";
const ITEM_OFF: &str = "bg-muted text-muted-foreground";
const THUMB: &str = "flex size-10 shrink-0 items-center justify-center bg-background \
    font-mono text-[11px] font-bold text-secondary-foreground";
const THUMB_TERMINAL: &str = "flex h-8 w-20 shrink-0 items-center justify-center \
    bg-background font-mono text-[11px] font-bold text-secondary-foreground";
const THUMB_IMAGE: &str = "h-full w-full object-cover";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-0.5";
const NAME: &str = "min-w-0 truncate font-mono text-[13px] font-bold text-foreground";
const META: &str = "truncate font-mono text-[11px] tabular-nums text-muted-foreground";
const WARN: &str = "font-mono text-[11px] font-bold text-destructive";
const DETAIL: &str = "font-mono text-[11px] tabular-nums text-accent-foreground";
const REMOVE: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center \
    border-0 bg-transparent font-mono text-sm text-muted-foreground \
    hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-transparent disabled:text-muted-foreground";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const ADD: &str = "min-w-0";
const HINT: &str = "font-mono text-[11px] tabular-nums text-muted-foreground";
const HINT_WARN: &str = "font-mono text-[11px] font-bold text-destructive";
const ADDING: &str = "min-w-0";

const DEFAULT_MAX_COUNT: u32 = 8;
const DEFAULT_MAX_BYTES: f64 = 20.0 * 1024.0 * 1024.0;
const DEFAULT_OPTIMIZE_ABOVE: f64 = 4.0 * 1024.0 * 1024.0;

/// The kind of local attachment being staged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentKind {
    /// A generic file.
    #[default]
    File,
    /// An image.
    Image,
    /// Plain text or source.
    Text,
    /// A PDF document.
    Pdf,
    /// An unknown file type.
    Unknown,
}

impl AttachmentKind {
    fn glyph(self) -> &'static str {
        match self {
            AttachmentKind::File => "[FILE]",
            AttachmentKind::Image => "[IMG]",
            AttachmentKind::Text => "[TXT]",
            AttachmentKind::Pdf => "[PDF]",
            AttachmentKind::Unknown => "[?]",
        }
    }
}

/// Transfer state of one staged attachment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AttachmentItemState {
    /// Available in the strip.
    #[default]
    Ready,
    /// Transfer or scan is in progress.
    Adding,
    /// Optimized before sending.
    Optimized,
    /// Refused by a count or byte budget.
    Rejected,
}

/// One attachment in an [`AttachmentStrip`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct AttachmentItem {
    /// Stable identifier for events and keyed reuse.
    pub id: SharedString,
    /// Visible file name.
    pub name: SharedString,
    /// File category used for the ASCII glyph.
    #[prop(default)]
    pub kind: AttachmentKind,
    /// Original byte size.
    pub size_bytes: f64,
    /// Optimized byte size, when the host prepared one.
    #[prop(skip_none)]
    pub optimized_bytes: Option<f64>,
    /// Current transfer state.
    #[prop(default)]
    pub state: AttachmentItemState,
    /// Why an item was rejected or cannot be sent.
    #[prop(skip_none)]
    pub reason: Option<SharedString>,
    /// A pixel URL or data URL for the image thumbnail; the terminal keeps
    /// the kind glyph.
    #[prop(skip_none)]
    pub thumbnail: Option<SharedString>,
}

impl AttachmentItem {
    /// An attachment with a stable ID, name, kind and original size.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        kind: AttachmentKind,
        size_bytes: f64,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            size_bytes,
            optimized_bytes: None,
            state: AttachmentItemState::Ready,
            reason: None,
            thumbnail: None,
        }
    }

    /// Sets the optimized size and switches the item to `Optimized`.
    pub fn optimized(mut self, bytes: f64) -> Self {
        self.optimized_bytes = Some(bytes);
        self.state = AttachmentItemState::Optimized;
        self
    }

    /// Marks the attachment rejected with a reason.
    pub fn rejected(mut self, reason: impl Into<SharedString>) -> Self {
        self.state = AttachmentItemState::Rejected;
        self.reason = Some(reason.into());
        self
    }
}

/// Props for [`AttachmentStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AttachmentStripProps {
    /// Attachments currently staged for the next message.
    #[prop(default)]
    pub items: Prop<Vec<AttachmentItem>>,
    /// A file picker or transfer is in progress.
    #[prop(default)]
    pub adding: Prop<bool>,
    /// Maximum number of files accepted in one message.
    #[prop(default = DEFAULT_MAX_COUNT)]
    pub max_count: Prop<u32>,
    /// Total byte budget for one message.
    #[prop(default = DEFAULT_MAX_BYTES)]
    pub max_bytes: Prop<f64>,
    /// Files above this size offer an optimized size.
    #[prop(default = DEFAULT_OPTIMIZE_ABOVE)]
    pub optimize_above_bytes: Prop<f64>,
    /// Blocks adding and removing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Empty-state copy.
    pub empty_label: Prop<Option<SharedString>>,
    /// Add action label.
    pub add_label: Prop<Option<SharedString>>,
    /// Remove action label prefix.
    pub remove_label: Prop<Option<SharedString>>,
    /// Spoken name for the strip.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`AttachmentStrip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentStripEvent {
    /// The user asked to add files.
    Add,
    /// The user removed an attachment.
    #[args(id)]
    Remove(SharedString),
    /// The user tapped an attachment to inspect its optimization details.
    #[args(id)]
    Inspect(SharedString),
}

/// Formats a byte count using compact binary units.
pub fn format_attachment_bytes(bytes: f64) -> String {
    let bytes = bytes.max(0.0);
    if bytes < 1024.0 {
        format!("{bytes:.0} B")
    } else if bytes < 1024.0 * 1024.0 {
        format!("{:.1} KB", bytes / 1024.0)
    } else if bytes < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", bytes / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", bytes / (1024.0 * 1024.0 * 1024.0))
    }
}

fn has_optimization(item: &AttachmentItem, threshold: f64) -> bool {
    item.optimized_bytes.is_some()
        || (item.state == AttachmentItemState::Optimized && item.size_bytes > threshold)
}

fn size_line(item: &AttachmentItem) -> String {
    match item.optimized_bytes {
        Some(optimized) => format!(
            "{} → {}",
            format_attachment_bytes(item.size_bytes),
            format_attachment_bytes(optimized)
        ),
        None => format_attachment_bytes(item.size_bytes),
    }
}

/// A staged attachment strip that never writes to the project directory.
#[component]
pub fn AttachmentStrip(
    props: AttachmentStripProps,
    cx: Scope<AttachmentStripEvent>,
) -> impl IntoElement {
    let hovered = signal(None::<SharedString>);
    let expanded = signal(None::<SharedString>);
    let terminal = !Dialect::current().has_pixel();

    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let items = props.items.get();
            let adding = props.adding.get();
            let disabled = props.disabled.get();
            let max_count = props.max_count.get().max(1);
            let max_bytes = props.max_bytes.get().max(0.0);
            let optimize_above = props.optimize_above_bytes.get().max(0.0);
            let count = items.len() as u32;
            let limit_reached = count >= max_count;
            let over_budget = items.iter().any(|item| {
                item.state == AttachmentItemState::Rejected || item.size_bytes > max_bytes
            });

            let mut body = view();
            if items.is_empty() && !adding {
                let empty = props
                    .empty_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("No files attached"));
                body = body.child(
                    view()
                        .app_class(Some(SharedString::from(EMPTY)))
                        .child(text(format!("[i] {empty}"))),
                );
            } else {
                let mut list = view().app_class(Some(SharedString::from(if terminal {
                    LIST_TERMINAL
                } else {
                    LIST
                })));
                for item in items {
                    let id = item.id.clone();
                    let id_for_hover = id.clone();
                    let id_for_leave = id.clone();
                    let id_for_click = id.clone();
                    let id_for_remove = id.clone();
                    let rejected = item.state == AttachmentItemState::Rejected;
                    let active = hovered.get().as_deref() == Some(item.id.as_str())
                        || expanded.get().as_deref() == Some(item.id.as_str());
                    let detail_visible =
                        has_optimization(&item, optimize_above) && (active || terminal);
                    let item_state = item.state;
                    let reason = item.reason.clone().or_else(|| {
                        (item.size_bytes > max_bytes).then(|| {
                            SharedString::from(format!(
                                "Exceeds {} budget",
                                format_attachment_bytes(max_bytes)
                            ))
                        })
                    });
                    let visible_reason = if rejected {
                        Some(reason.unwrap_or_else(|| SharedString::from("Not accepted")))
                    } else {
                        None
                    };
                    let mut row = view()
                        .role(AccessibilityRole::Group)
                        .label(format!(
                            "{} · {} · {}",
                            item.name,
                            item.kind.glyph(),
                            size_line(&item)
                        ))
                        .app_class(move || {
                            Some(cn([
                                if terminal { ITEM_TERMINAL } else { ITEM },
                                if active { ITEM_ACTIVE } else { "" },
                                if rejected { ITEM_REJECTED } else { "" },
                                if disabled { ITEM_OFF } else { "" },
                            ]))
                        })
                        .on_mouse_enter(move |_: &MouseEvent| {
                            hovered.set(Some(id_for_hover.clone()));
                        })
                        .on_mouse_leave(move |_: &MouseEvent| {
                            if hovered.get_untracked().as_deref() == Some(id_for_leave.as_str()) {
                                hovered.set(None);
                            }
                        });

                    let kind_glyph = item.kind.glyph();
                    let name = item.name.clone();
                    let meta = size_line(&item);
                    let thumb_content = if terminal {
                        text(kind_glyph).into_element()
                    } else if let Some(src) = item.thumbnail.clone() {
                        image(src)
                            .app_class(Some(SharedString::from(THUMB_IMAGE)))
                            .into_element()
                    } else {
                        text(kind_glyph).into_element()
                    };
                    let thumb = view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(if terminal {
                            THUMB_TERMINAL
                        } else {
                            THUMB
                        })))
                        .child(thumb_content);
                    row = row.child(thumb).child(
                        view()
                            .app_class(Some(SharedString::from(CONTENT)))
                            .child(text(name).app_class(Some(SharedString::from(NAME))))
                            .child(dynamic(move || {
                                if terminal && detail_visible {
                                    return None;
                                }
                                Some(
                                    text(meta.clone())
                                        .app_class(Some(SharedString::from(META)))
                                        .into_element(),
                                )
                            }))
                            .child(dynamic(move || {
                                if item_state == AttachmentItemState::Adding {
                                    Some(
                                        text("⠋ Adding")
                                            .app_class(Some(SharedString::from(DETAIL)))
                                            .into_element(),
                                    )
                                } else if let Some(reason) = visible_reason.clone() {
                                    Some(
                                        text(format!("[!] {reason}"))
                                            .app_class(Some(SharedString::from(WARN)))
                                            .into_element(),
                                    )
                                } else if detail_visible {
                                    Some(
                                        text(format!(
                                            "optimized · {} → {}",
                                            format_attachment_bytes(item.size_bytes),
                                            format_attachment_bytes(
                                                item.optimized_bytes.unwrap_or(item.size_bytes)
                                            )
                                        ))
                                        .app_class(Some(SharedString::from(DETAIL)))
                                        .into_element(),
                                    )
                                } else {
                                    None
                                }
                            })),
                    );
                    if has_optimization(&item, optimize_above) {
                        row = row.child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Inspect optimization for {}", item.name))
                                .focusable(!disabled)
                                .cursor_pointer()
                                .app_class(Some(SharedString::from(REMOVE)))
                                .on_press(move |_: &()| {
                                    let next = if expanded.get_untracked().as_deref()
                                        == Some(id.as_str())
                                    {
                                        None
                                    } else {
                                        Some(id.clone())
                                    };
                                    untracked(|| expanded.set(next));
                                    cx.emit(AttachmentStripEvent::Inspect(id.clone()));
                                })
                                .child(text("i")),
                        );
                    }
                    let remove_name = props
                        .remove_label
                        .get()
                        .map(|prefix| format!("{prefix} {}", item.name))
                        .unwrap_or_else(|| format!("Remove {}", item.name));
                    row = row.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(remove_name)
                            .disabled(disabled)
                            .focusable(!disabled)
                            .cursor_pointer()
                            .app_class(Some(SharedString::from(REMOVE)))
                            .on_press(move |_: &()| {
                                if !disabled {
                                    cx.emit(AttachmentStripEvent::Remove(id_for_remove.clone()));
                                }
                            })
                            .child(text("×")),
                    );
                    list = list.child(row);
                }
                body = body.child(list);
            }

            let mut footer = view().app_class(Some(SharedString::from(FOOTER)));
            if adding {
                footer = footer.child(
                    view()
                        .app_class(Some(SharedString::from(ADDING)))
                        .child(text("⠋ Adding attachment")),
                );
            }
            let add_label = props
                .add_label
                .get()
                .unwrap_or_else(|| SharedString::from("Add files"));
            footer = footer.child(
                crate::ui::button::button()
                    .label(Some(add_label))
                    .size(crate::ui::button::ButtonSize::Xs)
                    .variant(crate::ui::button::ButtonVariant::Outline)
                    .app_class(Some(SharedString::from(ADD)))
                    .disabled(move || disabled || adding || limit_reached)
                    .accessibility_label(Some(SharedString::from("Add attachment")))
                    .on_press(move || {
                        if !untracked(|| props.disabled.get())
                            && !untracked(|| props.adding.get())
                            && (untracked(|| props.items.get()).len() as u32)
                                < untracked(|| props.max_count.get()).max(1)
                        {
                            cx.emit(AttachmentStripEvent::Add);
                        }
                    }),
            );
            if limit_reached {
                footer = footer.child(
                    text(format!("[!] {count}/{max_count} · limit reached"))
                        .app_class(Some(SharedString::from(HINT_WARN))),
                );
            } else {
                footer = footer.child(
                    text(format!("[i] {count}/{max_count}"))
                        .app_class(Some(SharedString::from(HINT))),
                );
            }
            if over_budget {
                footer = footer.child(
                    text(format!("[!] {} budget", format_attachment_bytes(max_bytes)))
                        .app_class(Some(SharedString::from(HINT_WARN))),
                );
            }
            body.child(footer).into_element()
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<AttachmentStrip>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_have_textual_marks() {
        assert_eq!(AttachmentKind::Image.glyph(), "[IMG]");
        assert_eq!(AttachmentKind::Text.glyph(), "[TXT]");
        assert_eq!(AttachmentKind::Pdf.glyph(), "[PDF]");
        assert_eq!(AttachmentKind::Unknown.glyph(), "[?]");
    }

    #[test]
    fn byte_sizes_are_compact() {
        assert_eq!(format_attachment_bytes(512.0), "512 B");
        assert_eq!(format_attachment_bytes(1536.0), "1.5 KB");
        assert_eq!(format_attachment_bytes(2_097_152.0), "2.0 MB");
    }

    #[test]
    fn optimized_items_keep_both_sizes() {
        let item = AttachmentItem::new("a", "photo.png", AttachmentKind::Image, 12_582_912.0)
            .optimized(3_145_728.0);
        assert!(has_optimization(&item, DEFAULT_OPTIMIZE_ABOVE));
        assert_eq!(size_line(&item), "12.0 MB → 3.0 MB");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            LIST,
            LIST_TERMINAL,
            EMPTY,
            ITEM,
            ITEM_TERMINAL,
            ITEM_ACTIVE,
            ITEM_REJECTED,
            ITEM_OFF,
            THUMB,
            THUMB_TERMINAL,
            THUMB_IMAGE,
            CONTENT,
            NAME,
            META,
            WARN,
            DETAIL,
            REMOVE,
            FOOTER,
            ADD,
            HINT,
            HINT_WARN,
            ADDING,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
