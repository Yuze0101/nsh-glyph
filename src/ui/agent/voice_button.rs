//! A voice-input control that reflects recording, transcription and failures
//! without pretending to own a microphone or a speech model.

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_core::time::unix_ms;

use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Blink, FRAME_INTERVAL, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "inline-flex max-w-full flex-row flex-wrap items-center gap-2 \
    font-mono text-xs text-foreground";
const STATUS_ROW: &str = "inline-flex min-w-0 flex-row flex-wrap items-center gap-1.5";
const RECORDING: &str = "inline-flex shrink-0 flex-row items-center gap-1.5 font-mono text-xs \
    font-bold tabular-nums text-foreground";
const RECORDING_MARK: &str = "shrink-0 font-mono text-xs font-bold text-primary";
const TIMER: &str = "font-mono text-xs font-bold tabular-nums text-foreground";
const PULSE: &str = "size-1.5 shrink-0 bg-primary";
const PULSE_OFF: &str = "size-1.5 shrink-0 bg-transparent";
const WAVE: &str = "inline-flex h-4 shrink-0 flex-row items-center gap-0.5";
const WAVE_BAR: &str = "w-0.5 shrink-0 bg-primary";
const HINT: &str = "min-w-0 truncate font-mono text-[11px] text-muted-foreground";
const STATUS_OK: &str = "inline-flex shrink-0 items-center gap-1 font-mono text-xs font-bold \
    text-primary";
const STATUS_WARN: &str = "inline-flex shrink-0 items-center gap-1.5 font-mono text-xs \
    text-muted-foreground";
const STATUS_BAD: &str = "inline-flex min-w-0 flex-wrap items-center gap-2 font-mono text-xs \
    font-bold text-destructive";
const STATUS_OFF: &str = "inline-flex min-w-0 flex-wrap items-center gap-2 font-mono text-xs \
    text-muted-foreground";
const REASON_MUTED: &str = "min-w-0 font-mono text-[11px] text-muted-foreground";
const SQUARE_DISABLED: &str = "inline-flex size-7 shrink-0 items-center justify-center \
    border border-border bg-card text-muted-foreground opacity-40";
const PRIMARY_BUTTON: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center \
    justify-center gap-1.5 border border-border bg-card px-2.5 font-mono text-xs font-bold \
    text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PRIMARY_BUTTON_ON: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center \
    justify-center gap-1.5 border border-foreground bg-foreground px-2.5 font-mono text-xs \
    font-bold text-background hover:border-primary hover:bg-primary hover:text-primary-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const PRIMARY_BUTTON_DISABLED: &str = "inline-flex h-8 shrink-0 items-center justify-center \
    gap-1.5 border border-border bg-card px-2.5 font-mono text-xs font-bold \
    text-muted-foreground opacity-40";

/// The lifecycle state of a [`VoiceButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum VoiceStatus {
    /// Ready to start recording.
    #[default]
    Idle,
    /// Capturing audio; the host owns the real stream.
    Recording,
    /// Waiting for the host's speech-to-text result.
    Transcribing,
    /// The transcript was delivered and filled into the composer.
    Complete,
    /// Transcription or capture failed; show a reason and retry.
    Error,
    /// No microphone, permission denied, or the host provides no voice.
    Unavailable,
    /// The host is busy and cannot accept voice input.
    Busy,
}

/// How the main control starts and stops a recording.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum VoiceActivation {
    /// Pressing the control toggles recording.
    #[default]
    Toggle,
    /// Holding the pointer down records; releasing stops.
    Hold,
}

/// Props for [`VoiceButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VoiceButtonProps {
    /// The voice lifecycle state.
    #[prop(default)]
    pub status: Prop<VoiceStatus>,
    /// Toggle or hold-to-talk behavior.
    #[prop(default)]
    pub activation: Prop<VoiceActivation>,
    /// A concrete reason for `Error`, `Unavailable`, `Busy` or host disable.
    pub reason: Prop<Option<SharedString>>,
    /// Host-level disable; the reason is still shown.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the host disabled the button.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Audio levels from 0 to 1, oldest first; empty uses a stepped mock wave.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Controlled elapsed recording time in milliseconds.
    pub elapsed_ms: Prop<Option<f64>>,
    /// Spoken name for the control.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`VoiceButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VoiceButtonEvent {
    /// Start recording; the host opens the microphone and sets `Recording`.
    Start,
    /// Stop recording; the host transcribes and sets `Transcribing`.
    Stop,
    /// Escape or Cancel stopped the flow with no transcript.
    Cancel,
    /// Retry after an error.
    Retry,
}

const WAVE_PATTERN: [f32; 10] = [0.25, 0.62, 0.38, 0.88, 0.5, 1.0, 0.42, 0.72, 0.3, 0.55];

fn format_timer(ms: f64) -> String {
    let seconds = (ms.max(0.0) / 1000.0).floor() as u64;
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn wave_levels(levels: &[f32], phase: u32) -> Vec<f32> {
    if !levels.is_empty() {
        let start = levels.len().saturating_sub(10);
        levels[start..]
            .iter()
            .map(|level| level.clamp(0.08, 1.0))
            .collect()
    } else {
        (0..10)
            .map(|index| WAVE_PATTERN[(index + phase as usize * 3) % WAVE_PATTERN.len()])
            .collect()
    }
}

fn unavailable_reason(props: &VoiceButtonProps, status: VoiceStatus) -> SharedString {
    if let Some(reason) = props.reason.get() {
        return reason;
    }
    match status {
        VoiceStatus::Error => SharedString::from("Transcription failed"),
        VoiceStatus::Unavailable => SharedString::from("Voice input is not available"),
        VoiceStatus::Busy => SharedString::from("Voice input is busy"),
        _ => props
            .disabled_reason
            .get()
            .unwrap_or_else(|| SharedString::from("Voice input is disabled")),
    }
}

struct PrimarySpec {
    terminal: bool,
    recording: bool,
    icon: &'static str,
    label: SharedString,
    spoken: SharedString,
}

fn primary_control(
    spec: PrimarySpec,
    on_down: impl Fn() + 'static,
    on_up: impl Fn() + 'static,
    on_activate: impl Fn(bool) + 'static,
) -> AnyElement {
    let PrimarySpec {
        terminal,
        recording,
        icon,
        label,
        spoken,
    } = spec;
    let mut control = view()
        .role(AccessibilityRole::Button)
        .label(spoken)
        .focusable(true)
        .app_class(Some(SharedString::from(if recording {
            PRIMARY_BUTTON_ON
        } else {
            PRIMARY_BUTTON
        })))
        .on_press_down(move |_: &PressEvent| on_down())
        .on_press_up(move |_: &PressEvent| on_up())
        .on_press(move |event: &PressEvent| on_activate(event.clicks == 0));
    if !terminal {
        control = control.child(pixel_icon_inline(
            icon,
            PixelIconSize::Sm,
            PixelIconTone::Inherit,
        ));
    }
    control.child(text(label)).into_element()
}

/// A square voice input button with recording, transcription and failure states.
#[component]
pub fn VoiceButton(props: VoiceButtonProps, cx: Scope<VoiceButtonEvent>) -> impl IntoElement {
    let blink = Blink::new();
    let recording_start = signal(unix_ms());
    let now = signal(unix_ms());
    let phase = signal(0u32);
    let last_status = stored(VoiceStatus::Idle);
    effect(move || {
        let status = props.status.get();
        let before = last_status.replace(status);
        if status == VoiceStatus::Recording && before != VoiceStatus::Recording {
            untracked(|| recording_start.set(unix_ms()));
        }
        blink.arm(status == VoiceStatus::Recording, true);
        if status == VoiceStatus::Recording && props.elapsed_ms.get().is_none() {
            let task = set_interval(Duration::from_millis(250), move || {
                untracked(|| now.set(unix_ms()));
            });
            cleanup(move || task.cancel());
        } else if status != VoiceStatus::Recording {
            untracked(|| now.set(unix_ms()));
        }
    });
    effect(move || {
        let live = props.status.get() == VoiceStatus::Recording
            && props.levels.get().is_empty()
            && motion_active(true);
        if !live {
            untracked(|| phase.set(0));
            return;
        }
        let task = set_interval(FRAME_INTERVAL, move || {
            untracked(|| phase.update(|value| *value = value.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });
    let cancel = move || cx.emit(VoiceButtonEvent::Cancel);
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing || event.key.as_str() != "Escape" {
                return;
            }
            let status = untracked(|| props.status.get());
            if matches!(status, VoiceStatus::Recording | VoiceStatus::Transcribing) {
                cancel();
            }
        })
        .child(dynamic(move || {
            let status = props.status.get();
            let activation = props.activation.get();
            let disabled = props.disabled.get()
                || matches!(status, VoiceStatus::Unavailable | VoiceStatus::Busy);
            let terminal = !Dialect::current().has_pixel();
            let host_disabled = props.disabled.get();
            let body = match status {
                VoiceStatus::Idle => {
                    let is_hold = activation == VoiceActivation::Hold;
                    let label = if terminal {
                        SharedString::from("[mic] Speak")
                    } else {
                        SharedString::from("Speak")
                    };
                    let action = if disabled {
                        let mut control = view()
                            .role(AccessibilityRole::Button)
                            .label(format!(
                                "Voice input unavailable: {}",
                                unavailable_reason(&props, status)
                            ))
                            .disabled(true)
                            .focusable(false)
                            .accessibility_state(move || AccessibilityState {
                                disabled: true,
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(PRIMARY_BUTTON_DISABLED)));
                        if !terminal {
                            control = control.child(pixel_icon_inline(
                                "mic-off",
                                PixelIconSize::Sm,
                                PixelIconTone::Muted,
                            ));
                        }
                        control.child(text(label)).into_element()
                    } else {
                        primary_control(
                            PrimarySpec {
                                terminal,
                                recording: false,
                                icon: "mic",
                                label,
                                spoken: SharedString::from("Start voice input"),
                            },
                            move || {
                                if is_hold && untracked(|| props.status.get()) == VoiceStatus::Idle
                                {
                                    cx.emit(VoiceButtonEvent::Start);
                                }
                            },
                            move || {},
                            move |keyboard| {
                                if is_hold && !keyboard {
                                    return;
                                }
                                if untracked(|| props.status.get()) == VoiceStatus::Idle {
                                    cx.emit(VoiceButtonEvent::Start);
                                }
                            },
                        )
                    };
                    let hint = if disabled {
                        unavailable_reason(&props, status)
                    } else if activation == VoiceActivation::Hold {
                        SharedString::from("Hold to speak")
                    } else {
                        SharedString::from("Click to speak")
                    };
                    view()
                        .app_class(Some(SharedString::from(STATUS_ROW)))
                        .child(action)
                        .child(
                            text(if disabled {
                                format!("[!] {hint}")
                            } else {
                                hint.to_string()
                            })
                            .app_class(Some(SharedString::from(
                                if disabled { REASON_MUTED } else { HINT },
                            ))),
                        )
                        .into_element()
                }
                VoiceStatus::Recording => {
                    let is_hold = activation == VoiceActivation::Hold;
                    let timer = dynamic(move || {
                        let elapsed = props
                            .elapsed_ms
                            .get()
                            .unwrap_or_else(|| (now.get() - recording_start.get()).max(0.0));
                        Some(
                            text(format!("Recording {}", format_timer(elapsed)))
                                .app_class(Some(SharedString::from(TIMER)))
                                .into_element(),
                        )
                    });
                    let wave = dynamic(move || {
                        let bars = wave_levels(&props.levels.get(), phase.get());
                        let mut wave = view().app_class(Some(SharedString::from(WAVE)));
                        if !terminal {
                            for level in bars {
                                wave = wave.child(
                                    view()
                                        .app_class(Some(SharedString::from(WAVE_BAR)))
                                        .h(px(4.0 + level * 12.0)),
                                );
                            }
                        }
                        Some(wave.into_element())
                    });
                    let pulse = dynamic(move || {
                        Some(
                            view()
                                .app_class(Some(SharedString::from(if blink.lit() {
                                    PULSE
                                } else {
                                    PULSE_OFF
                                })))
                                .accessibility_elements_hidden(true)
                                .into_element(),
                        )
                    });
                    let stop_label = if terminal {
                        SharedString::from("[REC] Stop")
                    } else {
                        SharedString::from("Stop")
                    };
                    let cancel_button = button()
                        .label(Some(SharedString::from("Cancel")))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .accessibility_label(Some(SharedString::from("Cancel recording")))
                        .on_press(cancel);
                    let stop = primary_control(
                        PrimarySpec {
                            terminal,
                            recording: true,
                            icon: "stop",
                            label: stop_label,
                            spoken: SharedString::from("Stop recording"),
                        },
                        move || {},
                        move || {
                            if is_hold && untracked(|| props.status.get()) == VoiceStatus::Recording
                            {
                                cx.emit(VoiceButtonEvent::Stop);
                            }
                        },
                        move |keyboard| {
                            if is_hold && !keyboard {
                                return;
                            }
                            if untracked(|| props.status.get()) == VoiceStatus::Recording {
                                cx.emit(VoiceButtonEvent::Stop);
                            }
                        },
                    );
                    view()
                        .app_class(Some(SharedString::from(STATUS_ROW)))
                        .child(stop)
                        .child(
                            view()
                                .app_class(Some(SharedString::from(RECORDING)))
                                .child(pulse)
                                .child(
                                    text("[~]").app_class(Some(SharedString::from(RECORDING_MARK))),
                                )
                                .child(timer),
                        )
                        .child(wave)
                        .child(cancel_button)
                        .into_element()
                }
                VoiceStatus::Transcribing => {
                    let loader = if terminal {
                        text("[~]").into_element()
                    } else {
                        pixel_icon_inline("loader", PixelIconSize::Xs, PixelIconTone::Primary)
                    };
                    let cancel_button = button()
                        .label(Some(SharedString::from("Cancel")))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .on_press(cancel);
                    view()
                        .app_class(Some(SharedString::from(STATUS_WARN)))
                        .child(loader)
                        .child(text("Transcribing..."))
                        .child(cancel_button)
                        .into_element()
                }
                VoiceStatus::Complete => view()
                    .app_class(Some(SharedString::from(STATUS_OK)))
                    .child(text("[OK] Transcribed"))
                    .into_element(),
                VoiceStatus::Error => {
                    let reason = unavailable_reason(&props, status);
                    let retry = button()
                        .label(Some(SharedString::from("Retry")))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .on_press(move || cx.emit(VoiceButtonEvent::Retry));
                    view()
                        .app_class(Some(SharedString::from(STATUS_BAD)))
                        .child(text(format!("[!] {reason}")))
                        .child(retry)
                        .into_element()
                }
                VoiceStatus::Unavailable | VoiceStatus::Busy => {
                    let reason = unavailable_reason(&props, status);
                    let icon = if terminal {
                        text("[mic]").into_element()
                    } else {
                        pixel_icon_inline(
                            if host_disabled { "mic" } else { "mic-off" },
                            PixelIconSize::Sm,
                            PixelIconTone::Muted,
                        )
                    };
                    let label = if status == VoiceStatus::Busy {
                        "[~] Busy"
                    } else {
                        "Voice"
                    };
                    view()
                        .app_class(Some(SharedString::from(STATUS_ROW)))
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(format!("Voice input unavailable: {reason}"))
                                .disabled(true)
                                .focusable(false)
                                .accessibility_state(move || AccessibilityState {
                                    disabled: true,
                                    ..AccessibilityState::default()
                                })
                                .app_class(Some(SharedString::from(SQUARE_DISABLED)))
                                .child(icon),
                        )
                        .child(
                            view()
                                .app_class(Some(SharedString::from(STATUS_OFF)))
                                .child(text(label))
                                .child(
                                    text(format!("[!] {reason}"))
                                        .app_class(Some(SharedString::from(REASON_MUTED))),
                                ),
                        )
                        .into_element()
                }
            };
            Some(body)
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<VoiceButton>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            STATUS_ROW,
            RECORDING,
            RECORDING_MARK,
            TIMER,
            PULSE,
            PULSE_OFF,
            WAVE,
            WAVE_BAR,
            HINT,
            STATUS_OK,
            STATUS_WARN,
            STATUS_BAD,
            STATUS_OFF,
            REASON_MUTED,
            SQUARE_DISABLED,
            PRIMARY_BUTTON,
            PRIMARY_BUTTON_ON,
            PRIMARY_BUTTON_DISABLED,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn timers_and_wave_levels_are_bounded() {
        assert_eq!(format_timer(0.0), "00:00");
        assert_eq!(format_timer(7_400.0), "00:07");
        assert_eq!(format_timer(64_000.0), "01:04");
        assert_eq!(wave_levels(&[0.0, 2.0], 0), vec![0.08, 1.0]);
        assert_eq!(wave_levels(&[], 3).len(), 10);
    }
}
