//! A quiet single-line saved-draft chip with restore and dismiss actions.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "inline-flex max-w-full min-w-0 flex-row items-center gap-2 \
    bg-secondary px-2 py-1 font-mono text-[13px] text-foreground";
const LABEL: &str = "shrink-0 font-mono text-[13px] font-bold text-foreground";
const SAVED: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const ACTION: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border-0 bg-transparent px-1 font-mono text-[11px] font-bold text-foreground \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:text-muted-foreground";
const STATUS: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const DISMISS: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center border-0 \
    bg-transparent text-muted-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/// Props for [`DraftChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DraftChipProps {
    /// Save time or timestamp; empty or absent hides the chip.
    pub saved_at: Prop<Option<SharedString>>,
    /// Leading status label; `Draft saved` by default.
    pub label: Prop<Option<SharedString>>,
    /// Restore control label; `Restore` by default.
    pub restore_label: Prop<Option<SharedString>>,
    /// Dismiss control label; `Dismiss draft` by default.
    pub dismiss_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DraftChip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DraftChipEvent {
    /// The user asked to restore the saved draft; the host confirms before overwriting.
    Restore,
    /// The user discarded the saved draft without touching the current input.
    Dismiss,
}

/// One session's saved-draft chip; hidden when no draft exists.
#[component]
pub fn DraftChip(props: DraftChipProps, cx: Scope<DraftChipEvent>) -> impl IntoElement {
    let restoring = signal(false);
    let restored = signal(false);
    let hidden = signal(false);
    let last_saved = stored(props.saved_at.get_untracked());
    effect(move || {
        let next = props.saved_at.get();
        if last_saved.replace(next.clone()) != next {
            untracked(|| {
                restoring.set(false);
                restored.set(false);
                hidden.set(false);
            });
        }
    });
    effect(move || {
        if restoring.get() {
            let task = set_timeout(Duration::from_millis(700), move || {
                untracked(|| {
                    restoring.set(false);
                    restored.set(true);
                });
            });
            cleanup(move || task.cancel());
        } else if restored.get() {
            let task = set_timeout(Duration::from_millis(1500), move || {
                untracked(|| {
                    restored.set(false);
                    hidden.set(true);
                });
            });
            cleanup(move || task.cancel());
        }
    });
    let computed_hidden = computed(move || {
        props
            .saved_at
            .get()
            .is_none_or(|value| value.trim().is_empty())
            || hidden.get()
    });
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .style_when(move || computed_hidden.get(), |style| style.hidden())
        .child(dynamic(move || {
            if computed_hidden.get() {
                return None;
            }
            let label = props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("Draft saved"));
            let saved = props.saved_at.get().unwrap_or_default();
            let restore_label = props
                .restore_label
                .get()
                .unwrap_or_else(|| SharedString::from("Restore"));
            let dismiss_label = props
                .dismiss_label
                .get()
                .unwrap_or_else(|| SharedString::from("Dismiss draft"));
            Some(
                view()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(text(label).app_class(Some(SharedString::from(LABEL))))
                    .child(text(saved).app_class(Some(SharedString::from(SAVED))))
                    .child(if restoring.get() {
                        text("[~] Restoring")
                            .app_class(Some(SharedString::from(STATUS)))
                            .into_element()
                    } else if restored.get() {
                        text("[OK] Restored")
                            .app_class(Some(SharedString::from(STATUS)))
                            .into_element()
                    } else {
                        view()
                            .role(AccessibilityRole::Button)
                            .label(restore_label.clone())
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION)))
                            .on_press(move |_: &()| {
                                if !untracked(|| restoring.get() || restored.get()) {
                                    untracked(|| restoring.set(true));
                                    cx.emit(DraftChipEvent::Restore);
                                }
                            })
                            .child(pixel_icon_inline(
                                "undo",
                                PixelIconSize::Xs,
                                PixelIconTone::Inherit,
                            ))
                            .child(text(restore_label))
                            .into_element()
                    })
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(dismiss_label)
                            .focusable(true)
                            .app_class(Some(SharedString::from(DISMISS)))
                            .on_press(move |_: &()| {
                                untracked(|| hidden.set(true));
                                cx.emit(DraftChipEvent::Dismiss);
                            })
                            .child(pixel_icon_inline(
                                "close",
                                PixelIconSize::Xs,
                                PixelIconTone::Muted,
                            )),
                    )
                    .into_element(),
            )
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DraftChip>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&crate::cn::cn([
            ROOT, LABEL, SAVED, ACTION, STATUS, DISMISS,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
