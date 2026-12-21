//! Open-source 24×24 pixel icons backed by Pixelarticons (MIT License).
//!
//! Source: Pixelarticons by Gerrit Halfmann (<https://github.com/halfmage/pixelarticons>).
//! Licensed under the MIT License — see `docs/licenses/Pixelarticons-MIT.txt`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;

use super::pixel_icon_data::PIXEL_ICONS;

const BASE: &str = "inline-flex shrink-0 items-center justify-center";

/// Visual size of a [`PixelIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PixelIconSize {
    /// 12px (`size-3`).
    Xs,
    /// 16px (`size-4`).
    Sm,
    /// 20px (`size-5`, default).
    #[default]
    Md,
    /// 24px (`size-6`).
    Lg,
    /// 32px (`size-8`).
    Xl,
}

impl PixelIconSize {
    fn class(self) -> &'static str {
        match self {
            PixelIconSize::Xs => "size-3",
            PixelIconSize::Sm => "size-4",
            PixelIconSize::Md => "size-5",
            PixelIconSize::Lg => "size-6",
            PixelIconSize::Xl => "size-8",
        }
    }
}

/// Semantic color tone of a [`PixelIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PixelIconTone {
    /// Standard ink (`text-foreground`).
    #[default]
    Default,
    /// Inherits the parent element's `currentColor` (ideal inside buttons and inverted surfaces).
    Inherit,
    /// Secondary quiet ink (`text-muted-foreground`).
    Muted,
    /// Braun signal-orange accent (`text-accent-foreground`).
    Primary,
    /// Destructive / error semantic (`text-destructive`).
    Danger,
}

impl PixelIconTone {
    fn class(self) -> &'static str {
        match self {
            PixelIconTone::Default => "text-foreground",
            PixelIconTone::Inherit => "",
            PixelIconTone::Muted => "text-muted-foreground",
            PixelIconTone::Primary => "text-accent-foreground",
            PixelIconTone::Danger => "text-destructive",
        }
    }
}

/// Looks up the inner SVG path markup for a named Pixelarticons glyph.
pub fn lookup_pixel_icon(name: &str) -> Option<&'static str> {
    PIXEL_ICONS
        .binary_search_by_key(&name, |&(icon_name, _)| icon_name)
        .ok()
        .map(|idx| PIXEL_ICONS[idx].1)
}

/// Returns every bundled Pixelarticons name in sorted order.
pub fn pixel_icon_names() -> impl ExactSizeIterator<Item = &'static str> {
    PIXEL_ICONS.iter().map(|&(name, _)| name)
}

fn svg_document_for(name: &str) -> ImageSrc {
    let inner = lookup_pixel_icon(name)
        .or_else(|| lookup_pixel_icon("warning-diamond"))
        .unwrap_or(PIXEL_ICONS[0].1);
    let markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" fill=\"currentColor\" viewBox=\"0 0 24 24\">{inner}</svg>"
    );
    ImageSrc::svg_markup(&markup)
}

/// Internal helper for rendering a decorative 24×24 pixel icon inside other `nsh-glyph` controls.
pub(crate) fn pixel_icon_inline(
    name: &'static str,
    size: PixelIconSize,
    tone: PixelIconTone,
) -> AnyElement {
    svg(svg_document_for(name))
        .accessibility_elements_hidden(true)
        .app_class(Some(cn([BASE, size.class(), tone.class()])))
        .into_element()
}

/// Props for [`PixelIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PixelIconProps {
    /// Pixelarticons icon name (for example `"home"`, `"terminal"`, `"search"`, `"wifi"`).
    #[prop(default = SharedString::from("home"))]
    pub name: Prop<SharedString>,
    /// Visual size.
    #[prop(default)]
    pub size: Prop<PixelIconSize>,
    /// Semantic color tone (`currentColor`).
    #[prop(default)]
    pub tone: Prop<PixelIconTone>,
    /// Spoken name when the icon carries meaning without adjacent text.
    #[prop(default)]
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A 24×24 open-source pixel icon (Pixelarticons · MIT License).
///
/// Renders inline vector SVG with `currentColor` so it inherits semantic theme
/// tokens crisply on every native and web host.
#[component]
pub fn PixelIcon(props: PixelIconProps) -> impl IntoElement {
    let name = props.name;
    let size = props.size;
    let tone = props.tone;
    let label = props.accessibility_label;
    view()
        .optional_label(label)
        .accessibility_elements_hidden(move || label.get().is_none())
        .app_class(move || Some(cn([BASE, size.get().class(), tone.get().class()])))
        .child(
            svg(move || svg_document_for(name.get().as_ref()))
                .app_class(move || Some(cn(["size-full", tone.get().class()]))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            BASE,
            "size-full",
            PixelIconSize::Xs.class(),
            PixelIconSize::Sm.class(),
            PixelIconSize::Md.class(),
            PixelIconSize::Lg.class(),
            PixelIconSize::Xl.class(),
            PixelIconTone::Default.class(),
            PixelIconTone::Muted.class(),
            PixelIconTone::Primary.class(),
            PixelIconTone::Danger.class(),
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn catalog_is_sorted_and_resolves_common_icons() {
        assert!(
            PIXEL_ICONS.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "PIXEL_ICONS must remain strictly sorted for binary search"
        );
        assert!(PIXEL_ICONS.len() >= 700);
        assert!(lookup_pixel_icon("home").is_some());
        assert!(lookup_pixel_icon("search").is_some());
        assert!(lookup_pixel_icon("terminal").is_some());
        assert!(lookup_pixel_icon("not-a-real-icon-name").is_none());
    }
}
