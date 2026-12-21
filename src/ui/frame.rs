//! A bordered panel with terminal-style ASCII and Unicode corner-bracket chrome.

use nsh_core::prelude::*;

use crate::cn::cn;

const BASE: &str = "flex flex-col overflow-hidden rounded-none border bg-card \
    font-mono text-foreground";
const BRACKETS_BASE: &str = "flex flex-col overflow-hidden rounded-none border border-border \
    bg-card font-mono text-foreground";
const HEADER_BASE: &str = "border-b px-3 py-2 font-mono text-[11px] font-bold";
const BRACKETS_BAR: &str = "flex flex-row items-center justify-between px-2 py-1 font-mono \
    text-[11px] font-bold leading-none";
const BRACKETS_TITLE: &str = "font-mono text-[11px] font-bold";

/// The semantic tone of a frame.
///
/// A tone never mixes hues: `Default` is reverse video, `Danger` is the
/// destructive slab, and `Accent` marks a live surface with a line rather than
/// a fill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AsciiFrameTone {
    /// The regular foreground and background.
    #[default]
    Default,
    /// A live surface, marked by a primary rule instead of a filled slab.
    Accent,
    /// The theme's destructive color.
    Danger,
}

/// The framing style of an [`AsciiFrame`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum AsciiFrameStyle {
    /// Two-point solid frame with `:: TITLE` header bar.
    #[default]
    Solid,
    /// Open viewfinder frame marked by Unicode corner brackets (`⌜ ⌝ ⌞ ⌟`).
    Brackets,
    /// Double-line Unicode chrome (`╔═ TITLE ═╗`).
    Double,
}

impl AsciiFrameTone {
    fn frame(self) -> &'static str {
        match self {
            AsciiFrameTone::Default => "border-border",
            AsciiFrameTone::Accent => "border-primary",
            AsciiFrameTone::Danger => "border-destructive",
        }
    }

    fn header(self) -> &'static str {
        match self {
            AsciiFrameTone::Default => "border-border bg-secondary text-foreground",
            AsciiFrameTone::Accent => "border-b-2 border-primary bg-card text-foreground",
            AsciiFrameTone::Danger => "border-destructive bg-destructive text-background",
        }
    }

    fn corner_class(self) -> &'static str {
        match self {
            AsciiFrameTone::Default => "text-foreground",
            AsciiFrameTone::Accent => "text-accent-foreground",
            AsciiFrameTone::Danger => "text-destructive",
        }
    }
}

fn frame_classes(tone: AsciiFrameTone, style: AsciiFrameStyle) -> SharedString {
    match style {
        AsciiFrameStyle::Brackets => cn([BRACKETS_BASE, tone.frame()]),
        AsciiFrameStyle::Solid | AsciiFrameStyle::Double => cn([BASE, tone.frame()]),
    }
}

/// Props for [`AsciiFrame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AsciiFrameProps {
    /// The optional header label.
    pub title: Prop<Option<SharedString>>,
    /// The frame tone.
    #[prop(default)]
    pub tone: Prop<AsciiFrameTone>,
    /// The frame style (`Solid`, `Brackets` or `Double`).
    #[prop(default)]
    pub style: Prop<AsciiFrameStyle>,
    /// The content inside the frame.
    pub children: Prop<Children>,
}

/// A hard-edged frame with `::`, corner-bracket (`⌜ ⌝ ⌞ ⌟`), or double-line (`╔═`) chrome.
#[component]
pub fn AsciiFrame(props: AsciiFrameProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    view()
        .app_class(move || Some(frame_classes(props.tone.get(), props.style.get())))
        .child(dynamic(move || {
            let tone = props.tone.get();
            let style = props.style.get();
            match style {
                AsciiFrameStyle::Brackets => {
                    let corner = tone.corner_class();
                    Some(
                        view()
                            .app_class(Some(SharedString::from(BRACKETS_BAR)))
                            .child(text("⌜").app_class(Some(SharedString::from(corner))))
                            .child(dynamic(move || {
                                title.get().map(|title| {
                                    text(format!("◆ {title}"))
                                        .app_class(Some(SharedString::from(BRACKETS_TITLE)))
                                        .into_element()
                                })
                            }))
                            .child(text("⌝").app_class(Some(SharedString::from(corner))))
                            .into_element(),
                    )
                }
                AsciiFrameStyle::Double => title.get().map(|title| {
                    view()
                        .app_class(Some(cn([HEADER_BASE, tone.header()])))
                        .child(text(format!("╔═ {title} ═╗")))
                        .into_element()
                }),
                AsciiFrameStyle::Solid => title.get().map(|title| {
                    view()
                        .app_class(Some(cn([HEADER_BASE, tone.header()])))
                        .child(text(format!(":: {title}")))
                        .into_element()
                }),
            }
        }))
        .child(view().p_4().child(props.children))
        .child(dynamic(move || {
            if props.style.get() != AsciiFrameStyle::Brackets {
                return None;
            }
            let corner = props.tone.get().corner_class();
            Some(
                view()
                    .app_class(Some(SharedString::from(BRACKETS_BAR)))
                    .child(text("⌞").app_class(Some(SharedString::from(corner))))
                    .child(text("⌟").app_class(Some(SharedString::from(corner))))
                    .into_element(),
            )
        }))
}

impl AsciiFrameElement {
    /// `.tone(AsciiFrameTone::Accent)`.
    pub fn accent(self) -> Self {
        self.tone(AsciiFrameTone::Accent)
    }

    /// `.tone(AsciiFrameTone::Danger)`.
    pub fn danger(self) -> Self {
        self.tone(AsciiFrameTone::Danger)
    }

    /// `.style(AsciiFrameStyle::Brackets)`.
    pub fn brackets(self) -> Self {
        self.style(AsciiFrameStyle::Brackets)
    }

    /// `.style(AsciiFrameStyle::Double)`.
    pub fn double(self) -> Self {
        self.style(AsciiFrameStyle::Double)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<AsciiFrame>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown: Vec<String> = [
            AsciiFrameTone::Default,
            AsciiFrameTone::Accent,
            AsciiFrameTone::Danger,
        ]
        .into_iter()
        .flat_map(|tone| {
            let classes = cn([
                frame_classes(tone, AsciiFrameStyle::Solid).as_ref(),
                frame_classes(tone, AsciiFrameStyle::Brackets).as_ref(),
                HEADER_BASE,
                tone.header(),
                BRACKETS_BAR,
                BRACKETS_TITLE,
                tone.corner_class(),
            ]);
            crate::cn::unknown_classes(classes.as_ref())
        })
        .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn accent_is_a_line_and_not_a_fill() {
        let header = cn([HEADER_BASE, AsciiFrameTone::Accent.header()]);
        let classes = header.as_ref();
        assert!(classes.contains("border-b-2"));
        assert!(classes.contains("border-primary"));
        assert!(classes.contains("bg-card"));
        assert!(
            !classes.contains("bg-primary"),
            "the accent header is a rule, not a slab: {classes}"
        );
    }
}
