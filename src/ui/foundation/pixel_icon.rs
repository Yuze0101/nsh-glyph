//! Open-source 24×24 pixel icons backed by Pixelarticons (MIT License).
//!
//! Source: Pixelarticons by Gerrit Halfmann (<https://github.com/halfmage/pixelarticons>).
//! Licensed under the MIT License — see `docs/licenses/Pixelarticons-MIT.txt`.

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::cn::cn;

use super::dialect::Dialect;
use super::pixel_icon_data::PIXEL_ICONS;
use crate::ui::foundation::style::sx;

const BASE: &str = "inline-flex shrink-0 items-center justify-center";

/// The one-cell glyph used when a Pixelarticons name has no terminal mapping.
pub const TERMINAL_ICON_FALLBACK: &str = "●";

/// One-cell terminal fallbacks for Pixelarticons names.
///
/// The table is sorted by name for binary search. Every glyph is a single
/// display cell and avoids Braille rasterization, wide emoji and rare symbols.
const TERMINAL_ICON_GLYPHS: &[(&str, &str)] = &[
    ("archive", "▣"),
    ("arrow-bar-down", "↓"),
    ("arrow-down", "↓"),
    ("arrow-left", "←"),
    ("arrow-left-box", "←"),
    ("arrow-right", "→"),
    ("arrow-up", "↑"),
    ("arrow-up-right", "↗"),
    ("attachment", "@"),
    ("back", "←"),
    ("bell", "!"),
    ("book-open", "▤"),
    ("bookmark", "☆"),
    ("box", "▣"),
    ("bug", "!"),
    ("calendar", "▦"),
    ("chart", "▥"),
    ("check", "✓"),
    ("chevron-down", "▾"),
    ("chevron-left", "‹"),
    ("chevron-right", "›"),
    ("chevron-up", "▴"),
    ("chevrons-vertical", "⋮"),
    ("circle", "○"),
    ("circle-info", "i"),
    ("clock", "◷"),
    ("close", "×"),
    ("cloud", "○"),
    ("code", "#"),
    ("copy", "▤"),
    ("corner-down-left", "↵"),
    ("cpu", "▣"),
    ("decrease", "-"),
    ("delete", "X"),
    ("down", "↓"),
    ("download", "↓"),
    ("edit", "✎"),
    ("expand", "↗"),
    ("external-link", "↗"),
    ("eye", "◉"),
    ("eye-off", "Ø"),
    ("eyedropper", "✎"),
    ("file", "□"),
    ("file-text", "▤"),
    ("filter", "▽"),
    ("folder", "▰"),
    ("git-branch", "├"),
    ("git-commit", "●"),
    ("git-merge", "┬"),
    ("globe", "◎"),
    ("grid-2x2-2", "▦"),
    ("heart", "*"),
    ("home", "H"),
    ("image", "▣"),
    ("inbox", "▽"),
    ("increase", "+"),
    ("info-box", "i"),
    ("layout", "▦"),
    ("layout-solid", "■"),
    ("link", "↔"),
    ("list", "≡"),
    ("loader", "◌"),
    ("lock", "▣"),
    ("mail", "@"),
    ("mail-open", "▤"),
    ("menu", "≡"),
    ("mic", "M"),
    ("mic-off", "Ø"),
    ("minus", "-"),
    ("monitor", "▭"),
    ("moon", "◐"),
    ("more-horizontal", "…"),
    ("more-vertical", "⋮"),
    ("music", "♪"),
    ("new", "+"),
    ("open", "↗"),
    ("pencil", "✎"),
    ("phone", "▯"),
    ("play", "▸"),
    ("plus", "+"),
    ("plus-box", "⊞"),
    ("refresh", "↻"),
    ("save", "▣"),
    ("screenshot", "▣"),
    ("search", "/"),
    ("send", "→"),
    ("settings", "⚙"),
    ("settings-2", "⚙"),
    ("share", "↗"),
    ("sliders", "≡"),
    ("sparkles", "✦"),
    ("square-alert", "!"),
    ("star", "★"),
    ("sun", "☼"),
    ("syncing", "↻"),
    ("terminal", ">"),
    ("text-align-center", "≡"),
    ("text-align-left", "≡"),
    ("text-align-right", "≡"),
    ("trash", "X"),
    ("undo", "↶"),
    ("unlock", "□"),
    ("up", "↑"),
    ("upload", "↑"),
    ("user", "U"),
    ("video", "▸"),
    ("warning-diamond", "!"),
    ("wifi", "~"),
];

/// Looks up the one-cell terminal fallback glyph for `name`, if mapped.
pub fn lookup_terminal_icon_glyph(name: &str) -> Option<&'static str> {
    TERMINAL_ICON_GLYPHS
        .binary_search_by_key(&name, |&(icon_name, _)| icon_name)
        .ok()
        .map(|idx| TERMINAL_ICON_GLYPHS[idx].1)
}

/// Returns the one-cell terminal fallback glyph for a Pixelarticons `name`.
///
/// Unknown names resolve to [`TERMINAL_ICON_FALLBACK`], so the terminal never
/// falls back to rasterizing an SVG into Braille.
pub fn terminal_icon_glyph(name: &str) -> &'static str {
    lookup_terminal_icon_glyph(name).unwrap_or(TERMINAL_ICON_FALLBACK)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IconPresentation {
    Svg,
    Glyph(&'static str),
}

/// How an icon is presented in `dialect`: SVG on pixel surfaces, one-cell
/// text on the terminal Cell grid.
pub(crate) fn icon_presentation(dialect: Dialect, name: &str) -> IconPresentation {
    if dialect.has_pixel() {
        IconPresentation::Svg
    } else {
        IconPresentation::Glyph(terminal_icon_glyph(name))
    }
}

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
            PixelIconTone::Default => sx![ink],
            PixelIconTone::Inherit => "",
            PixelIconTone::Muted => sx![muted_ink],
            PixelIconTone::Primary => sx![signal_ink],
            PixelIconTone::Danger => sx![danger_ink],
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
///
/// On the terminal Cell grid the icon is a single text glyph instead of an SVG
/// that would rasterize into unreadable Braille.
pub(crate) fn pixel_icon_inline(
    name: &'static str,
    size: PixelIconSize,
    tone: PixelIconTone,
) -> AnyElement {
    match icon_presentation(Dialect::current(), name) {
        IconPresentation::Svg => svg(svg_document_for(name))
            .accessibility_elements_hidden(true)
            .app_class(Some(cn([BASE, size.class(), tone.class()])))
            .into_element(),
        IconPresentation::Glyph(glyph) => text(glyph)
            .accessibility_elements_hidden(true)
            .app_class(Some(cn([tone.class()])))
            .into_element(),
    }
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
/// Renders inline vector SVG with `currentColor` on pixel surfaces. On the
/// terminal Cell grid it renders one stable Unicode/ASCII glyph from
/// [`terminal_icon_glyph`] instead, so the terminal never rasterizes the SVG
/// into Braille.
#[component]
pub fn PixelIcon(props: PixelIconProps) -> impl IntoElement {
    let name = props.name;
    let size = props.size;
    let tone = props.tone;
    let label = props.accessibility_label;
    let dialect = Dialect::current();
    match icon_presentation(dialect, name.get_untracked().as_ref()) {
        IconPresentation::Glyph(_) => {
            text(move || SharedString::from(terminal_icon_glyph(name.get().as_ref())))
                .optional_label(label)
                .accessibility_elements_hidden(move || label.get().is_none())
                .app_class(move || Some(cn([tone.get().class()])))
                .into_element()
        }
        IconPresentation::Svg => view()
            .optional_label(label)
            .accessibility_elements_hidden(move || label.get().is_none())
            .app_class(move || Some(cn([BASE, size.get().class(), tone.get().class()])))
            .child(
                svg(move || svg_document_for(name.get().as_ref()))
                    .app_class(move || Some(cn(["size-full", tone.get().class()]))),
            )
            .into_element(),
    }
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

    #[test]
    fn terminal_fallback_table_is_sorted_and_every_glyph_is_one_cell() {
        use crate::ui::foundation::dialect::display_width;

        assert!(
            TERMINAL_ICON_GLYPHS
                .windows(2)
                .all(|pair| pair[0].0 < pair[1].0),
            "TERMINAL_ICON_GLYPHS must remain strictly sorted for binary search"
        );
        for &(name, glyph) in TERMINAL_ICON_GLYPHS {
            let mut chars = glyph.chars();
            let ch = chars.next().expect("terminal glyph is not empty");
            assert!(
                chars.next().is_none(),
                "{name} terminal glyph {glyph:?} must be exactly one character"
            );
            assert_eq!(
                display_width(glyph),
                1,
                "{name} terminal glyph {glyph:?} must occupy one display cell"
            );
            assert!(
                !('\u{2800}'..='\u{28FF}').contains(&ch),
                "{name} terminal glyph {glyph:?} must not be Braille"
            );
            assert!(
                !('\u{1F300}'..='\u{1FAFF}').contains(&ch),
                "{name} terminal glyph {glyph:?} must not be a wide emoji"
            );
        }
        assert_eq!(display_width(TERMINAL_ICON_FALLBACK), 1);
    }

    #[test]
    fn dot_code_icon_names_have_explicit_terminal_fallbacks() {
        const DOT_CODE_ICONS: [&str; 54] = [
            "archive",
            "arrow-down",
            "arrow-left-box",
            "arrow-up",
            "attachment",
            "back",
            "bookmark",
            "chart",
            "check",
            "chevron-down",
            "chevron-left",
            "chevron-right",
            "chevron-up",
            "clock",
            "close",
            "code",
            "copy",
            "download",
            "external-link",
            "eye",
            "eye-off",
            "file",
            "file-text",
            "folder",
            "git-branch",
            "git-commit",
            "git-merge",
            "globe",
            "inbox",
            "info-box",
            "layout",
            "layout-solid",
            "link",
            "mail",
            "mail-open",
            "menu",
            "monitor",
            "moon",
            "more-horizontal",
            "more-vertical",
            "pencil",
            "play",
            "plus",
            "plus-box",
            "refresh",
            "search",
            "send",
            "settings-2",
            "sparkles",
            "star",
            "sun",
            "terminal",
            "trash",
            "undo",
        ];
        for name in DOT_CODE_ICONS {
            assert!(
                lookup_terminal_icon_glyph(name).is_some(),
                "missing terminal glyph for {name}"
            );
        }
        assert_eq!(terminal_icon_glyph("back"), "←");
        assert_eq!(terminal_icon_glyph("settings"), "⚙");
        assert_eq!(terminal_icon_glyph("settings-2"), "⚙");
        assert_eq!(
            terminal_icon_glyph("not-a-real-icon-name"),
            TERMINAL_ICON_FALLBACK
        );
    }

    #[test]
    fn terminal_presentation_uses_glyphs_and_gui_keeps_svg() {
        for &(name, glyph) in TERMINAL_ICON_GLYPHS {
            assert_eq!(
                icon_presentation(Dialect::gui(), name),
                IconPresentation::Svg,
                "GUI must keep SVG for {name}"
            );
            assert_eq!(
                icon_presentation(Dialect::terminal(), name),
                IconPresentation::Glyph(glyph),
                "terminal must use its text glyph for {name}"
            );
        }
        assert_eq!(
            icon_presentation(Dialect::terminal(), "not-a-real-icon-name"),
            IconPresentation::Glyph(TERMINAL_ICON_FALLBACK)
        );
        assert_eq!(
            icon_presentation(Dialect::gui(), "not-a-real-icon-name"),
            IconPresentation::Svg
        );
    }
}
