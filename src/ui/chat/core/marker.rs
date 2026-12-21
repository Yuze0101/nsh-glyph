//! Conversation markers, after shadcn/ui's `marker.tsx`: a line in a
//! conversation that is not a message.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::pixel_icon;

/// How a marker looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MarkerVariant {
    /// A line of muted text.
    #[default]
    Default,
    /// Centered between two rules.
    Separator,
    /// Over a rule.
    Border,
}

const MARKER: &str = "group/marker relative flex min-h-4 w-full items-center gap-2 text-left \
    font-mono text-[13px] text-muted-foreground";
const LINK: &str = "underline underline-offset-3 hover:text-foreground";
const FOCUS: &str = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const RULE_BEFORE: &str = "mr-1 h-px min-w-0 flex-1 bg-border";
const RULE_AFTER: &str = "ml-1 h-px min-w-0 flex-1 bg-border";
const ICON: &str = "size-4 shrink-0";
const CONTENT: &str = "min-w-0 group-data-variant-separator/marker:flex-none \
    group-data-variant-separator/marker:text-center";

impl MarkerVariant {
    fn classes(self) -> &'static str {
        match self {
            MarkerVariant::Default | MarkerVariant::Separator => "",
            MarkerVariant::Border => "border-b border-border pb-2",
        }
    }
}

fn marker_classes(variant: MarkerVariant, link: bool, pressable: bool) -> SharedString {
    cn([
        MARKER,
        variant.classes(),
        if link { LINK } else { "" },
        if pressable { FOCUS } else { "" },
    ])
}

/// The props of [`Marker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerProps {
    /// `default`, `separator` or `border`.
    #[prop(default)]
    pub variant: Prop<MarkerVariant>,
    /// Takes presses, as shadcn's `asChild` marker that is a `<button>`.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Takes presses and looks like a link, as shadcn's `asChild` marker
    /// that is an `<a>`.
    #[prop(default)]
    pub link: Prop<bool>,
    /// What screen readers say for a pressable marker, in place of its
    /// texts.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// A [`MarkerIcon`] and a [`MarkerContent`].
    pub children: Prop<Children>,
}

/// The events of a [`Marker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkerEvent {
    /// A pressable or link marker was pressed.
    Press,
}

/// A line of the conversation that is not a message: an event, a status,
/// a divider.
#[component]
pub fn Marker(props: MarkerProps, cx: Scope<MarkerEvent>) -> impl IntoElement {
    let link = props.link.get_untracked();
    let pressable = link || props.pressable.get_untracked();
    let separator = move || props.variant.get() == MarkerVariant::Separator;
    let marker = view()
        .group_named("marker")
        .app_class(move || Some(marker_classes(props.variant.get(), link, pressable)))
        .project_data("variant-separator", separator)
        .child(when(separator, || {
            view().app_class(Some(SharedString::from(RULE_BEFORE)))
        }))
        .child(props.children)
        .child(when(separator, || {
            view().app_class(Some(SharedString::from(RULE_AFTER)))
        }));
    if !pressable {
        return marker;
    }
    marker
        .role(if link {
            AccessibilityRole::Link
        } else {
            AccessibilityRole::Button
        })
        .optional_label(move || props.accessibility_label.get())
        .focusable(true)
        .cursor_pointer()
        .on_press(move || cx.emit(MarkerEvent::Press))
}

/// The props of [`MarkerIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerIconProps {
    /// A Pixelarticons icon name, 16 points.
    pub icon: Prop<Option<SharedString>>,
    /// Another 16-point glyph in place of `icon`.
    pub children: Prop<Children>,
}

/// The marker's icon, hidden from screen readers.
#[component]
pub fn MarkerIcon(props: MarkerIconProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let icon = props.icon;
    view()
        .app_class(Some(SharedString::from(ICON)))
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            icon.get().map(|name| {
                pixel_icon::pixel_icon()
                    .name(name)
                    .size(pixel_icon::PixelIconSize::Sm)
                    .tone(pixel_icon::PixelIconTone::Inherit)
                    .into_element()
            })
        }))
        .child(props.children)
}

/// The props of [`MarkerContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkerContentProps {
    /// The text.
    pub text: Prop<Option<SharedString>>,
    /// Content after the text.
    pub children: Prop<Children>,
}

/// What the marker says; centered between the rules of a separator.
#[component]
pub fn MarkerContent(props: MarkerContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.text;
    view()
        .app_class(Some(SharedString::from(CONTENT)))
        .child(dynamic(move || {
            label.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

impl MarkerElement {
    /// `.variant(MarkerVariant::Separator)`.
    pub fn separator(self) -> Self {
        self.variant(MarkerVariant::Separator)
    }

    /// `.variant(MarkerVariant::Border)`.
    pub fn border(self) -> Self {
        self.variant(MarkerVariant::Border)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Marker>();
    registry.register::<MarkerContent>();
    registry.register::<MarkerIcon>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![cn([RULE_BEFORE, RULE_AFTER, ICON, CONTENT])];
        for variant in [
            MarkerVariant::Default,
            MarkerVariant::Separator,
            MarkerVariant::Border,
        ] {
            for link in [false, true] {
                for pressable in [false, true] {
                    all.push(marker_classes(variant, link, pressable));
                }
            }
        }
        for classes in all {
            let unknown = crate::cn::unknown_classes(classes.as_ref());
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }
}
