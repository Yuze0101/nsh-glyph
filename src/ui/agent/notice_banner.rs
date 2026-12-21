//! An inline, tone-coded notice with actions, collapsible details and dismissal.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};

const ROOT: &str = "flex w-full flex-row items-start gap-3 rounded-none border-l-2 \
    bg-card px-3 py-2.5 font-mono text-foreground";
const SYMBOL: &str = "mt-0.5 shrink-0 font-mono text-[13px] font-bold";
const CONTENT: &str = "flex min-w-0 flex-1 flex-col gap-1";
const TITLE: &str = "font-mono text-[13px] font-bold text-foreground";
const BODY: &str = "font-mono text-[13px] leading-relaxed text-muted-foreground";
const ACTIONS: &str = "ml-auto flex shrink-0 flex-row flex-wrap items-center gap-2";
const TOGGLE: &str = "cursor-pointer font-mono text-[11px] font-bold text-muted-foreground \
    hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const DETAILS: &str = "pt-2 font-mono text-[11px] text-muted-foreground";
const CLOSE: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center \
    font-mono text-[13px] text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/// The semantic tone of a [`NoticeBanner`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum NoticeTone {
    /// Neutral information.
    #[default]
    Info,
    /// A completed action.
    Success,
    /// A caution that does not have its own hue.
    Warning,
    /// A destructive or failed state.
    Danger,
}

impl NoticeTone {
    fn symbol(self) -> &'static str {
        match self {
            NoticeTone::Info => "[i]",
            NoticeTone::Success => "[OK]",
            NoticeTone::Warning => "[~]",
            NoticeTone::Danger => "[!]",
        }
    }

    fn classes(self) -> (&'static str, &'static str) {
        match self {
            NoticeTone::Info => ("border-l-foreground", "text-foreground"),
            NoticeTone::Success => ("border-l-primary", "text-accent-foreground"),
            NoticeTone::Warning => ("border-l-primary", "text-accent-foreground"),
            NoticeTone::Danger => ("border-l-destructive", "text-destructive"),
        }
    }
}

/// One action shown at the end of a [`NoticeBanner`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NoticeAction {
    /// Identifier reported by the action event.
    pub id: SharedString,
    /// Visible action label.
    pub label: SharedString,
    /// Draws the action as the primary button.
    #[prop(default)]
    pub primary: bool,
}

/// Props for [`NoticeBanner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NoticeBannerProps {
    /// Tone and symbol.
    #[prop(default)]
    pub tone: Prop<NoticeTone>,
    /// Title line.
    pub title: Prop<Option<SharedString>>,
    /// One or two lines of supporting text.
    pub body: Prop<Option<SharedString>>,
    /// Optional collapsible detail text.
    pub details: Prop<Option<SharedString>>,
    /// Label of the details toggle.
    pub details_label: Prop<Option<SharedString>>,
    /// Actions rendered on the right; wrap under the body on narrow surfaces.
    #[prop(default)]
    pub actions: Prop<Vec<NoticeAction>>,
    /// Shows the close control.
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Opens the details section initially.
    #[prop(default)]
    pub default_details_open: Prop<bool>,
    /// Spoken label when the title is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`NoticeBanner`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NoticeBannerEvent {
    /// An action was pressed; the event does not bubble past the banner.
    #[args(id)]
    Action(SharedString),
    /// The close control was pressed.
    Dismiss,
    /// The details section opened or closed.
    #[args(open)]
    DetailsChange(bool),
}

/// A tone-coded status banner with actions and collapsible details.
#[component]
pub fn NoticeBanner(props: NoticeBannerProps, cx: Scope<NoticeBannerEvent>) -> impl IntoElement {
    let open = signal(props.default_details_open.get_untracked());
    view()
        .role(AccessibilityRole::Status)
        .app_class(move || {
            let tone = props.tone.get();
            let (border, _) = tone.classes();
            Some(cn([ROOT, border]))
        })
        .optional_label(props.accessibility_label)
        .child(dynamic(move || {
            let tone = props.tone.get();
            let (_, ink) = tone.classes();
            let title = props.title.get();
            let body = props.body.get();
            let details = props.details.get();
            let actions = props.actions.get();
            let dismissible = props.dismissible.get();
            let open_now = open.get();
            let details_label = props
                .details_label
                .get()
                .unwrap_or_else(|| SharedString::from("Details"));
            let mut row = view().flex_row().items_start().gap_3().child(
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([SYMBOL, ink])))
                    .child(text(tone.symbol())),
            );
            let mut content = view().app_class(Some(SharedString::from(CONTENT)));
            if let Some(title) = title {
                content = content.child(text(title).app_class(Some(SharedString::from(TITLE))));
            }
            if let Some(body) = body {
                content = content.child(text(body).app_class(Some(SharedString::from(BODY))));
            }
            if let Some(details) = details {
                let toggle_open = open;
                content = content.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .cursor_pointer()
                        .app_class(Some(SharedString::from(TOGGLE)))
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open.get()),
                            ..AccessibilityState::default()
                        })
                        .on_press(move || {
                            let next = !toggle_open.get_untracked();
                            toggle_open.set(next);
                            cx.emit(NoticeBannerEvent::DetailsChange(next));
                        })
                        .child(text(format!(
                            "{} {details_label}",
                            if open_now { "▾" } else { "▸" }
                        ))),
                );
                if open_now {
                    content =
                        content.child(text(details).app_class(Some(SharedString::from(DETAILS))));
                }
            }
            row = row.child(content);
            if !actions.is_empty() {
                let mut action_row = view().app_class(Some(SharedString::from(ACTIONS)));
                for action in actions {
                    let id = action.id.clone();
                    let emitter = cx;
                    action_row = action_row.child(
                        button()
                            .label(Some(action.label))
                            .size(ButtonSize::Xs)
                            .variant(if action.primary {
                                ButtonVariant::Default
                            } else {
                                ButtonVariant::Outline
                            })
                            .on_press(move || emitter.emit(NoticeBannerEvent::Action(id.clone()))),
                    );
                }
                row = row.child(action_row);
            }
            if dismissible {
                row = row.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Dismiss notice")
                        .cursor_pointer()
                        .app_class(Some(SharedString::from(CLOSE)))
                        .on_press(move || cx.emit(NoticeBannerEvent::Dismiss))
                        .child(text("×")),
                );
            }
            row.into_element()
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<NoticeBanner>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tones_pair_a_symbol_with_an_ink_so_color_is_never_alone() {
        assert_eq!(NoticeTone::Info.symbol(), "[i]");
        assert_eq!(NoticeTone::Success.symbol(), "[OK]");
        assert_eq!(NoticeTone::Warning.symbol(), "[~]");
        assert_eq!(NoticeTone::Danger.symbol(), "[!]");
        assert_eq!(
            NoticeTone::Info.classes(),
            ("border-l-foreground", "text-foreground")
        );
        assert_eq!(
            NoticeTone::Success.classes(),
            ("border-l-primary", "text-accent-foreground")
        );
        assert_eq!(
            NoticeTone::Warning.classes(),
            ("border-l-primary", "text-accent-foreground"),
            "warning shares the single signal accent with success; the [~] symbol and word keep them apart"
        );
        assert_eq!(
            NoticeTone::Danger.classes(),
            ("border-l-destructive", "text-destructive")
        );
        assert_ne!(
            NoticeTone::Danger.classes(),
            NoticeTone::Success.classes(),
            "danger and success must not share ink and symbol"
        );
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            SYMBOL,
            CONTENT,
            TITLE,
            BODY,
            ACTIONS,
            TOGGLE,
            DETAILS,
            CLOSE,
            "border-l-foreground",
            "border-l-primary",
            "border-l-destructive",
            "text-foreground",
            "text-accent-foreground",
            "text-destructive",
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
