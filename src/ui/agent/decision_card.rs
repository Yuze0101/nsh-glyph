//! A decision card with safe-option focus, a note field and 1-9/Enter/Esc keys.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::document::code_text::code_text;
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full min-w-0 flex-col border-l-2 bg-card font-mono text-foreground";
const TONE_NEUTRAL: &str = "border-l-foreground";
const TONE_CAUTION: &str = "border-l-primary";
const TONE_DANGER: &str = "border-l-destructive";
const HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const DOT: &str = "shrink-0 font-mono text-[13px] text-muted-foreground";
const DOT_ACTIVE: &str = "shrink-0 font-mono text-[13px] text-accent-foreground";
const DOT_DANGER: &str = "shrink-0 font-mono text-[13px] text-destructive";
const TITLE: &str = "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const BADGE: &str = "shrink-0 border border-border px-1.5 py-0.5 font-mono text-[11px] \
    font-bold text-muted-foreground";
const BADGE_DANGER: &str = "shrink-0 border border-destructive px-1.5 py-0.5 \
    font-mono text-[11px] font-bold text-destructive";
const CONTENT: &str = "flex min-w-0 flex-col gap-2 p-3";
const BODY: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const PREVIEW: &str = "min-w-0 bg-background px-2 py-1.5";
const OPTIONS: &str = "flex min-w-0 flex-row flex-wrap items-stretch gap-2 px-3";
const OPTION: &str = "flex min-h-8 min-w-0 max-w-full flex-auto cursor-pointer flex-row items-center \
    justify-center gap-1.5 rounded-none border px-2.5 py-1.5 font-mono text-[13px] font-bold \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground disabled:border-border";
const OPTION_LABEL: &str = "min-w-0 shrink truncate";
const OPTION_DEFAULT: &str = "border-border bg-card text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground";
const OPTION_PRIMARY: &str = "border-foreground bg-foreground text-background \
    hover:border-primary hover:bg-primary hover:text-primary-foreground";
const OPTION_OUTLINE: &str = "border-border bg-card text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground";
const OPTION_DESTRUCTIVE: &str = "border-destructive bg-card text-destructive \
    hover:bg-destructive hover:text-background";
const OPTION_GHOST: &str = "border-transparent bg-transparent text-muted-foreground \
    hover:border-border hover:bg-secondary hover:text-foreground";
const OPTION_PICKED: &str = "border-primary bg-secondary text-foreground";
const KEY: &str = "shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const KEY_DARK: &str = "shrink-0 font-mono text-[11px] font-bold text-background";
const PICKED: &str = "shrink-0 text-accent-foreground";
const NOTE: &str = "flex min-w-0 flex-col gap-1 px-3 pt-2";
const NOTE_LABEL: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const NOTE_FIELD: &str = "h-9 w-full min-w-0 max-w-full border border-input bg-card px-2 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center justify-between gap-2 \
    px-3 py-2";
const HINTS: &str = "flex min-w-0 flex-1 flex-row flex-wrap items-center gap-1.5 font-mono text-[11px] \
    text-muted-foreground";
const STATUS_OK: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_BAD: &str = "font-mono text-[11px] font-bold text-destructive";
const STATUS_QUIET: &str = "font-mono text-[11px] text-muted-foreground";

/// Visual risk tone of a [`DecisionCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DecisionTone {
    /// No special risk.
    #[default]
    Neutral,
    /// Reversible but worth reviewing.
    Caution,
    /// Irreversible, destructive or dangerous.
    Danger,
}

impl DecisionTone {
    fn border(self) -> &'static str {
        match self {
            DecisionTone::Neutral => TONE_NEUTRAL,
            DecisionTone::Caution => TONE_CAUTION,
            DecisionTone::Danger => TONE_DANGER,
        }
    }

    fn dot(self) -> &'static str {
        match self {
            DecisionTone::Neutral => DOT,
            DecisionTone::Caution => DOT_ACTIVE,
            DecisionTone::Danger => DOT_DANGER,
        }
    }

    fn default_badge(self) -> &'static str {
        match self {
            DecisionTone::Neutral => "[i] Decision",
            DecisionTone::Caution => "[~] Review",
            DecisionTone::Danger => "[!] Irreversible",
        }
    }
}

/// Lifecycle of a [`DecisionCard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DecisionStatus {
    /// Waiting for a choice.
    #[default]
    Pending,
    /// Submitting the choice to the host.
    Submitting,
    /// A choice was made.
    Decided,
    /// The decision can no longer be made.
    Expired,
}

/// Visual treatment of a [`DecisionOption`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DecisionOptionKind {
    /// A neutral outlined choice.
    #[default]
    Outline,
    /// The main action.
    Primary,
    /// An inked default action.
    Default,
    /// A destructive action.
    Destructive,
    /// A quiet text action.
    Ghost,
}

/// One choice in a [`DecisionCard`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DecisionOption {
    /// Stable choice identifier.
    pub id: SharedString,
    /// Visible button text.
    pub label: SharedString,
    /// Visual treatment.
    #[prop(default)]
    pub kind: DecisionOptionKind,
    /// Marks the safest choice for default focus and digit 1.
    #[prop(default)]
    pub safe: bool,
}

impl DecisionOption {
    /// A neutral option.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: DecisionOptionKind::Outline,
            safe: false,
        }
    }

    /// Sets the option's visual treatment.
    pub fn kind(mut self, kind: DecisionOptionKind) -> Self {
        self.kind = kind;
        self
    }

    /// Marks this as the safe default.
    pub fn safe(mut self) -> Self {
        self.safe = true;
        self
    }
}

/// Props for [`DecisionCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DecisionCardProps {
    /// Risk tone of the whole card.
    #[prop(default)]
    pub tone: Prop<DecisionTone>,
    /// Header title.
    pub title: Prop<Option<SharedString>>,
    /// Overrides the tone's badge copy.
    pub tone_label: Prop<Option<SharedString>>,
    /// Lifecycle state.
    #[prop(default)]
    pub status: Prop<DecisionStatus>,
    /// A human-readable consequence or detail line.
    pub body: Prop<Option<SharedString>>,
    /// Monospace preview such as the exact command or file.
    pub preview: Prop<Option<SharedString>>,
    /// Two to four choices.
    #[prop(default)]
    pub options: Prop<Vec<DecisionOption>>,
    /// Controlled highlighted option.
    pub selected: Prop<Option<SharedString>>,
    /// Initial highlighted option; the safe option wins when unset.
    pub default_selected: Prop<Option<SharedString>>,
    /// The option chosen when status is `Decided`.
    pub decided: Prop<Option<SharedString>>,
    /// Controlled note text.
    pub note: Prop<Option<SharedString>>,
    /// Initial note text.
    pub default_note: Prop<Option<SharedString>>,
    /// Shows the optional note field.
    #[prop(default)]
    pub show_note: Prop<bool>,
    /// Placeholder for the note field.
    pub note_placeholder: Prop<Option<SharedString>>,
    /// Label above the note field.
    pub note_label: Prop<Option<SharedString>>,
    /// Shown when expired.
    pub expired_label: Prop<Option<SharedString>>,
    /// Spoken title for the card.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`DecisionCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DecisionCardEvent {
    /// The highlighted option changed.
    #[args(option)]
    Select(Option<SharedString>),
    /// A choice was submitted by click, Enter or number+Enter.
    #[args(option, note)]
    Decide(SharedString, Option<SharedString>),
    /// The note text changed.
    #[args(note)]
    NoteChange(SharedString),
    /// Escape was pressed or the decision was dismissed.
    Cancel,
}

fn option_classes(kind: DecisionOptionKind) -> &'static str {
    match kind {
        DecisionOptionKind::Default => OPTION_DEFAULT,
        DecisionOptionKind::Primary => OPTION_PRIMARY,
        DecisionOptionKind::Outline => OPTION_OUTLINE,
        DecisionOptionKind::Destructive => OPTION_DESTRUCTIVE,
        DecisionOptionKind::Ghost => OPTION_GHOST,
    }
}

fn safe_default(options: &[DecisionOption]) -> Option<SharedString> {
    options
        .iter()
        .find(|option| option.safe)
        .or_else(|| options.first())
        .map(|option| option.id.clone())
}

/// A square decision prompt whose focus starts on the safe option.
#[component]
pub fn DecisionCard(props: DecisionCardProps, cx: Scope<DecisionCardEvent>) -> impl IntoElement {
    let safe_focus = element_ref();
    effect(move || {
        if props.status.get() == DecisionStatus::Pending && !props.options.get().is_empty() {
            let focus = safe_focus;
            nsh_core::element::after_render(move || focus.focus());
        }
    });
    let initial_selected = props.default_selected.get_untracked().or_else(|| {
        let options = props.options.get_untracked();
        safe_default(&options)
    });
    let own_selected = signal(initial_selected);
    let selected = computed(move || {
        props
            .selected
            .get()
            .or_else(|| own_selected.get())
            .or_else(|| safe_default(&props.options.get()))
    });
    let initial_note = props
        .note
        .get_untracked()
        .or_else(|| props.default_note.get_untracked())
        .unwrap_or_default();
    let draft = signal(initial_note.clone());
    effect(move || {
        if let Some(value) = props.note.get() {
            untracked(|| draft.set(value));
        }
    });

    let select = std::rc::Rc::new(move |id: SharedString| {
        if props.status.get_untracked() != DecisionStatus::Pending {
            return;
        }
        let previous = selected.get_untracked();
        if previous.as_deref() == Some(id.as_str()) {
            return;
        }
        if props.selected.get_untracked().is_none() {
            untracked(|| own_selected.set(Some(id.clone())));
        }
        cx.emit(DecisionCardEvent::Select(Some(id)));
    });
    let decide = std::rc::Rc::new(move |id: SharedString| {
        if props.status.get_untracked() != DecisionStatus::Pending {
            return;
        }
        let note = props.note.get_untracked().or_else(|| {
            let value = draft.get_untracked();
            (!value.trim().is_empty()).then_some(value)
        });
        cx.emit(DecisionCardEvent::Decide(id, note));
    });

    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(move || Some(cn([ROOT, props.tone.get().border()])))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "Escape"
                && props.status.get_untracked() == DecisionStatus::Pending
            {
                cx.emit(DecisionCardEvent::Cancel);
            }
        })
        .child(dynamic(move || {
            let tone = props.tone.get();
            let status = props.status.get();
            let title = props
                .title
                .get()
                .unwrap_or_else(|| SharedString::from("Decision required"));
            let badge = props
                .tone_label
                .get()
                .unwrap_or_else(|| SharedString::from(tone.default_badge()));
            let danger = tone == DecisionTone::Danger;
            let dot = match status {
                DecisionStatus::Decided => "●",
                DecisionStatus::Expired => "×",
                DecisionStatus::Submitting => "◌",
                DecisionStatus::Pending => match tone {
                    DecisionTone::Danger => "!",
                    _ => "●",
                },
            };
            let dot_class = match status {
                DecisionStatus::Decided => DOT_ACTIVE,
                DecisionStatus::Expired | DecisionStatus::Submitting => DOT_DANGER,
                DecisionStatus::Pending => tone.dot(),
            };
            view()
                .role(AccessibilityRole::Alert)
                .app_class(Some(SharedString::from(HEADER)))
                .child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(dot_class)))
                        .child(text(dot)),
                )
                .child(text(title).app_class(Some(SharedString::from(TITLE))))
                .child(text(badge).app_class(Some(SharedString::from(if danger {
                    BADGE_DANGER
                } else {
                    BADGE
                }))))
        }))
        .child(dynamic(move || {
            let body = props.body.get();
            let preview = props.preview.get();
            if body.is_none() && preview.is_none() {
                return None;
            }
            let mut content = view().app_class(Some(SharedString::from(CONTENT)));
            if let Some(body) = body {
                content = content.child(text(body).app_class(Some(SharedString::from(BODY))));
            }
            if let Some(preview) = preview {
                content = content.child(
                    view().app_class(Some(SharedString::from(PREVIEW))).child(
                        code_text()
                            .text(Some(preview))
                            .accessibility_label(Some(SharedString::from("Decision preview"))),
                    ),
                );
            }
            Some(content.into_element())
        }))
        .child({
            let select_for_options = select.clone();
            let decide_for_options = decide.clone();
            dynamic(move || {
                let options = props.options.get();
                if options.is_empty() {
                    return None;
                }
                let status = props.status.get();
                let current = selected.get();
                let decided = props.decided.get();
                let pending = status == DecisionStatus::Pending;
                let default_id = safe_default(&options);
                let mut row = view().app_class(Some(SharedString::from(OPTIONS)));
                for (index, option) in options.iter().enumerate() {
                    let id = option.id.clone();
                    let id_for_press = id.clone();
                    let id_for_hover = id.clone();
                    let label = option.label.clone();
                    let kind = option.kind;
                    let picked = current.as_deref() == Some(option.id.as_str())
                        || decided.as_deref() == Some(option.id.as_str());
                    let option_enabled = pending;
                    let safe = option.safe;
                    let option_index = index + 1;
                    let note_for_enter = draft;
                    let options_for_number = props.options;
                    let choose = select_for_options.clone();
                    let choose_key = select_for_options.clone();
                    let submit = decide_for_options.clone();
                    let label_for_child = label.clone();
                    let mut option = view()
                        .role(AccessibilityRole::Button)
                        .label(label.clone())
                        .disabled(!option_enabled)
                        .focusable(option_enabled)
                        .accessibility_state(move || AccessibilityState {
                            disabled: !pending,
                            selected: picked,
                            ..AccessibilityState::default()
                        })
                        .app_class(move || {
                            Some(cn([
                                OPTION,
                                if picked && pending {
                                    OPTION_PICKED
                                } else {
                                    option_classes(kind)
                                },
                            ]))
                        })
                        .on_mouse_enter(move |_: &MouseEvent| {
                            choose(id_for_hover.clone());
                        })
                        .on_press(move |_: &()| {
                            submit(id_for_press.clone());
                        })
                        .on_key_down(move |event: &KeyEvent| {
                            if event.is_composing || !option_enabled {
                                return;
                            }
                            let Some(digit) = event.key.as_str().parse::<usize>().ok() else {
                                return;
                            };
                            if digit == 0 {
                                return;
                            }
                            let list = options_for_number.get_untracked();
                            if let Some(target) = list.get(digit - 1) {
                                choose_key(target.id.clone());
                            }
                        })
                        .child(
                            text(format!("{option_index}")).app_class(Some(SharedString::from(
                                if option_enabled
                                    && (kind == DecisionOptionKind::Primary
                                        || kind == DecisionOptionKind::Default)
                                {
                                    KEY_DARK
                                } else {
                                    KEY
                                },
                            ))),
                        )
                        .child(
                            text(label_for_child).app_class(Some(SharedString::from(OPTION_LABEL))),
                        )
                        .child(dynamic(move || {
                            (picked && status == DecisionStatus::Decided)
                                .then(|| text("[✓]").app_class(Some(SharedString::from(PICKED))))
                        }));
                    if option_enabled && default_id.as_deref() == Some(id.as_str()) {
                        option = option.element_ref(&safe_focus);
                    }
                    row = row.child(option);
                    let _ = (note_for_enter, safe);
                }
                Some(row.into_element())
            })
        })
        .child({
            let decide_for_note = decide.clone();
            dynamic(move || {
                if !props.show_note.get() {
                    return None;
                }
                let disabled = props.status.get() != DecisionStatus::Pending;
                let label = props
                    .note_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Optional note"));
                let placeholder = props
                    .note_placeholder
                    .get()
                    .unwrap_or_else(|| SharedString::from("Add context for the decision"));
                let value = props.note.get().unwrap_or_else(|| draft.get());
                Some(
                    view()
                        .app_class(Some(SharedString::from(NOTE)))
                        .child(text(label).app_class(Some(SharedString::from(NOTE_LABEL))))
                        .child(
                            nsh_base::input()
                                .value(move || value.to_string())
                                .placeholder(move || placeholder.to_string())
                                .disabled(disabled)
                                .label(SharedString::from("Decision note"))
                                .app_class(Some(SharedString::from(NOTE_FIELD)))
                                .on_change(move |value: &str| {
                                    let value = SharedString::from(value.to_owned());
                                    if props.note.get_untracked().is_none() {
                                        untracked(|| draft.set(value.clone()));
                                    }
                                    cx.emit(DecisionCardEvent::NoteChange(value));
                                })
                                .on_submit({
                                    let submit = decide_for_note.clone();
                                    move |_: &str| {
                                        let selected = selected.get_untracked();
                                        if let Some(selected) = selected {
                                            submit(selected);
                                        }
                                    }
                                }),
                        )
                        .into_element(),
                )
            })
        })
        .child(dynamic(move || {
            let status = props.status.get();
            let mut footer = view().app_class(Some(SharedString::from(FOOTER)));
            let mut hints = view().app_class(Some(SharedString::from(HINTS)));
            if status == DecisionStatus::Pending {
                const HELD: &str = "↑↓ Move · Enter choose · Esc cancel";
                for (key, rest) in [
                    ("1–9", " choose"),
                    ("Enter", " confirm"),
                    ("Esc", " cancel"),
                ] {
                    hints = hints
                        .child(kbd().label(Some(SharedString::from(key))))
                        .child(text(rest));
                }
                let _ = HELD;
            }
            let mut status_node = view();
            status_node = match status {
                DecisionStatus::Pending => status_node.child(
                    text("Awaiting decision").app_class(Some(SharedString::from(STATUS_QUIET))),
                ),
                DecisionStatus::Submitting => {
                    status_node.child(crate::ui::agent::shimmer_label("Submitting"))
                }
                DecisionStatus::Decided => {
                    let chosen = props
                        .decided
                        .get()
                        .or_else(|| selected.get())
                        .and_then(|id| {
                            props
                                .options
                                .get()
                                .into_iter()
                                .find(|option| option.id == id)
                                .map(|option| option.label)
                        })
                        .unwrap_or_else(|| SharedString::from("Choice recorded"));
                    status_node.child(
                        text(format!("[OK] {chosen}"))
                            .app_class(Some(SharedString::from(STATUS_OK))),
                    )
                }
                DecisionStatus::Expired => {
                    let label = props
                        .expired_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("This decision expired."));
                    status_node.child(
                        text(format!("[!] {label}"))
                            .app_class(Some(SharedString::from(STATUS_BAD))),
                    )
                }
            };
            footer = footer.child(hints).child(status_node);
            Some(footer.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DecisionCard>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_safe_option_is_the_default_focus() {
        let options = vec![
            DecisionOption::new("allow", "Allow once"),
            DecisionOption::new("deny", "Deny").safe(),
            DecisionOption::new("always", "Always allow"),
        ];
        assert_eq!(safe_default(&options).as_deref(), Some("deny"));
    }

    #[test]
    fn the_first_option_is_the_fallback_focus() {
        let options = vec![
            DecisionOption::new("allow", "Allow once"),
            DecisionOption::new("deny", "Deny"),
        ];
        assert_eq!(safe_default(&options).as_deref(), Some("allow"));
        assert_eq!(safe_default(&[]), None);
    }

    #[test]
    fn tone_marks_use_text_and_ink() {
        assert!(DecisionTone::Danger.default_badge().contains("[!]"));
        assert!(DecisionTone::Caution.default_badge().contains("[~]"));
        assert!(DecisionTone::Neutral.default_badge().contains("[i]"));
        assert_ne!(
            DecisionTone::Danger.border(),
            DecisionTone::Neutral.border()
        );
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            TONE_NEUTRAL,
            TONE_CAUTION,
            TONE_DANGER,
            HEADER,
            DOT,
            DOT_ACTIVE,
            DOT_DANGER,
            TITLE,
            BADGE,
            BADGE_DANGER,
            CONTENT,
            BODY,
            PREVIEW,
            OPTIONS,
            OPTION,
            OPTION_LABEL,
            OPTION_DEFAULT,
            OPTION_PRIMARY,
            OPTION_OUTLINE,
            OPTION_DESTRUCTIVE,
            OPTION_GHOST,
            OPTION_PICKED,
            KEY,
            KEY_DARK,
            PICKED,
            NOTE,
            NOTE_LABEL,
            NOTE_FIELD,
            FOOTER,
            HINTS,
            STATUS_OK,
            STATUS_BAD,
            STATUS_QUIET,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
