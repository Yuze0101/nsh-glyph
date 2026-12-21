//! A compact changed-file count strip with optional undo and action slots.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-row flex-wrap items-center gap-2 \
    bg-background px-2 font-mono text-[13px] text-foreground";
const NORMAL: &str = "py-1.5";
const DENSE: &str = "py-0.5 text-[11px]";
const FILES: &str = "font-mono font-bold text-foreground";
const SEP: &str = "font-mono text-muted-foreground";
const ADDED: &str = "font-mono font-bold tabular-nums text-accent-foreground";
const REMOVED: &str = "font-mono font-bold tabular-nums text-destructive";
const UNDO: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border-0 bg-transparent px-1 font-mono text-[11px] font-bold text-foreground \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const ACTIONS: &str = "ml-auto flex shrink-0 flex-row items-center gap-2";

/// Props for [`ChangeSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChangeSummaryProps {
    /// Number of changed files.
    #[prop(default)]
    pub files: Prop<u32>,
    /// Added line count.
    #[prop(default)]
    pub added: Prop<u32>,
    /// Removed line count.
    #[prop(default)]
    pub removed: Prop<u32>,
    /// Undo action copy; omitting it makes the strip read-only.
    pub undo_label: Prop<Option<SharedString>>,
    /// Compact density.
    #[prop(default)]
    pub dense: Prop<bool>,
    /// Extra actions rendered after undo.
    pub actions: Prop<Option<Slot>>,
}

/// Events emitted by [`ChangeSummary`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChangeSummaryEvent {
    /// The user asked to undo the listed changes.
    Undo,
}

/// A one-line change count: `3 files · +66 −12`.
#[component]
pub fn ChangeSummary(props: ChangeSummaryProps, cx: Scope<ChangeSummaryEvent>) -> impl IntoElement {
    let files = props.files;
    let added = props.added;
    let removed = props.removed;
    let undo_label = props.undo_label;
    let empty = move || files.get() == 0 && added.get() == 0 && removed.get() == 0;
    view()
        .role(AccessibilityRole::Status)
        .label(move || {
            let file_word = if files.get() == 1 { "file" } else { "files" };
            format!(
                "{} {file_word}, {} added, {} removed",
                files.get(),
                added.get(),
                removed.get()
            )
        })
        .app_class(move || Some(cn([ROOT, if props.dense.get() { DENSE } else { NORMAL }])))
        .style_when(empty, |style| style.hidden())
        .child(dynamic(move || {
            if empty() {
                return None;
            }
            let file_word = if files.get() == 1 { "file" } else { "files" };
            let mut row = view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    text(format!("{} {file_word}", files.get()))
                        .app_class(Some(SharedString::from(FILES))),
                )
                .child(text("·").app_class(Some(SharedString::from(SEP))))
                .child(text(format!("+{}", added.get())).app_class(Some(SharedString::from(ADDED))))
                .child(
                    text(format!("−{}", removed.get()))
                        .app_class(Some(SharedString::from(REMOVED))),
                );
            if let Some(label) = undo_label.get() {
                row = row.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(label.clone())
                        .focusable(true)
                        .app_class(Some(SharedString::from(UNDO)))
                        .on_press(move |_: &()| cx.emit(ChangeSummaryEvent::Undo))
                        .child(pixel_icon_inline(
                            "undo",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        ))
                        .child(text(label)),
                );
            }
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
    registry.register::<ChangeSummary>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&crate::cn::cn([
            ROOT, NORMAL, DENSE, FILES, SEP, ADDED, REMOVED, UNDO, ACTIONS,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
