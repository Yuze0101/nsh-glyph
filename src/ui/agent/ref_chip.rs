//! An inline `@path#range` reference chip with open, remove and Backspace removal.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "inline-flex max-w-full flex-row items-center bg-secondary font-mono \
    text-[13px] text-foreground hover:bg-accent hover:text-accent-foreground";
const BODY: &str = "flex min-w-0 cursor-pointer flex-row items-center px-2 py-1 \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const AT: &str = "shrink-0 font-bold text-accent-foreground";
const LABEL: &str = "min-w-0 max-w-[220px] truncate";
const RANGE: &str = "shrink-0 text-accent-foreground";
const NOTE: &str = "shrink-0 text-[11px] text-muted-foreground";
const ERROR: &str = "shrink-0 text-[11px] font-bold text-destructive";
const REMOVE: &str = "flex shrink-0 cursor-pointer items-center justify-center border-l \
    border-border px-2 py-1 text-muted-foreground hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PLAIN: &str = "inline-flex min-w-4 font-mono text-[13px] text-muted-foreground";

/// What a reference points at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum RefChipKind {
    /// A source or text file.
    #[default]
    File,
    /// A directory.
    Directory,
    /// An image or binary preview.
    Image,
    /// A symbol or session reference.
    Symbol,
}

impl RefChipKind {
    fn noun(self) -> &'static str {
        match self {
            RefChipKind::File => "file",
            RefChipKind::Directory => "directory",
            RefChipKind::Image => "image",
            RefChipKind::Symbol => "symbol",
        }
    }
}

/// Props for [`RefChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RefChipProps {
    /// What kind of reference this is.
    #[prop(default)]
    pub kind: Prop<RefChipKind>,
    /// Path or reference text after the leading `@`.
    pub label: Prop<Option<SharedString>>,
    /// Optional line or range suffix (`20-45` or `#20-45`).
    pub range: Prop<Option<SharedString>>,
    /// A preview request is in flight.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The preview request failed.
    #[prop(default)]
    pub failed: Prop<bool>,
    /// Controlled removed state; when removed the chip renders as plain text.
    pub removed: Prop<Option<bool>>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`RefChip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RefChipEvent {
    /// The reference was activated for preview.
    Open,
    /// The reference was removed by its control or by Backspace.
    Remove,
}

/// The plain text a removed or serialized reference becomes.
pub fn plain_text(label: &str, range: Option<&str>) -> String {
    let suffix = range
        .filter(|value| !value.is_empty())
        .map(|value| {
            if value.starts_with('#') {
                value.to_string()
            } else {
                format!("#{value}")
            }
        })
        .unwrap_or_default();
    format!("@{label}{suffix}")
}

/// An inline file or symbol reference: `@src/main.ts#20-45 ×`.
#[component]
pub fn RefChip(props: RefChipProps, cx: Scope<RefChipEvent>) -> impl IntoElement {
    let own_removed = signal(false);
    let removed = computed(move || props.removed.get().unwrap_or_else(|| own_removed.get()));
    let label = props.label;
    let range = props.range;

    view().child(dynamic(move || {
        let label_value = label.get().unwrap_or_default();
        let range_value = range.get().filter(|value| !value.is_empty());
        let plain = plain_text(label_value.as_str(), range_value.as_deref());
        if removed.get() {
            return view()
                .role(AccessibilityRole::Text)
                .app_class(Some(SharedString::from(PLAIN)))
                .label(format!("{plain}; removed, {}", props.kind.get().noun()))
                .child(text(plain))
                .into_element();
        }
        let terminal = !Dialect::current().has_pixel();
        let shown_label = if terminal {
            SharedString::from(Dialect::terminal().truncate_middle(label_value.as_str(), 32))
        } else {
            label_value.clone()
        };
        let remove_label = format!("Remove reference {plain}");
        let open_label = props.accessibility_label.get().unwrap_or_else(|| {
            SharedString::from(format!(
                "Open {} reference {plain}",
                props.kind.get().noun()
            ))
        });
        let remove_click = cx;
        let mut body = view()
            .role(AccessibilityRole::Button)
            .label(open_label)
            .cursor_pointer()
            .app_class(Some(SharedString::from(BODY)));
        if !props.loading.get_untracked() {
            body = body.on_press(move || cx.emit(RefChipEvent::Open));
        }
        let mut row = view().app_class(Some(SharedString::from(ROOT))).child(
            body.child(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(AT)))
                    .child(text("@")),
            )
            .child(text(shown_label).app_class(Some(SharedString::from(LABEL))))
            .child(dynamic(move || {
                range.get().filter(|value| !value.is_empty()).map(|value| {
                    let suffix = if value.starts_with('#') {
                        value.to_string()
                    } else {
                        format!("#{value}")
                    };
                    text(suffix)
                        .app_class(Some(SharedString::from(RANGE)))
                        .into_element()
                })
            })),
        );
        if props.failed.get_untracked() {
            row = row.child(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(ERROR)))
                    .child(text("[!]")),
            );
        } else if props.loading.get_untracked() {
            row = row.child(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(NOTE)))
                    .child(text("…")),
            );
        }
        row.child(
            view()
                .role(AccessibilityRole::Button)
                .label(remove_label)
                .cursor_pointer()
                .app_class(Some(SharedString::from(REMOVE)))
                .on_press(move || {
                    if props.removed.get_untracked().is_none() {
                        own_removed.set(true);
                    }
                    remove_click.emit(RefChipEvent::Remove);
                })
                .child(text("×")),
        )
        .on_key_down(move |event: &KeyEvent| {
            if event.key == "Backspace" && !removed.get_untracked() {
                if props.removed.get_untracked().is_none() {
                    own_removed.set(true);
                }
                cx.emit(RefChipEvent::Remove);
            }
        })
        .into_element()
    }))
}

impl RefChipElement {
    /// `.kind(RefChipKind::Directory)`.
    pub fn directory(self) -> Self {
        self.kind(RefChipKind::Directory)
    }

    /// `.kind(RefChipKind::Image)`.
    pub fn image(self) -> Self {
        self.kind(RefChipKind::Image)
    }

    /// `.kind(RefChipKind::Symbol)`.
    pub fn symbol(self) -> Self {
        self.kind(RefChipKind::Symbol)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<RefChip>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_keeps_the_at_and_normalizes_the_range() {
        assert_eq!(plain_text("src/main.ts", None), "@src/main.ts");
        assert_eq!(
            plain_text("src/main.ts", Some("20-45")),
            "@src/main.ts#20-45"
        );
        assert_eq!(plain_text("src/main.ts", Some("#20")), "@src/main.ts#20");
        assert_eq!(plain_text("src/main.ts", Some("")), "@src/main.ts");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [ROOT, BODY, AT, LABEL, RANGE, NOTE, ERROR, REMOVE, PLAIN].join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
