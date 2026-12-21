//! A keybinding row that captures a shortcut, names conflicts, resets to the
//! default and formats modifiers for the host's platform.

use nsh_core::KeyCapture;
use nsh_core::keymap::Modifiers;
use nsh_core::prelude::*;

use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Blink, motion_active};
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-1 border-b border-border py-1.5 \
    font-mono text-foreground";
const ROOT_OFF: &str = "flex w-full min-w-0 flex-col gap-1 border-b border-border py-1.5 \
    font-mono text-muted-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const ACTION: &str = "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const COMBO: &str = "inline-flex shrink-0 flex-row flex-wrap items-center gap-1";
const UNASSIGNED: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const ACTIONS: &str = "inline-flex shrink-0 flex-row items-center gap-1";
const RECORD_BOX: &str = "flex h-8 min-w-[200px] flex-1 cursor-text flex-row items-center gap-2 \
    border border-input bg-card px-2 font-mono text-[13px] text-foreground \
    focus-visible:border-primary focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const WAIT: &str = "inline-flex shrink-0 flex-row items-center gap-1.5 font-mono text-[13px] \
    font-bold text-accent-foreground";
const PULSE: &str = "size-1.5 shrink-0 bg-primary";
const PULSE_OFF: &str = "size-1.5 shrink-0 bg-transparent";
const CONFLICT: &str = "min-w-0 font-mono text-[11px] font-bold text-destructive";
const INVALID: &str = "min-w-0 font-mono text-[11px] font-bold text-destructive";
const DISABLED_REASON: &str = "min-w-0 font-mono text-[11px] text-muted-foreground";

/// The platform whose modifier keys are displayed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ShortcutPlatform {
    /// Linux and Windows: `Ctrl`, `Alt`, `Shift`.
    #[default]
    Linux,
    /// macOS: `⌘`, `⌥`, `⇧`, `⌃`.
    Mac,
    /// Windows: `Ctrl`, `Alt`, `Shift`, `Win`.
    Windows,
}

/// One existing binding, used to name conflicts.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ShortcutBinding {
    /// Stable identifier; the current row's id is skipped when detecting
    /// conflicts.
    pub id: SharedString,
    /// Human action name (`Open command palette`).
    pub action: SharedString,
    /// Canonical or display combo (`Ctrl+K`, `⌘K`).
    pub combo: SharedString,
}

impl ShortcutBinding {
    /// A binding for an action.
    pub fn new(
        id: impl Into<SharedString>,
        action: impl Into<SharedString>,
        combo: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            action: action.into(),
            combo: combo.into(),
        }
    }
}

/// Props for [`ShortcutRecorder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShortcutRecorderProps {
    /// Stable row identifier reported by events.
    pub id: Prop<SharedString>,
    /// Action name shown on the row.
    pub action: Prop<SharedString>,
    /// Controlled current combo.
    pub combo: Prop<Option<SharedString>>,
    /// Combo restored by the reset action.
    pub default_combo: Prop<Option<SharedString>>,
    /// Platform used for modifier display and normalization.
    #[prop(default)]
    pub platform: Prop<ShortcutPlatform>,
    /// All bindings; the component names which action a new combo collides
    /// with.
    #[prop(default)]
    pub bindings: Prop<Vec<ShortcutBinding>>,
    /// An explicit conflict action name from the host.
    pub conflict: Prop<Option<SharedString>>,
    /// Blocks recording and resetting.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the row is disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Spoken name for the recorder.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ShortcutRecorder`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShortcutRecorderEvent {
    /// A combo was captured; `conflict` names the action that already uses it.
    #[args(id, combo, conflict)]
    Capture(SharedString, SharedString, Option<SharedString>),
    /// Reset to `default_combo` was requested for the row.
    #[args(id)]
    Reset(SharedString),
    /// Recording was cancelled with Escape or blur.
    #[args(id)]
    Cancel(SharedString),
}

fn is_modifier_key(key: &str) -> bool {
    matches!(
        key,
        "Shift"
            | "ShiftLeft"
            | "ShiftRight"
            | "Control"
            | "ControlLeft"
            | "ControlRight"
            | "Alt"
            | "AltLeft"
            | "AltRight"
            | "Meta"
            | "MetaLeft"
            | "MetaRight"
            | "AltGraph"
            | "CapsLock"
            | "OS"
            | "Super"
            | "Command"
            | "Fn"
    )
}

fn normalize_main_key(key: &str) -> Option<String> {
    let trimmed = key.trim();
    if trimmed.is_empty() || is_modifier_key(trimmed) {
        return None;
    }
    let lower = trimmed.to_lowercase();
    let mapped = match lower.as_str() {
        " " | "space" | "spacebar" => "Space",
        "arrowup" | "up" => "Up",
        "arrowdown" | "down" => "Down",
        "arrowleft" | "left" => "Left",
        "arrowright" | "right" => "Right",
        "escape" | "esc" => "Esc",
        "backspace" => "Backspace",
        "delete" | "del" => "Delete",
        "enter" | "return" => "Enter",
        "tab" => "Tab",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        "+" | "plus" => "Plus",
        "-" | "minus" => "Minus",
        "=" | "equals" => "Equals",
        "," | "comma" => "Comma",
        "." | "period" => "Period",
        "/" | "slash" => "Slash",
        "\\" | "backslash" => "Backslash",
        "`" | "backtick" => "Backtick",
        "[" | "bracketleft" => "BracketLeft",
        "]" | "bracketright" => "BracketRight",
        other => {
            let mut chars = other.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                return Some(ch.to_uppercase().collect());
            }
            return Some(trimmed.to_owned());
        }
    };
    Some(mapped.to_owned())
}

fn modifier_tokens(modifiers: Modifiers, platform: ShortcutPlatform) -> Vec<&'static str> {
    let mut tokens = Vec::new();
    match platform {
        ShortcutPlatform::Mac => {
            if modifiers.cmd {
                tokens.push("Mod");
            }
            if modifiers.ctrl {
                tokens.push("Ctrl");
            }
        }
        ShortcutPlatform::Linux | ShortcutPlatform::Windows => {
            if modifiers.ctrl {
                tokens.push("Mod");
            }
            if modifiers.cmd {
                tokens.push("Meta");
            }
        }
    }
    if modifiers.alt {
        tokens.push("Alt");
    }
    if modifiers.shift {
        tokens.push("Shift");
    }
    tokens
}

fn combo_from_parts(tokens: &[&str], main: &str) -> String {
    let mut out = String::new();
    for token in tokens {
        if !out.is_empty() {
            out.push('+');
        }
        out.push_str(token);
    }
    if !out.is_empty() {
        out.push('+');
    }
    out.push_str(main);
    out
}

/// Canonicalizes a combo for conflict comparison.
fn canonical_combo(combo: &str, platform: ShortcutPlatform) -> String {
    let mut mod_token = false;
    let mut ctrl = false;
    let mut meta = false;
    let mut alt = false;
    let mut shift = false;
    let mut main: Option<String> = None;
    for part in combo.split('+') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        match part.to_lowercase().as_str() {
            "mod" => mod_token = true,
            "ctrl" | "control" | "⌃" => ctrl = true,
            "cmd" | "command" | "⌘" | "meta" | "super" | "win" => meta = true,
            "alt" | "option" | "opt" | "⌥" => alt = true,
            "shift" | "⇧" => shift = true,
            other => {
                if let Some(normalized) = normalize_main_key(other) {
                    main = Some(normalized);
                }
            }
        }
    }
    let mut tokens: Vec<&str> = Vec::new();
    match platform {
        ShortcutPlatform::Mac => {
            if mod_token || meta {
                tokens.push("Mod");
            }
            if ctrl {
                tokens.push("Ctrl");
            }
        }
        ShortcutPlatform::Linux | ShortcutPlatform::Windows => {
            if mod_token || ctrl {
                tokens.push("Mod");
            }
            if meta {
                tokens.push("Meta");
            }
        }
    }
    if alt {
        tokens.push("Alt");
    }
    if shift {
        tokens.push("Shift");
    }
    combo_from_parts(&tokens, main.as_deref().unwrap_or(""))
        .trim_end_matches('+')
        .to_owned()
}

fn display_token(token: &str, platform: ShortcutPlatform) -> String {
    match (token, platform) {
        ("Mod", ShortcutPlatform::Mac) => "⌘".to_owned(),
        ("Mod", ShortcutPlatform::Linux | ShortcutPlatform::Windows) => "Ctrl".to_owned(),
        ("Ctrl", ShortcutPlatform::Mac) => "⌃".to_owned(),
        ("Ctrl", ShortcutPlatform::Linux | ShortcutPlatform::Windows) => "Ctrl".to_owned(),
        ("Meta", ShortcutPlatform::Mac) => "⌘".to_owned(),
        ("Meta", ShortcutPlatform::Windows) => "Win".to_owned(),
        ("Meta", ShortcutPlatform::Linux) => "Super".to_owned(),
        ("Alt", ShortcutPlatform::Mac) => "⌥".to_owned(),
        ("Alt", _) => "Alt".to_owned(),
        ("Shift", ShortcutPlatform::Mac) => "⇧".to_owned(),
        ("Shift", _) => "Shift".to_owned(),
        ("Up", _) => "↑".to_owned(),
        ("Down", _) => "↓".to_owned(),
        ("Left", _) => "←".to_owned(),
        ("Right", _) => "→".to_owned(),
        ("Plus", _) => "+".to_owned(),
        ("Minus", _) => "-".to_owned(),
        ("Equals", _) => "=".to_owned(),
        ("Comma", _) => ",".to_owned(),
        ("Period", _) => ".".to_owned(),
        ("Slash", _) => "/".to_owned(),
        ("Backslash", _) => "\\".to_owned(),
        ("Backtick", _) => "`".to_owned(),
        ("BracketLeft", _) => "[".to_owned(),
        ("BracketRight", _) => "]".to_owned(),
        ("Backspace", _) => "⌫".to_owned(),
        ("Delete", _) => "Del".to_owned(),
        (other, _) => other.to_owned(),
    }
}

fn display_tokens(combo: &str, platform: ShortcutPlatform) -> Vec<String> {
    canonical_combo(combo, platform)
        .split('+')
        .filter(|part| !part.trim().is_empty())
        .map(|part| display_token(part.trim(), platform))
        .collect()
}

fn find_conflict(
    bindings: &[ShortcutBinding],
    self_id: &str,
    combo: &str,
    platform: ShortcutPlatform,
) -> Option<SharedString> {
    let wanted = canonical_combo(combo, platform);
    if wanted.is_empty() || wanted.ends_with('+') {
        return None;
    }
    bindings
        .iter()
        .find(|binding| {
            binding.id.as_str() != self_id
                && canonical_combo(binding.combo.as_str(), platform) == wanted
        })
        .map(|binding| binding.action.clone())
}

/// A row that records, displays and resets one keyboard shortcut.
#[component]
pub fn ShortcutRecorder(
    props: ShortcutRecorderProps,
    cx: Scope<ShortcutRecorderEvent>,
) -> impl IntoElement {
    let recording = signal(false);
    let invalid = signal(Option::<SharedString>::None);
    let own_combo = signal(props.default_combo.get_untracked());
    let current_combo = computed(move || props.combo.get().or_else(|| own_combo.get()));
    let recorder_ref = element_ref();
    let record_ref = element_ref();
    let blink = Blink::new();
    effect(move || {
        blink.arm(recording.get(), motion_active(true));
    });
    let current_conflict = computed(move || {
        if let Some(conflict) = props.conflict.get() {
            return Some(conflict);
        }
        let combo = current_combo.get()?;
        if combo.is_empty() {
            return None;
        }
        find_conflict(
            &props.bindings.get(),
            props.id.get().as_str(),
            combo.as_str(),
            props.platform.get(),
        )
    });
    let start_recording = move || {
        if props.disabled.get_untracked() {
            return;
        }
        untracked(|| {
            invalid.set(None);
            recording.set(true);
        });
        nsh_core::element::after_render(move || recorder_ref.focus());
    };
    let cancel = move || {
        if !untracked(|| recording.get()) {
            return;
        }
        untracked(|| {
            recording.set(false);
            invalid.set(None);
        });
        cx.emit(ShortcutRecorderEvent::Cancel(props.id.get_untracked()));
        nsh_core::element::after_render(move || record_ref.focus());
    };
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| props.action.get())
        })
        .app_class(Some(SharedString::from("flex w-full min-w-0")))
        .child(dynamic(move || {
            let is_recording = recording.get();
            let disabled = props.disabled.get();
            let platform = props.platform.get();
            let action = props.action.get();
            let combo = current_combo.get();
            let default_combo = props.default_combo.get();
            let conflict = current_conflict.get();
            let terminal = !Dialect::current().has_pixel();
            let mut row = view().app_class(Some(SharedString::from(ROW)));
            row = row.child(
                text(action.clone()).app_class(Some(SharedString::from(ACTION))),
            );
            if is_recording {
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
                let cancel_button = button()
                    .label(Some(SharedString::from("Cancel")))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_press(cancel);
                let recorder = view()
                    .role(AccessibilityRole::Button)
                    .label(format!(
                        "Recording shortcut for {action}. Press a key combination, or Escape to cancel."
                    ))
                    .focusable(true)
                    .element_ref(&recorder_ref)
                    .capture_keys(move || {
                        if recording.get() {
                            KeyCapture::All
                        } else {
                            KeyCapture::None
                        }
                    })
                    .app_class(Some(SharedString::from(RECORD_BOX)))
                    .on_key_down(move |event: &KeyEvent| {
                        if event.is_composing {
                            return;
                        }
                        let key = event.key.as_str();
                        if key == "Escape" {
                            cancel();
                            return;
                        }
                        if is_modifier_key(key) {
                            untracked(|| invalid.set(Some(SharedString::from("Needs a main key"))));
                            return;
                        }
                        let Some(main) = normalize_main_key(key) else {
                            return;
                        };
                        let tokens = modifier_tokens(event.modifiers, platform);
                        let captured = combo_from_parts(&tokens, &main);
                        let conflict = find_conflict(
                            &props.bindings.get_untracked(),
                            props.id.get_untracked().as_str(),
                            &captured,
                            platform,
                        );
                        untracked(|| {
                            recording.set(false);
                            invalid.set(None);
                            if props.combo.get_untracked().is_none() {
                                own_combo.set(Some(SharedString::from(captured.clone())));
                            }
                        });
                        cx.emit(ShortcutRecorderEvent::Capture(
                            props.id.get_untracked(),
                            SharedString::from(captured),
                            conflict,
                        ));
                        nsh_core::element::after_render(move || record_ref.focus());
                    })
                    .on_blur(move || {
                        if untracked(|| recording.get()) {
                            untracked(|| {
                                recording.set(false);
                                invalid.set(None);
                            });
                            cx.emit(ShortcutRecorderEvent::Cancel(props.id.get_untracked()));
                        }
                    })
                    .child(pulse)
                    .child(
                        view()
                            .app_class(Some(SharedString::from(WAIT)))
                            .child(text("[~]"))
                            .child(text("Waiting for keys...")),
                    )
                    .child(kbd().label(Some(SharedString::from("Esc"))));
                row = row.child(recorder).child(cancel_button);
            } else {
                let mut combo_row = view().app_class(Some(SharedString::from(COMBO)));
                match combo.as_ref().filter(|value| !value.is_empty()) {
                    Some(combo) => {
                        for token in display_tokens(combo.as_str(), platform) {
                            combo_row = combo_row.child(kbd().label(Some(SharedString::from(token))));
                        }
                    }
                    None => {
                        combo_row = combo_row.child(
                            text("Unassigned")
                                .app_class(Some(SharedString::from(UNASSIGNED))),
                        );
                    }
                }
                let record_for_press = start_recording;
                let record_button = button()
                    .label(Some(SharedString::from("Record")))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .disabled(disabled)
                    .accessibility_label(Some(SharedString::from(format!(
                        "Record shortcut for {action}"
                    ))))
                    .on_press(record_for_press);
                let mut actions = view()
                    .app_class(Some(SharedString::from(ACTIONS)))
                    .child(record_button);
                let can_reset = default_combo.as_ref().is_some_and(|default| {
                    let default_canonical = canonical_combo(default.as_str(), platform);
                    combo
                        .as_ref()
                        .map(|value| canonical_combo(value.as_str(), platform))
                        .as_deref()
                        != Some(default_canonical.as_str())
                });
                if can_reset {
                    let reset_id = props.id.get_untracked();
                    let reset_default = default_combo.clone();
                    let reset_label = if terminal {
                        button()
                            .label(Some(SharedString::from("Reset")))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .disabled(disabled)
                            .accessibility_label(Some(SharedString::from(format!(
                                "Reset {action} to its default shortcut"
                            ))))
                            .on_press(move || {
                                if props.combo.get_untracked().is_none() {
                                    untracked(|| own_combo.set(reset_default.clone()));
                                }
                                cx.emit(ShortcutRecorderEvent::Reset(reset_id.clone()));
                            })
                    } else {
                        button()
                            .label(Some(SharedString::from("Reset")))
                            .icon(Some(SharedString::from("undo")))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .disabled(disabled)
                            .accessibility_label(Some(SharedString::from(format!(
                                "Reset {action} to its default shortcut"
                            ))))
                            .on_press(move || {
                                if props.combo.get_untracked().is_none() {
                                    untracked(|| own_combo.set(reset_default.clone()));
                                }
                                cx.emit(ShortcutRecorderEvent::Reset(reset_id.clone()));
                            })
                    };
                    actions = actions.child(reset_label);
                }
                row = row.child(combo_row).child(actions);
            }
            let mut root = view()
                .app_class(Some(SharedString::from(if disabled {
                    ROOT_OFF
                } else {
                    ROOT
                })))
                .child(row);
            if let Some(message) = invalid.get() {
                root = root.child(
                    text(format!("[!] {message}"))
                        .app_class(Some(SharedString::from(INVALID))),
                );
            } else if let Some(conflict) = conflict {
                root = root.child(
                    text(format!("[!] Conflicts with \"{conflict}\""))
                        .app_class(Some(SharedString::from(CONFLICT))),
                );
            } else if disabled {
                root = root.child(
                    text(format!(
                        "[i] {}",
                        props
                            .disabled_reason
                            .get()
                            .unwrap_or_else(|| SharedString::from("Shortcut is locked"))
                    ))
                    .app_class(Some(SharedString::from(DISABLED_REASON))),
                );
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ShortcutRecorder>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROOT_OFF,
            ROW,
            ACTION,
            COMBO,
            UNASSIGNED,
            ACTIONS,
            RECORD_BOX,
            WAIT,
            PULSE,
            PULSE_OFF,
            CONFLICT,
            INVALID,
            DISABLED_REASON,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn combos_normalize_and_display_by_platform() {
        let mods = Modifiers {
            ctrl: true,
            shift: true,
            ..Modifiers::default()
        };
        let tokens = modifier_tokens(mods, ShortcutPlatform::Linux);
        assert_eq!(combo_from_parts(&tokens, "K"), "Mod+Shift+K");
        assert_eq!(
            canonical_combo("Ctrl+Shift+K", ShortcutPlatform::Linux),
            canonical_combo("Mod+Shift+K", ShortcutPlatform::Linux)
        );
        assert_eq!(
            display_tokens("Mod+Shift+K", ShortcutPlatform::Linux),
            vec!["Ctrl", "Shift", "K"]
        );
        assert_eq!(
            display_tokens("Mod+Shift+K", ShortcutPlatform::Mac),
            vec!["⌘", "⇧", "K"]
        );
    }

    #[test]
    fn conflicts_name_the_other_action() {
        let bindings = vec![
            ShortcutBinding::new("palette", "Open command palette", "Ctrl+K"),
            ShortcutBinding::new("settings", "Open settings", "Mod+,"),
        ];
        assert_eq!(
            find_conflict(&bindings, "other", "Mod+K", ShortcutPlatform::Linux),
            Some(SharedString::from("Open command palette"))
        );
        assert_eq!(
            find_conflict(&bindings, "palette", "Mod+K", ShortcutPlatform::Linux),
            None
        );
    }
}
