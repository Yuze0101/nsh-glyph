//! Compact status labels.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Glow, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon};

const BASE: &str = "inline-flex w-fit shrink-0 items-center justify-center gap-1 rounded-none \
    border border-transparent px-2 py-0.5 font-mono text-xs font-medium leading-4 whitespace-nowrap";
const SIGNAL_DOT: &str = "size-1.5 shrink-0";

/// The tone of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BadgeVariant {
    /// Reverse video.
    #[default]
    Default,
    /// A quiet surface between the background and ink.
    Secondary,
    /// A destructive state.
    Destructive,
    /// A transparent label with a hairline border.
    Outline,
    /// Plain text with no fill or border.
    Ghost,
    /// Inline link styling.
    Link,
    /// The theme accent.
    Accent,
}

impl BadgeVariant {
    fn classes(self) -> &'static str {
        match self {
            BadgeVariant::Default => "bg-foreground text-background",
            BadgeVariant::Secondary => "bg-secondary text-secondary-foreground",
            BadgeVariant::Destructive => {
                "bg-destructive text-white dark:bg-destructive/60 dark:text-white"
            }
            BadgeVariant::Outline => "bg-transparent text-foreground",
            BadgeVariant::Ghost => "bg-transparent text-foreground",
            BadgeVariant::Link => "bg-transparent text-primary underline-offset-4",
            BadgeVariant::Accent => "bg-primary text-primary-foreground",
        }
    }

    fn border(self, invalid: bool) -> &'static str {
        if invalid {
            return "border-destructive";
        }
        match self {
            BadgeVariant::Outline => "border-border",
            _ => "border-transparent",
        }
    }

    fn dot_tone(self) -> &'static str {
        match self {
            BadgeVariant::Default => "bg-background",
            BadgeVariant::Secondary => "bg-secondary-foreground",
            BadgeVariant::Destructive => "bg-white",
            BadgeVariant::Outline | BadgeVariant::Ghost => "bg-foreground",
            BadgeVariant::Link => "bg-primary",
            BadgeVariant::Accent => "bg-primary-foreground",
        }
    }
}

fn badge_classes(variant: BadgeVariant, invalid: bool) -> SharedString {
    cn([BASE, variant.classes(), variant.border(invalid)])
}

/// Props for [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// The badge tone.
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// Pixelarticons icon name drawn before the label.
    pub icon: Prop<Option<SharedString>>,
    /// Marks the badge as invalid.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Prepends a 2×2 physical LED status cluster.
    #[prop(default)]
    pub dot: Prop<bool>,
    /// Content after the label.
    pub children: Prop<Children>,
}

/// A compact label with an optional icon and trailing content.
#[component]
pub fn Badge(props: BadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    let icon = props.icon;
    let glow = Glow::new();
    let last = stored((props.variant.get_untracked(), props.invalid.get_untracked()));
    effect(move || {
        let now = (props.variant.get(), props.invalid.get());
        if last.replace(now) != now {
            glow.pulse(motion_active(true));
        }
    });
    view()
        .app_class(move || {
            let base = badge_classes(props.variant.get(), props.invalid.get());
            Some(cn([base.as_ref(), glow.rung().outline()]))
        })
        .optional_label(label)
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon()
                    .name(name)
                    .size(PixelIconSize::Xs)
                    .tone(PixelIconTone::Inherit)
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            if !props.dot.get() {
                return None;
            }
            Some(if !Dialect::current().has_pixel() {
                text("■").accessibility_elements_hidden(true).into_element()
            } else {
                view()
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([SIGNAL_DOT, props.variant.get().dot_tone()])))
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
        .child(props.children)
}

impl BadgeElement {
    /// `.variant(BadgeVariant::Secondary)`.
    pub fn secondary(self) -> Self {
        self.variant(BadgeVariant::Secondary)
    }

    /// `.variant(BadgeVariant::Destructive)`.
    pub fn destructive(self) -> Self {
        self.variant(BadgeVariant::Destructive)
    }

    /// `.variant(BadgeVariant::Outline)`.
    pub fn outline(self) -> Self {
        self.variant(BadgeVariant::Outline)
    }

    /// `.variant(BadgeVariant::Ghost)`.
    pub fn ghost(self) -> Self {
        self.variant(BadgeVariant::Ghost)
    }

    /// `.variant(BadgeVariant::Link)`.
    pub fn link(self) -> Self {
        self.variant(BadgeVariant::Link)
    }

    /// `.variant(BadgeVariant::Accent)`.
    pub fn accent(self) -> Self {
        self.variant(BadgeVariant::Accent)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Badge>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let variants = [
            BadgeVariant::Default,
            BadgeVariant::Secondary,
            BadgeVariant::Destructive,
            BadgeVariant::Outline,
            BadgeVariant::Ghost,
            BadgeVariant::Link,
            BadgeVariant::Accent,
        ];
        let mut classes: Vec<SharedString> = vec![SharedString::from(SIGNAL_DOT)];
        for variant in variants {
            classes.push(badge_classes(variant, false));
            classes.push(badge_classes(variant, true));
            classes.push(SharedString::from(variant.dot_tone()));
        }
        let unknown: Vec<String> = classes
            .iter()
            .flat_map(|classes| crate::cn::unknown_classes(classes.as_ref()))
            .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
