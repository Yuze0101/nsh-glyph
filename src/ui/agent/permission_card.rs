//! Notification permission status with real triggers and supported actions.

use std::time::Duration;

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::display::spinner::{SpinnerSize, spinner};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col gap-2.5 border-l-2 bg-card px-3 py-2.5 \
    font-mono text-foreground";
const EDGE_GRANTED: &str = "border-l-primary";
const EDGE_DENIED: &str = "border-l-destructive";
const EDGE_IDLE: &str = "border-l-muted-foreground";
const HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const TITLE: &str = "min-w-0 flex-1 font-mono text-[13px] font-bold text-foreground";
const STATUS_OK: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_BAD: &str = "shrink-0 font-mono text-[11px] font-bold text-destructive";
const STATUS_IDLE: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const DESCRIPTION: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const REASON: &str = "font-mono text-[11px] text-muted-foreground";
const EVENTS: &str = "flex min-w-0 flex-col gap-1 border-t border-border pt-2";
const EVENT: &str = "flex min-w-0 flex-row items-start gap-2 font-mono text-[11px]";
const EVENT_MARK: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const EVENT_TEXT: &str = "min-w-0 flex-1 text-foreground";
const EVENT_NOTE: &str = "min-w-0 flex-1 text-muted-foreground";
const ACTIONS: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 pt-0.5";
const TEST_STATE: &str = "flex min-w-0 flex-row items-center gap-1.5 font-mono text-[11px] \
    text-muted-foreground";
const TEST_OK: &str = "font-mono text-[11px] font-bold text-accent-foreground";

/// The notification permission state supplied by the host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PermissionStatus {
    /// The user has not been asked yet.
    #[default]
    NotAsked,
    /// Notifications are allowed.
    Granted,
    /// The user denied notifications; only system settings can change this.
    Denied,
    /// Notifications were turned off in the app and can be turned back on.
    Disabled,
}

/// One real event that may trigger a notification.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct PermissionEvent {
    /// Stable event identifier.
    pub id: SharedString,
    /// Short event name.
    pub label: SharedString,
    /// Optional clarification.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
}

impl PermissionEvent {
    /// An event with an id and label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
        }
    }

    /// Adds a clarification.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Copy overrides for a [`PermissionCard`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct PermissionLabels {
    /// Card title.
    #[prop(skip_none)]
    pub title: Option<SharedString>,
    /// One-line explanation.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Request action copy.
    #[prop(skip_none)]
    pub request: Option<SharedString>,
    /// Enable-again action copy for the disabled state.
    #[prop(skip_none)]
    pub enable: Option<SharedString>,
    /// Test action copy.
    #[prop(skip_none)]
    pub test: Option<SharedString>,
    /// Disable action copy.
    #[prop(skip_none)]
    pub disable: Option<SharedString>,
    /// System settings action copy.
    #[prop(skip_none)]
    pub open_settings: Option<SharedString>,
    /// Unsupported-platform explanation.
    #[prop(skip_none)]
    pub unsupported_reason: Option<SharedString>,
}

/// Props for [`PermissionCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PermissionCardProps {
    /// Current permission state.
    #[prop(default)]
    pub status: Prop<PermissionStatus>,
    /// Real events that may notify the user.
    #[prop(default)]
    pub events: Prop<Vec<PermissionEvent>>,
    /// Copy overrides.
    #[prop(default)]
    pub labels: Prop<PermissionLabels>,
    /// Whether this platform supports notifications.
    #[prop(default = true)]
    pub supported: Prop<bool>,
}

/// Events emitted by [`PermissionCard`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PermissionCardEvent {
    /// Ask the host to request notification permission.
    Request,
    /// Ask the host to send a test notification.
    Test,
    /// Ask the host to turn notifications off without revoking permission.
    Disable,
    /// Ask the host to open the platform's notification settings.
    OpenSettings,
}

fn default_events() -> Vec<PermissionEvent> {
    vec![
        PermissionEvent::new("turn-finished", "Turn finished"),
        PermissionEvent::new("needs-you", "Needs your approval or answer"),
        PermissionEvent::new("error", "Error"),
    ]
}

fn status_mark(
    status: PermissionStatus,
    supported: bool,
) -> (&'static str, &'static str, &'static str) {
    if !supported {
        return ("[!]", "Not supported", STATUS_BAD);
    }
    match status {
        PermissionStatus::NotAsked => ("[i]", "Not asked", STATUS_IDLE),
        PermissionStatus::Granted => ("[OK]", "Allowed", STATUS_OK),
        PermissionStatus::Denied => ("[!]", "Denied", STATUS_BAD),
        PermissionStatus::Disabled => ("[i]", "Off", STATUS_IDLE),
    }
}

fn edge_class(status: PermissionStatus, supported: bool) -> &'static str {
    if !supported {
        return EDGE_IDLE;
    }
    match status {
        PermissionStatus::Granted => EDGE_GRANTED,
        PermissionStatus::Denied => EDGE_DENIED,
        PermissionStatus::NotAsked | PermissionStatus::Disabled => EDGE_IDLE,
    }
}

/// Notification permission state with only real triggers and available actions.
#[component]
pub fn PermissionCard(
    props: PermissionCardProps,
    cx: Scope<PermissionCardEvent>,
) -> impl IntoElement {
    let testing = signal(false);
    let test_ok = signal(false);
    effect(move || {
        if testing.get() {
            let task = set_timeout(Duration::from_millis(900), move || {
                untracked(|| {
                    testing.set(false);
                    test_ok.set(true);
                });
            });
            cleanup(move || task.cancel());
        } else if test_ok.get() {
            let task = set_timeout(Duration::from_millis(2400), move || {
                untracked(|| test_ok.set(false));
            });
            cleanup(move || task.cancel());
        }
    });
    view()
        .role(AccessibilityRole::Group)
        .label("Notification permission")
        .app_class(move || {
            Some(cn([
                ROOT,
                edge_class(props.status.get(), props.supported.get()),
            ]))
        })
        .child(dynamic(move || {
            let status = props.status.get();
            let supported = props.supported.get();
            let labels = props.labels.get();
            let title = labels
                .title
                .unwrap_or_else(|| SharedString::from("Notifications"));
            let description = labels.description.unwrap_or_else(|| {
                SharedString::from(
                    "Notifies only when a turn finishes, you need to approve or answer, \
                     or an error occurs. Nothing notifies while the app is in the foreground.",
                )
            });
            let request_label = labels
                .request
                .unwrap_or_else(|| SharedString::from("Enable notifications"));
            let enable_label = labels
                .enable
                .unwrap_or_else(|| SharedString::from("Turn notifications back on"));
            let test_label = labels
                .test
                .unwrap_or_else(|| SharedString::from("Send test notification"));
            let disable_label = labels
                .disable
                .unwrap_or_else(|| SharedString::from("Turn off notifications"));
            let settings_label = labels
                .open_settings
                .unwrap_or_else(|| SharedString::from("Open system settings"));
            let unsupported_reason = labels.unsupported_reason.unwrap_or_else(|| {
                SharedString::from("This platform does not support notifications.")
            });
            let (mark, status_word, status_class) = status_mark(status, supported);
            let icon = if matches!(status, PermissionStatus::Disabled) || !supported {
                "bell-off"
            } else {
                "bell"
            };
            let mut card = view()
                .flex_col()
                .gap_2p5()
                .child(
                    view()
                        .app_class(Some(SharedString::from(HEADER)))
                        .child(pixel_icon_inline(
                            icon,
                            PixelIconSize::Sm,
                            PixelIconTone::Muted,
                        ))
                        .child(text(title).app_class(Some(SharedString::from(TITLE))))
                        .child(
                            text(format!("{mark} {status_word}"))
                                .role(AccessibilityRole::Status)
                                .accessibility_live_region(|| LiveRegion::Polite)
                                .app_class(Some(SharedString::from(status_class))),
                        ),
                )
                .child(
                    text(description)
                        .app_class(Some(SharedString::from(DESCRIPTION))),
                );
            let events = props.events.get();
            let triggers = if events.is_empty() {
                default_events()
            } else {
                events
            };
            let mut list = view().app_class(Some(SharedString::from(EVENTS)));
            for trigger in triggers {
                let mut row = view()
                    .app_class(Some(SharedString::from(EVENT)))
                    .child(
                        text("●")
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(EVENT_MARK))),
                    )
                    .child(
                        text(trigger.label).app_class(Some(SharedString::from(EVENT_TEXT))),
                    );
                if let Some(note) = trigger.description {
                    row = row.child(
                        text(note).app_class(Some(SharedString::from(EVENT_NOTE))),
                    );
                }
                list = list.child(row);
            }
            card = card.child(list);

            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            if !supported {
                card = card.child(
                    text(format!("[!] {unsupported_reason}"))
                        .app_class(Some(SharedString::from(REASON))),
                );
            } else {
                match status {
                    PermissionStatus::NotAsked => {
                        actions = actions
                            .child(
                                button()
                                    .label(Some(request_label))
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Xs)
                                    .on_press(move || cx.emit(PermissionCardEvent::Request)),
                            )
                            .child(
                                button()
                                    .label(Some(test_label))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Xs)
                                    .disabled(true)
                                    .on_press(move || cx.emit(PermissionCardEvent::Test)),
                            );
                        card = card.child(
                            text("Allow notifications before sending a test.")
                                .app_class(Some(SharedString::from(REASON))),
                        );
                    }
                    PermissionStatus::Granted => {
                        let is_testing = testing.get();
                        let sent = test_ok.get();
                        if is_testing {
                            actions = actions.child(
                                view()
                                    .app_class(Some(SharedString::from(TEST_STATE)))
                                    .child(
                                        spinner()
                                            .size(SpinnerSize::Sm)
                                            .animated(true)
                                            .label(Some(SharedString::from("Sending test..."))),
                                    ),
                            );
                        } else if sent {
                            actions = actions.child(
                                text("[OK] Test notification sent")
                                    .role(AccessibilityRole::Status)
                                    .accessibility_live_region(|| LiveRegion::Polite)
                                    .app_class(Some(SharedString::from(TEST_OK))),
                            );
                        }
                        actions = actions
                            .child(
                                button()
                                    .label(Some(test_label))
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Xs)
                                    .disabled(is_testing)
                                    .on_press(move || {
                                        if !untracked(|| testing.get()) {
                                            untracked(|| {
                                                testing.set(true);
                                                test_ok.set(false);
                                            });
                                            cx.emit(PermissionCardEvent::Test);
                                        }
                                    }),
                            )
                            .child(
                                button()
                                    .label(Some(disable_label))
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Xs)
                                    .on_press(move || cx.emit(PermissionCardEvent::Disable)),
                            );
                    }
                    PermissionStatus::Denied => {
                        actions = actions.child(
                            button()
                                .label(Some(settings_label))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .on_press(move || cx.emit(PermissionCardEvent::OpenSettings)),
                        );
                        card = card.child(
                            text("Notifications were denied. Allow them in system settings to turn them back on.")
                                .app_class(Some(SharedString::from(REASON))),
                        );
                    }
                    PermissionStatus::Disabled => {
                        actions = actions.child(
                            button()
                                .label(Some(enable_label))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .on_press(move || cx.emit(PermissionCardEvent::Request)),
                        );
                    }
                }
            }
            card = card.child(actions);
            Some(card.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PermissionCard>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_pair_with_words_not_color_alone() {
        assert_eq!(status_mark(PermissionStatus::Granted, true).0, "[OK]");
        assert_eq!(status_mark(PermissionStatus::Denied, true).0, "[!]");
        assert_eq!(status_mark(PermissionStatus::NotAsked, true).0, "[i]");
        assert_eq!(status_mark(PermissionStatus::Granted, false).0, "[!]");
    }

    #[test]
    fn defaults_cover_only_real_triggers() {
        let events = default_events();
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|event| !event.label.contains("chat")));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            EDGE_GRANTED,
            EDGE_DENIED,
            EDGE_IDLE,
            HEADER,
            TITLE,
            STATUS_OK,
            STATUS_BAD,
            STATUS_IDLE,
            DESCRIPTION,
            REASON,
            EVENTS,
            EVENT,
            EVENT_MARK,
            EVENT_TEXT,
            EVENT_NOTE,
            ACTIONS,
            TEST_STATE,
            TEST_OK,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
