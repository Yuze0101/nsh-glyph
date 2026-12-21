//! A status line for dashboards and terminal chrome.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, Rung, motion_active};

/// The state shown by a [`StatusLine`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum StatusTone {
    /// Active or normal.
    #[default]
    Active,
    /// Successful.
    Success,
    /// Waiting, shown as a hollow dot rather than a third hue.
    Warning,
    /// Failed.
    Danger,
    /// Inactive.
    Muted,
}

impl StatusTone {
    fn dot(self) -> &'static str {
        match self {
            StatusTone::Active => "bg-foreground",
            StatusTone::Success => "bg-primary",
            StatusTone::Warning => "border border-primary bg-background",
            StatusTone::Danger => "bg-destructive",
            StatusTone::Muted => "bg-muted-foreground",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            StatusTone::Warning => "○",
            _ => "●",
        }
    }

    fn ink(self) -> &'static str {
        match self {
            StatusTone::Active => "text-foreground",
            StatusTone::Success | StatusTone::Warning => "text-accent-foreground",
            StatusTone::Danger => "text-destructive",
            StatusTone::Muted => "text-muted-foreground",
        }
    }
}

/// Props for [`StatusLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusLineProps {
    /// The short state name.
    pub label: Prop<Option<SharedString>>,
    /// The value at the right.
    pub value: Prop<Option<SharedString>>,
    /// The dot's tone.
    #[prop(default)]
    pub tone: Prop<StatusTone>,
}

/// One status row with a square dot.
#[component]
pub fn StatusLine(props: StatusLineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;
    let glow = Glow::new();
    let last = stored((props.tone.get_untracked(), value.get_untracked()));
    effect(move || {
        let now = (props.tone.get(), value.get());
        if last.replace(now.clone()) != now {
            glow.pulse(motion_active(true));
        }
    });
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .app_class(Some(SharedString::from("font-mono")))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(dynamic(move || {
                    let rung = glow.rung();
                    if !Dialect::current().has_pixel() {
                        let tone = props.tone.get();
                        let classes = if rung == Rung::Rest {
                            tone.ink().to_owned()
                        } else {
                            "text-primary".to_owned()
                        };
                        return Some(
                            text(tone.glyph())
                                .app_class(Some(SharedString::from(classes)))
                                .into_element(),
                        );
                    }
                    Some(
                        view()
                            .h(px(8.0))
                            .w(px(8.0))
                            .app_class(Some(SharedString::from(if rung == Rung::Rest {
                                props.tone.get().dot().to_owned()
                            } else {
                                rung.cell().to_owned()
                            })))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    label.get().map(|label| {
                        text(label)
                            .app_class(Some(SharedString::from("text-[11px]")))
                            .font_weight(FontWeight::BOLD)
                            .text_color(move || nsh_base::theme().muted_foreground)
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            value.get().map(|value| {
                text(value)
                    .app_class(Some(SharedString::from("text-[13px]")))
                    .font_weight(FontWeight::BOLD)
                    .into_element()
            })
        }))
}

impl StatusLineElement {
    /// `.tone(StatusTone::Success)`.
    pub fn success(self) -> Self {
        self.tone(StatusTone::Success)
    }

    /// `.tone(StatusTone::Warning)`.
    pub fn warning(self) -> Self {
        self.tone(StatusTone::Warning)
    }

    /// `.tone(StatusTone::Danger)`.
    pub fn danger(self) -> Self {
        self.tone(StatusTone::Danger)
    }

    /// `.tone(StatusTone::Muted)`.
    pub fn muted(self) -> Self {
        self.tone(StatusTone::Muted)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<StatusLine>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            StatusTone::Active,
            StatusTone::Success,
            StatusTone::Warning,
            StatusTone::Danger,
            StatusTone::Muted,
        ]
        .into_iter()
        .map(|tone| tone.dot())
        .collect::<Vec<_>>()
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn warning_is_a_hollow_dot_instead_of_a_third_hue() {
        let dot = StatusTone::Warning.dot();
        for required in ["border", "border-primary", "bg-background"] {
            assert!(
                dot.split_whitespace().any(|class| class == required),
                "a warning dot keeps {required}: {dot}"
            );
        }
        assert!(crate::cn::unknown_classes(dot).is_empty());
    }
}
