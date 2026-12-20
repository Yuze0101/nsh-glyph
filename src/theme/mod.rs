//! Runtime themes: the built-in palettes and the switch between them.
//!
//! `nsh-glyph` reads the app's design tokens exactly as `nsh/base` does, so a
//! theme is a theme file (`{ "cssVars": ... }`) and the switch sets the
//! core's tokens: the components follow at once, and so do the classes and
//! platform controls that name them.

use std::sync::{Mutex, OnceLock};

use nsh_core::prelude::*;

static CURRENT_THEME: OnceLock<Mutex<String>> = OnceLock::new();

fn current_theme() -> &'static Mutex<String> {
    CURRENT_THEME.get_or_init(|| Mutex::new(String::from("default")))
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
/// name leaves the tokens as they are).
pub fn select_theme(id: &str) {
    // `default` (or empty) restores the app's own theme file; the crate cannot
    // re-read it, so it leaves the current tokens as they are.
    if id.is_empty() || id == "default" {
        return;
    }
    let Some(theme) = theme_of(id) else {
        log::warn!("theme `{id}` is not built in");
        return;
    };
    if let Some(tokens) = tokens_of(theme) {
        nsh_core::element::set_tokens(tokens);
    }
}

/// The module `Theme` of `nsh-glyph`: `selectTheme(id)`, `currentThemeId()`
/// and the catalogue.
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
        current_theme()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Draws the app with the built-in theme `id`, such as `"amber"`; an
    /// unknown id changes nothing.
    pub fn select_theme(id: String, _cx: &mut ModuleCx) {
        select_theme(&id);
        *current_theme()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = id;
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
        const MONO: &str = "\"JetBrains Mono\", \"JetBrainsMono Nerd Font\", Menlo, Consolas, \"SF Mono\", \"Noto Sans Mono CJK SC\", \"PingFang SC\", \"Microsoft YaHei\", \"Liberation Mono\", monospace";
        const DISPLAY: &str = "\"Doto\", \"JetBrains Mono\", \"JetBrainsMono Nerd Font\", Menlo, Consolas, \"SF Mono\", \"Noto Sans Mono CJK SC\", \"PingFang SC\", \"Microsoft YaHei\", monospace";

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
                nsh_core::FamilyName::Named("Noto Sans Mono CJK SC"),
                nsh_core::FamilyName::Named("PingFang SC"),
                nsh_core::FamilyName::Named("Microsoft YaHei"),
                nsh_core::FamilyName::Named("Liberation Mono"),
                nsh_core::FamilyName::Monospace,
            ]
        );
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
