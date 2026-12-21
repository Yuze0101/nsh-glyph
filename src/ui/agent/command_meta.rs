//! Command metadata, background/kill controls and exit-code states.

use nsh_core::prelude::*;

use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-1.5 border-b border-border \
    bg-background px-3 py-2.5 font-mono text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const DESCRIPTION: &str = "font-mono text-[13px] leading-snug text-muted-foreground";
const COMMAND_ROW: &str = "flex min-w-0 flex-row items-start gap-2";
const PROMPT: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const COMMAND: &str = "min-w-0 flex-1 font-mono text-[13px] leading-relaxed text-foreground";
const META_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 font-mono text-[11px] \
    text-muted-foreground";
const CWD: &str = "min-w-0 truncate";
const DURATION: &str = "shrink-0 tabular-nums";
const STATUS_OK: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_BAD: &str = "font-mono text-[11px] font-bold text-destructive";
const STATUS_MUTED: &str = "font-mono text-[11px] text-muted-foreground";
const STATUS_RUNNING: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const BG_BADGE: &str = "shrink-0 border border-primary px-1 font-mono text-[11px] \
    font-bold text-accent-foreground";
const ACTIONS: &str = "ml-auto flex shrink-0 flex-row flex-wrap items-center gap-1.5";
const ACTION: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border border-border bg-card px-1.5 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:border-border \
    disabled:bg-muted disabled:text-muted-foreground";
const ACTION_DANGER: &str = "inline-flex h-6 shrink-0 cursor-pointer flex-row items-center gap-1 \
    border border-destructive bg-card px-1.5 font-mono text-[11px] font-bold text-destructive \
    hover:bg-destructive hover:text-background focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const CONFIRM: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border border-destructive \
    bg-card px-2 py-1 font-mono text-[11px] text-destructive";

/// Lifecycle state of an [`CommandMeta`] row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CommandMetaStatus {
    /// Running in the foreground.
    #[default]
    Running,
    /// Finished with a zero exit code.
    Completed,
    /// Finished with a nonzero exit code.
    Failed,
    /// Cancelled by the user.
    Cancelled,
    /// Exceeded its timeout.
    TimedOut,
    /// Moved to the background.
    Backgrounded,
}

/// Props for [`CommandMeta`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandMetaProps {
    /// Optional description above the command.
    pub description: Prop<Option<SharedString>>,
    /// The exact command; never truncated.
    pub command: Prop<SharedString>,
    /// Working directory, shown as a short path.
    pub cwd: Prop<Option<SharedString>>,
    /// Elapsed duration readout.
    pub duration: Prop<Option<SharedString>>,
    /// Lifecycle state.
    #[prop(default)]
    pub status: Prop<CommandMetaStatus>,
    /// Process exit code, when finished.
    pub exit_code: Prop<Option<i32>>,
    /// Whether the process has been moved to the background.
    #[prop(default)]
    pub background: Prop<bool>,
    /// Keyboard hint for moving a running process to the background.
    pub background_key: Prop<Option<SharedString>>,
}

/// Events emitted by [`CommandMeta`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandMetaEvent {
    /// Move the running process to the background.
    Background,
    /// Confirm termination of the process.
    Kill,
    /// Open the background output view.
    ViewOutput,
}

/// A command row with background, kill confirmation and output actions.
#[component]
pub fn CommandMeta(props: CommandMetaProps, cx: Scope<CommandMetaEvent>) -> impl IntoElement {
    let confirm_kill = signal(false);
    let status = props.status;
    let background = props.background;
    view()
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(move || {
            format!(
                "Command: {}. {}",
                props.command.get(),
                match props.status.get() {
                    CommandMetaStatus::Running if props.background.get() => "Backgrounded",
                    CommandMetaStatus::Running => "Running",
                    CommandMetaStatus::Completed => "Completed",
                    CommandMetaStatus::Failed => "Failed",
                    CommandMetaStatus::Cancelled => "Cancelled",
                    CommandMetaStatus::TimedOut => "Timed out",
                    CommandMetaStatus::Backgrounded => "Backgrounded",
                }
            )
        })
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "Escape" && untracked(|| confirm_kill.get()) {
                untracked(|| confirm_kill.set(false));
                return;
            }
            if event.modifiers.ctrl
                && !event.modifiers.cmd
                && !event.modifiers.alt
                && event.key.as_str() == "b"
                && matches!(
                    untracked(|| status.get()),
                    CommandMetaStatus::Running | CommandMetaStatus::TimedOut
                )
                && !untracked(|| background.get())
            {
                cx.emit(CommandMetaEvent::Background);
            }
        })
        .child(dynamic(move || {
            let command = props.command.get();
            let status_now = status.get();
            let is_background = background.get() || status_now == CommandMetaStatus::Backgrounded;
            let bg_key = props
                .background_key
                .get()
                .unwrap_or_else(|| SharedString::from("Ctrl+B"));
            let mut content = view().flex_col().gap_1();
            if let Some(description) = props.description.get() {
                content = content
                    .child(text(description).app_class(Some(SharedString::from(DESCRIPTION))));
            }
            content = content.child(
                view()
                    .app_class(Some(SharedString::from(COMMAND_ROW)))
                    .child(text("$").app_class(Some(SharedString::from(PROMPT))))
                    .child(text(command).app_class(Some(SharedString::from(COMMAND)))),
            );
            let (mark, mark_class) = if is_background {
                ("Backgrounded", STATUS_RUNNING)
            } else {
                match status_now {
                    CommandMetaStatus::Running => ("● Running", STATUS_RUNNING),
                    CommandMetaStatus::Completed => (
                        if props.exit_code.get().unwrap_or(0) == 0 {
                            "[OK] exit 0"
                        } else {
                            "[OK] Completed"
                        },
                        STATUS_OK,
                    ),
                    CommandMetaStatus::Failed => ("[!] Failed", STATUS_BAD),
                    CommandMetaStatus::Cancelled => ("/ Cancelled", STATUS_MUTED),
                    CommandMetaStatus::TimedOut => ("[!] Timed out", STATUS_BAD),
                    CommandMetaStatus::Backgrounded => ("Backgrounded", STATUS_RUNNING),
                }
            };
            let mut meta = view()
                .app_class(Some(SharedString::from(META_ROW)))
                .child(text(mark).app_class(Some(SharedString::from(mark_class))));
            if status_now == CommandMetaStatus::Failed
                && let Some(code) = props.exit_code.get()
            {
                meta = meta.child(
                    text(format!("exit {code}")).app_class(Some(SharedString::from(STATUS_BAD))),
                );
            }
            if is_background {
                meta = meta.child(text("[BG]").app_class(Some(SharedString::from(BG_BADGE))));
            }
            if let Some(cwd) = props.cwd.get() {
                meta = meta.child(
                    text(Dialect::current().truncate_middle(cwd.as_str(), 28))
                        .app_class(Some(SharedString::from(CWD))),
                );
            }
            if let Some(duration) = props.duration.get() {
                meta = meta.child(text(duration).app_class(Some(SharedString::from(DURATION))));
            }
            let can_background = !is_background
                && matches!(
                    status_now,
                    CommandMetaStatus::Running | CommandMetaStatus::TimedOut
                );
            let can_kill = matches!(
                status_now,
                CommandMetaStatus::Running
                    | CommandMetaStatus::Backgrounded
                    | CommandMetaStatus::TimedOut
            ) || is_background;
            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            if confirm_kill.get() {
                actions = actions.child(
                    view()
                        .app_class(Some(SharedString::from(CONFIRM)))
                        .child(text("Kill stops it and discards output."))
                        .child(
                            button()
                                .label(Some(SharedString::from("Confirm kill")))
                                .variant(ButtonVariant::Destructive)
                                .size(ButtonSize::Xs)
                                .on_press(move || {
                                    untracked(|| confirm_kill.set(false));
                                    cx.emit(CommandMetaEvent::Kill);
                                }),
                        )
                        .child(
                            button()
                                .label(Some(SharedString::from("Cancel")))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(move || untracked(|| confirm_kill.set(false))),
                        ),
                );
            } else {
                if is_background {
                    actions = actions.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("View background output")
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION)))
                            .on_press(move |_: &()| cx.emit(CommandMetaEvent::ViewOutput))
                            .child(pixel_icon_inline(
                                "terminal",
                                PixelIconSize::Xs,
                                PixelIconTone::Inherit,
                            ))
                            .child(text("View output")),
                    );
                }
                if can_background {
                    actions = actions.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Move command to background")
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION)))
                            .on_press(move |_: &()| cx.emit(CommandMetaEvent::Background))
                            .child(text(if status_now == CommandMetaStatus::TimedOut {
                                "Move to background and continue"
                            } else {
                                "Move to background"
                            }))
                            .child(kbd().label(Some(bg_key))),
                    );
                }
                if can_kill {
                    actions = actions.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Kill command")
                            .focusable(true)
                            .app_class(Some(SharedString::from(ACTION_DANGER)))
                            .on_press(move |_: &()| untracked(|| confirm_kill.set(true)))
                            .child(text("Kill")),
                    );
                }
            }
            meta = meta.child(actions);
            content = content.child(meta);
            Some(content.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<CommandMeta>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            DESCRIPTION,
            COMMAND_ROW,
            PROMPT,
            COMMAND,
            META_ROW,
            CWD,
            DURATION,
            STATUS_OK,
            STATUS_BAD,
            STATUS_MUTED,
            STATUS_RUNNING,
            BG_BADGE,
            ACTIONS,
            ACTION,
            ACTION_DANGER,
            CONFIRM,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
