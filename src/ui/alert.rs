//! A compact terminal alert.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::motion::{Glow, Rung, motion_active};
use crate::ui::foundation::pixel_icon::PixelIconTone;
use crate::ui::foundation::style::sx;

const BASE: &str = sx![
    "flex flex-col gap-1.5",
    square,
    "border",
    line,
    "border-l-2",
    card_bg,
    "p-3",
    mono
];
const TITLE_BASE: &str = sx!["flex flex-row items-center gap-2", body, "font-semibold"];
const DESCRIPTION: &str = sx!["flex flex-col gap-1", body, "leading-relaxed", muted_ink];
const ACTIONS: &str = sx![
    "flex flex-row flex-wrap items-center gap-2 border-t",
    line,
    "pt-2"
];

/// The semantic tone of an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AlertTone {
    /// Informational.
    #[default]
    Info,
    /// Success.
    Success,
    /// A warning.
    Warning,
    /// An error.
    Danger,
}

impl AlertTone {
    fn prefix(self) -> &'static str {
        match self {
            AlertTone::Info => "[i]",
            AlertTone::Success => "[OK]",
            AlertTone::Warning => "[~]",
            AlertTone::Danger => "[!]",
        }
    }

    fn classes(self) -> (&'static str, &'static str, &'static str, PixelIconTone) {
        match self {
            AlertTone::Info => (
                sx![left_ink],
                sx![ink],
                "circle-info",
                PixelIconTone::Default,
            ),
            AlertTone::Success => (
                sx![left_signal],
                sx![signal_ink],
                "check",
                PixelIconTone::Primary,
            ),
            AlertTone::Warning => (
                sx![left_signal],
                sx![signal_ink],
                "warning-diamond",
                PixelIconTone::Primary,
            ),
            AlertTone::Danger => (
                sx![left_danger],
                sx![danger_ink],
                "square-alert",
                PixelIconTone::Danger,
            ),
        }
    }
}

/// The left-rule ink of a tone change: accent front, ink, shade, then rest.
fn rung_border(rung: Rung) -> &'static str {
    match rung {
        Rung::Hot => sx![left_signal],
        Rung::Lit => sx![left_ink],
        Rung::Cool => sx![left_muted],
        Rung::Rest => "",
    }
}

/// Props for [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// The title line.
    pub title: Prop<Option<SharedString>>,
    /// Content before the title.
    pub icon: Prop<Option<Slot>>,
    /// The alert tone.
    #[prop(default)]
    pub tone: Prop<AlertTone>,
    /// The body.
    pub children: Prop<Children>,
}

/// Props for [`AlertTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertTitleProps {
    /// The title line.
    pub title: Prop<Option<SharedString>>,
    /// Content after the title.
    pub children: Prop<Children>,
}

/// Props for [`AlertDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertDescriptionProps {
    /// The description.
    pub description: Prop<Option<SharedString>>,
    /// Content after the description.
    pub children: Prop<Children>,
}

/// Props for [`AlertAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertActionProps {
    /// Spoken name for the action area.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Buttons or other controls that resolve the alert.
    pub children: Prop<Children>,
}

/// A hard-edged alert with an ASCII state prefix.
#[component]
pub fn Alert(props: AlertProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    let glow = Glow::new();
    let last = stored(props.tone.get_untracked());
    effect(move || {
        let now = props.tone.get();
        if last.replace(now) != now {
            glow.pulse(motion_active(true));
        }
    });
    view()
        .app_class(move || {
            let (border, _, _, _) = props.tone.get().classes();
            let rung = glow.rung();
            let border = if rung == Rung::Rest {
                border
            } else {
                rung_border(rung)
            };
            Some(cn([BASE, border]))
        })
        .child(props.icon.place(|slot| slot))
        .child(dynamic(move || {
            let (_, color, _, _) = props.tone.get().classes();
            title.get().map(|title| {
                view()
                    .app_class(Some(cn([TITLE_BASE, color])))
                    .child(text(props.tone.get().prefix()))
                    .child(text(title))
                    .into_element()
            })
        }))
        .child(
            view()
                .app_class(Some(SharedString::from(DESCRIPTION)))
                .child(props.children),
        )
}

/// A plain-language alert title, usable beside other callout content.
#[component]
pub fn AlertTitle(props: AlertTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    view()
        .app_class(Some(SharedString::from(TITLE_BASE)))
        .child(dynamic(move || {
            title.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// Muted supporting text for an alert or callout.
#[component]
pub fn AlertDescription(props: AlertDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let description = props.description;
    view()
        .app_class(Some(SharedString::from(DESCRIPTION)))
        .child(dynamic(move || {
            description.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// The structured action area at the bottom of an [`Alert`].
#[component]
pub fn AlertAction(props: AlertActionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ACTIONS)))
        .child(props.children)
}

impl AlertElement {
    /// `.tone(AlertTone::Success)`.
    pub fn success(self) -> Self {
        self.tone(AlertTone::Success)
    }

    /// `.tone(AlertTone::Warning)`.
    pub fn warning(self) -> Self {
        self.tone(AlertTone::Warning)
    }

    /// `.tone(AlertTone::Danger)`.
    pub fn danger(self) -> Self {
        self.tone(AlertTone::Danger)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Alert>();
    registry.register::<AlertTitle>();
    registry.register::<AlertDescription>();
    registry.register::<AlertAction>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown: Vec<String> = [
            AlertTone::Info,
            AlertTone::Success,
            AlertTone::Warning,
            AlertTone::Danger,
        ]
        .into_iter()
        .flat_map(|tone| {
            let (border, color, _, _) = tone.classes();
            let all = format!(
                "{BASE} {border} {TITLE_BASE} {DESCRIPTION} {ACTIONS} {color} {} {} {}",
                super::rung_border(crate::ui::foundation::motion::Rung::Hot),
                super::rung_border(crate::ui::foundation::motion::Rung::Lit),
                super::rung_border(crate::ui::foundation::motion::Rung::Cool),
            );
            crate::cn::unknown_classes(&all)
        })
        .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
