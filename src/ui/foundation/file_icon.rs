//! File-type icons derived from a path or file name.

use nsh_core::prelude::*;

use super::pixel_icon::{
    PixelIconSize, PixelIconTone, TERMINAL_ICON_FALLBACK, pixel_icon, terminal_icon_glyph,
};

/// Resolves a file path or file name to a Pixelarticons icon name.
///
/// Pixelarticons has no per-language brand marks; this maps extensions into
/// stable categories (code, shell, config, markdown/docs, data, image,
/// archive, audio, video and generic file).
pub fn file_icon_name(path: &str) -> &'static str {
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .trim()
        .to_ascii_lowercase();
    if name.is_empty() {
        return "file";
    }
    match name.as_str() {
        ".env" | ".env.local" | ".env.development" | ".env.production" | ".env.test"
        | ".gitignore" | ".gitattributes" | ".editorconfig" | ".npmrc" | ".prettierrc"
        | ".eslintrc" | ".dockerignore" | "dockerfile" | "makefile" | "justfile"
        | "cmakelists.txt" | "procfile" | "brewfile" | "gemfile" | "rakefile" => {
            return "sliders";
        }
        "readme" | "readme.txt" | "license" | "licence" | "changelog" | "contributing" => {
            return "book-open";
        }
        _ => {}
    }
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension)
        .unwrap_or("");
    match extension {
        "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "py" | "pyi" | "go" | "java"
        | "kt" | "kts" | "swift" | "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "cs"
        | "rb" | "php" | "lua" | "zig" | "nim" | "ex" | "exs" | "erl" | "hs" | "scala" | "dart"
        | "vue" | "svelte" | "astro" | "css" | "scss" | "sass" | "less" | "html" | "htm"
        | "xml" | "sql" | "graphql" | "gql" | "proto" | "nix" | "ml" | "mli" | "r" | "pl"
        | "pm" => "code",
        "sh" | "bash" | "zsh" | "fish" | "ps1" | "bat" | "cmd" => "terminal",
        "json" | "jsonc" | "json5" | "toml" | "yaml" | "yml" | "ini" | "conf" | "config"
        | "cfg" | "env" | "properties" | "lock" | "editorconfig" => "sliders",
        "md" | "markdown" | "mdx" | "rst" | "adoc" | "org" => "book-open",
        "csv" | "tsv" | "xls" | "xlsx" | "ods" => "chart",
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "pages" => "book-open",
        "txt" | "text" | "log" | "out" | "diff" | "patch" => "file-text",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "ico" | "bmp" | "tif" | "tiff"
        | "avif" | "heic" => "image",
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "7z" | "rar" | "zst" => "archive",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => "music",
        "mp4" | "mov" | "webm" | "mkv" | "avi" | "m4v" => "video",
        _ => "file",
    }
}

/// Resolves a file path to its one-cell terminal icon glyph.
pub fn file_icon_glyph(path: &str) -> &'static str {
    let glyph = terminal_icon_glyph(file_icon_name(path));
    if glyph == TERMINAL_ICON_FALLBACK {
        terminal_icon_glyph("file")
    } else {
        glyph
    }
}

/// Props for [`FileIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileIconProps {
    /// File path or file name; its extension chooses the icon.
    pub path: Prop<SharedString>,
    /// Renders a directory row instead of a file.
    #[prop(default)]
    pub directory: Prop<bool>,
    /// Visual size on pixel surfaces.
    #[prop(default)]
    pub size: Prop<PixelIconSize>,
    /// Semantic color tone.
    #[prop(default)]
    pub tone: Prop<PixelIconTone>,
    /// Spoken name when the icon carries meaning without adjacent text.
    #[prop(default)]
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A file-type icon from Pixelarticons, with a one-cell terminal fallback.
#[component]
pub fn FileIcon(props: FileIconProps) -> impl IntoElement {
    let path = props.path;
    let directory = props.directory;
    pixel_icon()
        .name(move || {
            SharedString::from(if directory.get() {
                "folder"
            } else {
                file_icon_name(path.get().as_ref())
            })
        })
        .size(props.size)
        .tone(props.tone)
        .accessibility_label(props.accessibility_label)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut nsh_core::element::Registry) {
    registry.register::<FileIcon>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_common_file_types_to_categories() {
        let cases = [
            ("src/main.rs", "code"),
            ("src/App.tsx", "code"),
            ("styles.css", "code"),
            ("index.html", "code"),
            ("scripts/run.sh", "terminal"),
            ("package.json", "sliders"),
            ("Cargo.toml", "sliders"),
            (".github/workflows/ci.yml", "sliders"),
            ("Dockerfile", "sliders"),
            ("README.md", "book-open"),
            ("docs/report.pdf", "book-open"),
            ("data.csv", "chart"),
            ("photo.png", "image"),
            ("bundle.tar.gz", "archive"),
            ("song.flac", "music"),
            ("clip.mp4", "video"),
            ("notes.txt", "file-text"),
            ("unknown.bin", "file"),
        ];
        for (path, expected) in cases {
            assert_eq!(file_icon_name(path), expected, "{path}");
        }
    }

    #[test]
    fn every_category_has_a_one_cell_terminal_glyph() {
        use crate::ui::foundation::dialect::display_width;

        let categories = [
            "code",
            "terminal",
            "sliders",
            "book-open",
            "chart",
            "image",
            "archive",
            "music",
            "video",
            "file-text",
            "file",
            "folder",
        ];
        for category in categories {
            let glyph = terminal_icon_glyph(category);
            assert_ne!(glyph, TERMINAL_ICON_FALLBACK, "{category}");
            assert_eq!(display_width(glyph), 1, "{category}: {glyph:?}");
        }
        assert_eq!(file_icon_glyph("src/main.rs"), "#");
        assert_eq!(file_icon_glyph("data.csv"), "▥");
    }
}
