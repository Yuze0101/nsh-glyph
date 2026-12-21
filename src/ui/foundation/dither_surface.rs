//! Unicode shade, Braille and scanline dither surfaces.

use nsh_core::prelude::*;

use crate::cn::cn;

const BASE: &str = "flex flex-col gap-3 overflow-hidden border bg-background p-3 font-mono";
const PATTERN: &str = "w-full shrink-0 overflow-hidden whitespace-nowrap text-[11px] leading-none";

/// The Unicode / matrix-dot dither pattern.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DitherPattern {
    /// Unicode shade gradient (`░▒▓▒░`).
    #[default]
    Shade,
    /// Braille wave dots (`⣿⣶⣤⣀⣤⣶`).
    Braille,
    /// Fine middle dots (`· · · ·`).
    Dots,
    /// Horizontal box-drawing scanlines (`────────`).
    Lines,
    /// Alternating diagonal pixel checks (`▚▚▚▚▚▚`).
    Checks,
}

impl DitherPattern {
    fn sample(self) -> &'static str {
        match self {
            DitherPattern::Shade => {
                "░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒"
            }
            DitherPattern::Braille => "⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶⣿⣶⣤⣀⣤⣶",
            DitherPattern::Dots => {
                "· · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · · ·"
            }
            DitherPattern::Lines => {
                "────────────────────────────────────────────────────────────────────────────────"
            }
            DitherPattern::Checks => {
                "▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚▚"
            }
        }
    }
}

/// The semantic tone of a [`DitherSurface`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DitherTone {
    /// Regular muted decoration.
    #[default]
    Default,
    /// Accent decoration.
    Accent,
    /// Destructive decoration.
    Danger,
}

impl DitherTone {
    fn border(self) -> &'static str {
        match self {
            DitherTone::Default => "border-border",
            DitherTone::Accent => "border-primary",
            DitherTone::Danger => "border-destructive",
        }
    }

    fn pattern(self) -> &'static str {
        match self {
            DitherTone::Default => "text-muted-foreground",
            DitherTone::Accent => "text-accent-foreground",
            DitherTone::Danger => "text-destructive",
        }
    }
}

/// Props for [`DitherSurface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DitherSurfaceProps {
    /// Pattern style.
    #[prop(default)]
    pub pattern: Prop<DitherPattern>,
    /// Semantic tone.
    #[prop(default)]
    pub tone: Prop<DitherTone>,
    /// Surface content.
    pub children: Prop<Children>,
}

/// A framed surface with full-width top and bottom Unicode dither strips.
#[component]
pub fn DitherSurface(props: DitherSurfaceProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(move || Some(cn([BASE, props.tone.get().border()])))
        .child(
            text(move || props.pattern.get().sample())
                .accessibility_elements_hidden(true)
                .app_class(move || Some(cn([PATTERN, props.tone.get().pattern()]))),
        )
        .child(props.children)
        .child(
            text(move || props.pattern.get().sample())
                .accessibility_elements_hidden(true)
                .app_class(move || Some(cn([PATTERN, props.tone.get().pattern()]))),
        )
}

impl DitherSurfaceElement {
    /// `.tone(DitherTone::Accent)`.
    pub fn accent(self) -> Self {
        self.tone(DitherTone::Accent)
    }

    /// `.tone(DitherTone::Danger)`.
    pub fn danger(self) -> Self {
        self.tone(DitherTone::Danger)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DitherSurface>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown: Vec<String> = [DitherTone::Default, DitherTone::Accent, DitherTone::Danger]
            .into_iter()
            .flat_map(|tone| {
                crate::cn::unknown_classes(&cn([BASE, tone.border(), tone.pattern(), PATTERN]))
            })
            .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
