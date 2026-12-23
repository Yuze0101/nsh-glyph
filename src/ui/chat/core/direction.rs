//! Incoming, outgoing and system message direction.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::foundation::style::sx;

const MARKER: &str = sx!["shrink-0 pt-0.5", mono, body, "font-bold", signal_ink];

/// The direction of a chat message.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChatDirection {
    /// From the other participant.
    #[default]
    Incoming,
    /// From the current user.
    Outgoing,
    /// A system event, not a participant.
    System,
}

/// The writing direction of a chat surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TextDirection {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

impl TextDirection {
    fn layout(self) -> LayoutDirection {
        match self {
            TextDirection::Ltr => LayoutDirection::Ltr,
            TextDirection::Rtl => LayoutDirection::Rtl,
        }
    }
}

#[derive(Clone, Copy)]
struct DirectionContext(Prop<TextDirection>);

/// Props for [`DirectionProvider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectionProviderProps {
    /// Left-to-right or right-to-left text direction.
    #[prop(default)]
    pub direction: Prop<TextDirection>,
    /// The content laid out in that direction.
    pub children: Prop<Children>,
}

impl ChatDirection {
    fn classes(self) -> &'static str {
        match self {
            ChatDirection::Incoming => "flex w-full flex-row items-start justify-start gap-2",
            ChatDirection::Outgoing => {
                "flex w-full flex-row-reverse items-start justify-start gap-2"
            }
            ChatDirection::System => "flex w-full flex-row items-center justify-center gap-2",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            ChatDirection::Incoming => "arrow-left",
            ChatDirection::Outgoing => "arrow-right",
            ChatDirection::System => "info-box",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            ChatDirection::Incoming => "←",
            ChatDirection::Outgoing => "→",
            ChatDirection::System => "[i]",
        }
    }

    fn label(self) -> &'static str {
        match self {
            ChatDirection::Incoming => "Incoming message",
            ChatDirection::Outgoing => "Outgoing message",
            ChatDirection::System => "System message",
        }
    }
}

/// Props for [`Direction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DirectionProps {
    /// The message direction.
    #[prop(default)]
    pub direction: Prop<ChatDirection>,
    /// A spoken label overriding the direction's default.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The content whose direction is set.
    pub children: Prop<Children>,
}

/// Aligns chat content and adds a printable-ASCII direction marker.
#[component]
pub fn Direction(props: DirectionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Group)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from(props.direction.get().label()))
        })
        .app_class(move || Some(SharedString::from(props.direction.get().classes())))
        .child(
            view()
                .app_class(Some(SharedString::from(MARKER)))
                .accessibility_elements_hidden(true)
                .child(dynamic(move || {
                    let direction = props.direction.get();
                    if Dialect::current().has_pixel() {
                        pixel_icon_inline(
                            direction.icon(),
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        )
                    } else {
                        text(direction.glyph()).into_element()
                    }
                })),
        )
        .child(props.children)
}

/// A provider carrying writing direction for nested chat content.
#[component]
pub fn DirectionProvider(props: DirectionProviderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(DirectionContext(props.direction));
    view()
        .direction(move || props.direction.get().layout())
        .child(props.children)
}

/// The writing direction of the nearest [`DirectionProvider`].
pub fn use_direction() -> TextDirection {
    use_context::<DirectionContext>()
        .map(|DirectionContext(direction)| direction.get())
        .unwrap_or_else(|| {
            if nsh_core::element::layout_rtl() {
                TextDirection::Rtl
            } else {
                TextDirection::Ltr
            }
        })
}

impl DirectionElement {
    /// `.direction(ChatDirection::Outgoing)`.
    pub fn outgoing(self) -> Self {
        self.direction(ChatDirection::Outgoing)
    }

    /// `.direction(ChatDirection::System)`.
    pub fn system(self) -> Self {
        self.direction(ChatDirection::System)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Direction>();
    registry.register::<DirectionProvider>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown: Vec<String> = [
            ChatDirection::Incoming,
            ChatDirection::Outgoing,
            ChatDirection::System,
        ]
        .into_iter()
        .flat_map(|direction| {
            crate::cn::unknown_classes(&format!("{} {MARKER}", direction.classes()))
        })
        .collect();
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn arrows_point_toward_and_away_from_the_reader() {
        assert_eq!(ChatDirection::Incoming.icon(), "arrow-left");
        assert_eq!(ChatDirection::Outgoing.icon(), "arrow-right");
        assert_eq!(ChatDirection::Incoming.glyph(), "←");
        assert_eq!(ChatDirection::Outgoing.glyph(), "→");
        assert_eq!(ChatDirection::System.glyph(), "[i]");
    }
}
