//! A trace: the steps an agent took, one line each, and lines that open onto what they did.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Blink, TickRun, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::overlays::modal::OpenContext;

const ROOT: &str = "flex w-full min-w-0 flex-col items-stretch";
const LINE: &str = "flex min-h-10 max-w-full min-w-0 flex-row items-center gap-2 \
    self-start text-[13px] text-muted-foreground";
const LINE_PENDING: &str = "text-muted-foreground";
const LINE_RUNNING: &str = "text-foreground";
const LINE_ERROR: &str = "text-destructive";
const ICON: &str = "flex size-4 shrink-0 items-center justify-center";
const TITLE: &str = "min-w-0 shrink font-mono text-[13px]";
const DESCRIPTION: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const TRIGGER: &str = "flex max-w-full min-w-0 flex-row items-center gap-2 self-start \
    rounded-none cursor-pointer hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring";
const CONTENT: &str = "flex flex-col items-stretch gap-1 pt-1 pl-6 text-[13px] \
    text-muted-foreground";
const GROUP_HEADER: &str = "flex min-h-7 min-w-0 cursor-pointer flex-row items-center gap-2 \
    border-t border-border py-1 font-mono text-[13px] \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const GROUP_CHEVRON: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const GROUP_SUMMARY: &str =
    "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const GROUP_META: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const GROUP_MARK_RUNNING: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const GROUP_MARK_DONE: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const GROUP_MARK_ERROR: &str = "shrink-0 font-mono text-[11px] font-bold text-destructive";
const GROUP_MARK_PENDING: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";

/// The state of a trace line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TraceStatus {
    /// A step that is done.
    #[default]
    Done,
    /// Streams its title and pulses its cursor.
    Running,
    /// Muted, queued.
    Pending,
    /// Takes the destructive role.
    Error,
}

impl TraceStatus {
    fn line(self) -> &'static str {
        match self {
            TraceStatus::Done | TraceStatus::Running => "",
            TraceStatus::Pending => LINE_PENDING,
            TraceStatus::Error => LINE_ERROR,
        }
    }
}

/// Props for [`Trace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceProps {
    /// The lines.
    pub children: Prop<Children>,
}

/// Events emitted by [`TraceLine`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceLineEvent {
    /// The line was pressed.
    Press,
}

/// Props for [`TraceLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceLineProps {
    /// The line's state.
    #[prop(default)]
    pub status: Prop<TraceStatus>,
    /// A line that is not a [`TraceCollapsibleTrigger`] becomes a pressable: the app answers its
    /// press in `on_press`.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// A spoken name when the content is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The line's content.
    pub children: Prop<Children>,
}

/// Props for content-only parts.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TracePartProps {
    /// The part's content.
    pub children: Prop<Children>,
}

/// Props for [`TraceTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceTitleProps {
    /// The title.
    pub title: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Props for [`TraceCollapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Open initially.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// A group summary. When set, a built-in `▸`/`▾` group header is drawn
    /// above the content.
    pub summary: Prop<Option<SharedString>>,
    /// Optional step count shown in the built-in group header.
    pub count: Prop<Option<u32>>,
    /// Optional duration readout shown in the built-in group header.
    pub duration: Prop<Option<SharedString>>,
    /// Group status. `Error` forces the group open.
    #[prop(default)]
    pub status: Prop<TraceStatus>,
    /// The trigger and the content.
    pub children: Prop<Children>,
}

/// Events emitted by [`TraceCollapsible`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceCollapsibleEvent {
    /// The requested open state.
    #[args(open)]
    OpenChange(bool),
}

/// Props for [`TraceCollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleTriggerProps {
    /// The line that opens the content.
    pub children: Prop<Children>,
    /// Blocks presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// A spoken name.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Props for [`TraceCollapsibleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleContentProps {
    /// Content shown while open; a string is drawn as muted text.
    pub children: Prop<Children>,
}

/// A column of trace lines.
#[component]
pub fn Trace(props: TraceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(props.children)
}

/// One step of a trace.
#[component]
pub fn TraceLine(props: TraceLineProps, cx: Scope<TraceLineEvent>) -> impl IntoElement {
    let pressable = props.pressable;
    let status = props.status;
    provide_context(TraceLineContext { status });
    let role = pressable
        .get_untracked()
        .then_some(AccessibilityRole::Button);
    view()
        .role(move || role.unwrap_or(AccessibilityRole::Group))
        .optional_label(props.accessibility_label)
        .app_class(move || {
            let status = status.get();
            let classes = if status == TraceStatus::Running {
                LINE_RUNNING
            } else {
                status.line()
            };
            Some(crate::cn::cn([LINE, classes]))
        })
        .on_press(move |_: &()| cx.emit(TraceLineEvent::Press))
        .child(props.children)
}

/// The icon slot of a line.
#[component]
pub fn TraceIcon(props: TracePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    // Its child is a `Text`'s content, never a view's.
    view()
        .app_class(Some(SharedString::from(ICON)))
        .child(text("").child(props.children))
}

/// The running status of the line a part belongs to.
#[derive(Clone, Copy)]
struct TraceLineContext {
    status: Prop<TraceStatus>,
}

/// Characters a running title streams per lattice tick.
const STREAM_CHARS: u32 = 3;

/// What a line says it is doing or did.
#[component]
pub fn TraceTitle(props: TraceTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    let status = use_context::<TraceLineContext>().map(|context| context.status);
    let initial_running =
        status.is_some_and(|status| status.get_untracked() == TraceStatus::Running);
    let typed = signal(if initial_running { 0 } else { u32::MAX });
    let run = TickRun::new();
    let blink = Blink::new();
    let last = stored(status.map_or(TraceStatus::Done, |status| status.get_untracked()));
    let first = stored(true);
    if let Some(status) = status {
        effect(move || {
            let now = status.get();
            let was = last.replace(now);
            let running = now == TraceStatus::Running;
            blink.arm(running, true);
            if running && (first.replace(false) || was != TraceStatus::Running) {
                let full = title
                    .get_untracked()
                    .map_or(0, |value| value.chars().count() as u32);
                let ticks = full.div_ceil(STREAM_CHARS);
                let active = motion_active(true);
                run.play(active, ticks, move |elapsed| {
                    typed.set((elapsed * STREAM_CHARS).min(full));
                });
            } else if !running {
                first.replace(false);
                run.stop();
                untracked(|| typed.set(u32::MAX));
            }
        });
    }
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            let value = title.get()?;
            let Some(status) = status else {
                return Some(text(value).into_element());
            };
            if status.get() != TraceStatus::Running {
                return Some(text(value).into_element());
            }
            let full = value.chars().count() as u32;
            let shown = typed.get().min(full) as usize;
            let prefix: String = value.chars().take(shown).collect();
            let mut line = text(prefix);
            if motion_active(true) && blink.lit() {
                line = line
                    .child(text("█").app_class(Some(SharedString::from("text-accent-foreground"))));
            }
            Some(line.into_element())
        }))
        .child(props.children)
}

/// A quieter note after the title: a duration, a count.
#[component]
pub fn TraceDescription(props: TracePartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    // Its child is a `Text`'s content, never a view's.
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(text("").child(props.children))
}

/// A line and the content it opens onto.
#[component]
pub fn TraceCollapsible(
    props: TraceCollapsibleProps,
    cx: Scope<TraceCollapsibleEvent>,
) -> impl IntoElement {
    let state = OpenContext::new(props.open, props.default_open, move |open| {
        cx.emit(TraceCollapsibleEvent::OpenChange(open))
    });
    let state = if props.summary.get_untracked().is_some() {
        state.force_when(move || props.status.get() == TraceStatus::Error)
    } else {
        state
    };
    let state = state.provide();
    let blink = Blink::new();
    effect(move || {
        let running = props.summary.get().is_some()
            && props.status.get() == TraceStatus::Running
            && motion_active(true);
        blink.arm(running, true);
    });
    let header_state = state.clone();
    let toggle_state = state;
    view()
        .flex_col()
        .child(dynamic(move || {
            let summary = props.summary.get()?;
            let status = props.status.get();
            let open = header_state.get();
            let count = props.count.get();
            let duration = props.duration.get();
            let blink_on = motion_active(true) && blink.lit();
            let (mark, mark_class) = match status {
                TraceStatus::Running => (
                    if motion_active(true) {
                        if blink_on { "●" } else { "○" }
                    } else {
                        "◐"
                    },
                    GROUP_MARK_RUNNING,
                ),
                TraceStatus::Done => ("●", GROUP_MARK_DONE),
                TraceStatus::Error => ("[!]", GROUP_MARK_ERROR),
                TraceStatus::Pending => ("[~]", GROUP_MARK_PENDING),
            };
            let status_word = match status {
                TraceStatus::Running => "running",
                TraceStatus::Done => "done",
                TraceStatus::Error => "failed",
                TraceStatus::Pending => "pending",
            };
            let mut spoken = format!("{summary}, {status_word}");
            if let Some(count) = count {
                spoken.push_str(&format!(", {count} steps"));
            }
            if let Some(duration) = duration.as_ref() {
                spoken.push_str(&format!(", {duration}"));
            }
            let expand_state = header_state.clone();
            let press_state = toggle_state.clone();
            let mut row = view()
                .role(AccessibilityRole::Button)
                .label(spoken)
                .focusable(true)
                .cursor_pointer()
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(expand_state.get()),
                    disabled: props.status.get() == TraceStatus::Error,
                    ..AccessibilityState::default()
                })
                .app_class(Some(SharedString::from(GROUP_HEADER)))
                .on_press(move |_: &()| {
                    if untracked(|| props.status.get()) != TraceStatus::Error {
                        let current = press_state.get();
                        press_state.set(!current);
                    }
                })
                .child(
                    text(if open { "▾" } else { "▸" })
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(GROUP_CHEVRON))),
                )
                .child(text(summary).app_class(Some(SharedString::from(GROUP_SUMMARY))));
            if let Some(count) = count {
                row = row.child(
                    text(format!("{count} steps")).app_class(Some(SharedString::from(GROUP_META))),
                );
            }
            if let Some(duration) = duration {
                row = row.child(text(duration).app_class(Some(SharedString::from(GROUP_META))));
            }
            Some(
                row.child(
                    text(mark)
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(mark_class))),
                )
                .into_element(),
            )
        }))
        .child(props.children)
        .into_element()
}

/// Props for [`TraceTriggerRow`] used inside [`TraceCollapsible`].
pub type TraceTriggerRowProps = TraceCollapsibleTriggerProps;

/// The pressable row that opens a collapsible line.
#[component]
pub fn TraceCollapsibleTrigger(
    props: TraceCollapsibleTriggerProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let state = OpenContext::of("TraceCollapsibleTrigger");
    let read = {
        let state = state.clone();
        move || state.get()
    };
    let toggle = {
        let state = state.clone();
        move || state.set(!state.get())
    };
    let chevron_state = state.clone();
    view()
        .role(AccessibilityRole::Button)
        .disabled(props.disabled)
        .optional_label(props.accessibility_label)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(read()),
            ..AccessibilityState::default()
        })
        .app_class(Some(SharedString::from(TRIGGER)))
        .on_press(move |_: &()| toggle())
        .child(props.children)
        .child(dynamic(move || {
            let open = chevron_state.get();
            if Dialect::current().has_pixel() {
                if open {
                    view()
                        .app_class(Some(SharedString::from("text-accent-foreground")))
                        .child(pixel_icon_inline(
                            "chevron-down",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        ))
                        .into_element()
                } else {
                    pixel_icon_inline("chevron-right", PixelIconSize::Xs, PixelIconTone::Muted)
                }
            } else {
                text(if open { "▾" } else { "▸" })
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(GROUP_CHEVRON)))
                    .into_element()
            }
        }))
}

/// The panel under the line; a string child is muted text.
#[component]
pub fn TraceCollapsibleContent(
    props: TraceCollapsibleContentProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let state = OpenContext::of("TraceCollapsibleContent");
    when(
        move || state.get(),
        move || {
            view()
                .app_class(Some(SharedString::from(CONTENT)))
                .child(props.children)
        },
    )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Trace>();
    registry.register::<TraceLine>();
    registry.register::<TraceIcon>();
    registry.register::<TraceTitle>();
    registry.register::<TraceDescription>();
    registry.register::<TraceCollapsible>();
    registry.register::<TraceCollapsibleTrigger>();
    registry.register::<TraceCollapsibleContent>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            super::ROOT,
            super::LINE,
            super::LINE_PENDING,
            super::LINE_RUNNING,
            super::LINE_ERROR,
            super::ICON,
            super::TITLE,
            super::DESCRIPTION,
            super::TRIGGER,
            super::CONTENT,
            super::GROUP_HEADER,
            super::GROUP_CHEVRON,
            super::GROUP_SUMMARY,
            super::GROUP_META,
            super::GROUP_MARK_RUNNING,
            super::GROUP_MARK_DONE,
            super::GROUP_MARK_ERROR,
            super::GROUP_MARK_PENDING,
            "text-accent-foreground",
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
