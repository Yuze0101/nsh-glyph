//! Runtime themes: the built-in palettes and the switch between them.
//!
//! `nsh-glyph` reads the app's design tokens exactly as `nsh/base` does, so a
//! theme is a theme file (`{ "cssVars": ... }`) and the switch sets the
//! core's tokens: the components follow at once, and so do the classes and
//! platform controls that name them.

use std::sync::{LazyLock, Mutex};

use nsh_core::element::{FONT_MONO, FONT_SANS, Tokens};
use nsh_core::prelude::*;

static CURRENT_THEME: LazyLock<Mutex<String>> =
    LazyLock::new(|| Mutex::new(String::from("default")));
static APP_TOKENS: LazyLock<Mutex<Option<Tokens>>> = LazyLock::new(|| Mutex::new(None));
const FONT_DISPLAY: &str = "font-display";

fn remember_app_tokens() {
    let mut captured = APP_TOKENS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if captured.is_none() {
        *captured = Some((*tokens()).clone());
    }
}

fn app_tokens_snapshot() -> Option<Tokens> {
    APP_TOKENS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

/// Runtime font-family overrides for the active theme. Every field is a CSS
/// font-family list; `None` leaves that token as the selected theme (or the
/// current tokens, for `setFonts`) leaves it.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ThemeFonts {
    /// Overrides the theme's `font-mono` token — used by most nsh-glyph
    /// components and all code/terminal surfaces. Keep it monospaced for
    /// code and ASCII diagrams.
    #[prop(skip_none)]
    pub font_mono: Option<SharedString>,
    /// Overrides the theme's `font-display` token — used by display headings
    /// and large numerals.
    #[prop(skip_none)]
    pub font_display: Option<SharedString>,
    /// Overrides the theme's `font-sans` token — used by text/classes that
    /// explicitly name `font-sans`.
    #[prop(skip_none)]
    pub font_sans: Option<SharedString>,
}

impl ThemeFonts {
    /// Whether no family was set.
    pub fn is_empty(&self) -> bool {
        self.font_mono.is_none() && self.font_display.is_none() && self.font_sans.is_none()
    }
}

fn set_font_token(tokens: &mut Tokens, key: &str, family: Option<&SharedString>) {
    let Some(family) = family else {
        return;
    };
    let family = family.trim();
    if !family.is_empty() {
        tokens.set_font(key, family.to_owned());
    }
}

fn apply_fonts(tokens: &mut Tokens, fonts: &ThemeFonts) {
    set_font_token(tokens, FONT_MONO, fonts.font_mono.as_ref());
    set_font_token(tokens, FONT_DISPLAY, fonts.font_display.as_ref());
    set_font_token(tokens, FONT_SANS, fonts.font_sans.as_ref());
}

/// A built-in theme: its id, its name and its theme file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeInfo {
    /// The id `select_theme` takes, such as `"ascii"`.
    pub id: &'static str,
    /// The name shown in a picker.
    pub name: &'static str,
    /// The theme file, as a `nsh.json` `"theme"` would carry it.
    pub file: &'static str,
}

/// The built-in themes, in picker order.
pub const THEMES: &[ThemeInfo] = &[
    ThemeInfo {
        id: "ascii",
        name: "ASCII Terminal",
        file: include_str!("themes/ascii/theme.json"),
    },
    ThemeInfo {
        id: "amber",
        name: "Amber Phosphor",
        file: include_str!("themes/amber/theme.json"),
    },
    ThemeInfo {
        id: "monochrome",
        name: "Monochrome",
        file: include_str!("themes/monochrome/theme.json"),
    },
];

/// The theme named `id`, if it is built in.
pub fn theme_of(id: &str) -> Option<&'static ThemeInfo> {
    THEMES.iter().find(|theme| theme.id == id)
}

/// The tokens a theme file names, over shadcn's default tokens.
fn tokens_of(theme: &ThemeInfo) -> Option<nsh_core::element::Tokens> {
    match nsh_base::Theme::from_json(theme.file) {
        Ok(theme) => Some(theme.into_tokens()),
        Err(error) => {
            log::warn!("theme `{}`: {error}", theme.id);
            None
        }
    }
}

/// Draws the app with the built-in theme `id` (an id the catalogue does not
/// name leaves the tokens as they are), then applies optional font overrides.
/// `"default"` (or empty) restores the app's own tokens captured before the
/// first theme/font change.
pub fn select_theme_with_fonts(id: &str, fonts: Option<&ThemeFonts>) {
    remember_app_tokens();
    let normalized = if id.is_empty() { "default" } else { id };
    let mut tokens = if normalized == "default" {
        app_tokens_snapshot().unwrap_or_else(|| (*tokens()).clone())
    } else {
        let Some(theme) = theme_of(normalized) else {
            log::warn!("theme `{normalized}` is not built in");
            return;
        };
        let Some(tokens) = tokens_of(theme) else {
            return;
        };
        tokens
    };
    if let Some(fonts) = fonts {
        apply_fonts(&mut tokens, fonts);
    }
    nsh_core::element::set_tokens(tokens);
    *CURRENT_THEME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = normalized.to_owned();
}

/// Draws the app with the built-in theme `id`, keeping the theme's own fonts.
pub fn select_theme(id: &str) {
    select_theme_with_fonts(id, None);
}

/// Applies `fonts` over the current design tokens, preserving the active
/// theme's colors and every font token not named.
pub fn set_theme_fonts(fonts: &ThemeFonts) {
    remember_app_tokens();
    let mut tokens = (*tokens()).clone();
    apply_fonts(&mut tokens, fonts);
    nsh_core::element::set_tokens(tokens);
}

/// Restores the active theme's own fonts (and its colors, for a built-in
/// theme; the captured app tokens for `default`).
pub fn reset_theme_fonts() {
    let id = CURRENT_THEME
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    select_theme_with_fonts(&id, None);
}

/// The module `Theme` of `nsh-glyph`: `selectTheme(id, fonts?)`,
/// `setFonts(fonts)`, `resetFonts()`, `currentThemeId()` and the catalogue.
#[module]
#[derive(Debug)]
pub struct Theme;

#[module]
impl Theme {
    /// The built-in theme ids, in picker order.
    pub fn themes() -> Vec<String> {
        THEMES.iter().map(|theme| theme.id.to_owned()).collect()
    }

    /// The id of the theme `select_theme` last picked (`"default"` until
    /// one is: the app's own `theme.json`).
    pub fn current_theme_id() -> String {
        CURRENT_THEME
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Draws the app with the built-in theme `id`, such as `"amber"`, and
    /// optionally overrides its font families without changing its colors.
    /// An unknown id changes nothing; `"default"` restores the app's tokens.
    /// `fonts` fields are CSS font-family lists; omitted fields keep the
    /// selected theme's family.
    pub fn select_theme(id: String, fonts: Option<ThemeFonts>, _cx: &mut ModuleCx) {
        select_theme_with_fonts(&id, fonts.as_ref());
    }

    /// Applies font overrides over the current tokens, preserving the active
    /// theme's colors. Fields omitted or empty leave that font unchanged.
    pub fn set_fonts(fonts: ThemeFonts, _cx: &mut ModuleCx) {
        set_theme_fonts(&fonts);
    }

    /// Restores the active theme's own fonts (and the selected theme's
    /// tokens; `"default"` restores the app's captured tokens).
    pub fn reset_fonts(_cx: &mut ModuleCx) {
        reset_theme_fonts();
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.module::<Theme>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_file_parses() {
        for theme in THEMES {
            let parsed = nsh_base::Theme::from_json(theme.file)
                .unwrap_or_else(|error| panic!("theme {} does not parse: {error}", theme.id));
            assert!(parsed.color("background").is_some());
            assert!(parsed.color("primary").is_some());
        }
    }

    #[test]
    fn built_in_themes_share_the_cross_platform_font_stacks() {
        const MONO: &str = "\"JetBrains Mono\", \"JetBrainsMono Nerd Font\", Menlo, Consolas, \"SF Mono\", \"Liberation Mono\", \"DejaVu Sans Mono\", \"Noto Sans Mono CJK SC\", \"PingFang SC\", \"Microsoft YaHei\", monospace";
        const DISPLAY: &str = "\"Doto\", \"Doto Black\", \"JetBrains Mono\", \"JetBrainsMono Nerd Font\", Menlo, Consolas, \"SF Mono\", \"Liberation Mono\", \"DejaVu Sans Mono\", \"Noto Sans Mono CJK SC\", \"PingFang SC\", \"Microsoft YaHei\", monospace";

        for theme in THEMES {
            let parsed = nsh_base::Theme::from_json(theme.file)
                .unwrap_or_else(|error| panic!("theme {} does not parse: {error}", theme.id));
            assert_eq!(
                parsed.font("font-mono").as_deref(),
                Some(MONO),
                "{}",
                theme.id
            );
            assert_eq!(
                parsed.font("font-display").as_deref(),
                Some(DISPLAY),
                "{}",
                theme.id
            );
        }

        let families: Vec<_> = nsh_core::font_families(MONO).collect();
        assert_eq!(
            families,
            [
                nsh_core::FamilyName::Named("JetBrains Mono"),
                nsh_core::FamilyName::Named("JetBrainsMono Nerd Font"),
                nsh_core::FamilyName::Named("Menlo"),
                nsh_core::FamilyName::Named("Consolas"),
                nsh_core::FamilyName::Named("SF Mono"),
                nsh_core::FamilyName::Named("Liberation Mono"),
                nsh_core::FamilyName::Named("DejaVu Sans Mono"),
                nsh_core::FamilyName::Named("Noto Sans Mono CJK SC"),
                nsh_core::FamilyName::Named("PingFang SC"),
                nsh_core::FamilyName::Named("Microsoft YaHei"),
                nsh_core::FamilyName::Monospace,
            ]
        );
    }

    #[test]
    fn runtime_font_overrides_preserve_theme_colors_and_other_tokens() {
        let ascii = theme_of("ascii").expect("ascii");
        let base = tokens_of(ascii).expect("tokens");
        let background = base.color("background");
        let primary = base.color("primary");
        let base_mono = base.font("font-mono").cloned();
        let mut tokens = base.clone();
        let fonts = ThemeFonts {
            font_mono: Some(SharedString::from("\"Menlo\", monospace")),
            font_display: Some(SharedString::from("Georgia, serif")),
            font_sans: Some(SharedString::from("system-ui, sans-serif")),
        };
        apply_fonts(&mut tokens, &fonts);
        assert_eq!(tokens.color("background"), background);
        assert_eq!(tokens.color("primary"), primary);
        assert_eq!(
            tokens.font("font-mono").map(|family| family.as_ref()),
            Some("\"Menlo\", monospace")
        );
        assert_eq!(
            tokens.font("font-display").map(|family| family.as_ref()),
            Some("Georgia, serif")
        );
        assert_eq!(
            tokens.font("font-sans").map(|family| family.as_ref()),
            Some("system-ui, sans-serif")
        );

        let mut untouched = base;
        apply_fonts(&mut untouched, &ThemeFonts::default());
        assert_eq!(untouched.font("font-mono").cloned(), base_mono);
    }

    #[test]
    fn themes_have_unique_ids_and_names() {
        let ids: Vec<_> = THEMES.iter().map(|theme| theme.id).collect();
        let names: Vec<_> = THEMES.iter().map(|theme| theme.name).collect();
        assert_eq!(
            ids.len(),
            ids.iter().collect::<std::collections::BTreeSet<_>>().len()
        );
        assert_eq!(
            names.len(),
            names
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
        );
    }

    #[test]
    fn theme_of_finds_the_catalogue() {
        assert_eq!(
            theme_of("ascii").map(|theme| theme.name),
            Some("ASCII Terminal")
        );
        assert!(theme_of("nope").is_none());
    }
}
