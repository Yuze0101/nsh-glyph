//! Presentation-dialect capabilities shared by every component.
//!
//! A component asks the dialect what it can draw instead of naming a platform:
//! the GUI draws in pixels with a pointer and hover, while the terminal draws
//! in character Cells and is driven from the keyboard. The semantic model,
//! props and `nsh/base` behavior stay the same in both dialects.

use nsh_core::prelude::*;

const BRAILLE_BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

/// Width of one terminal Cell in points, measured by the platform text engine.
pub(crate) fn cell_width() -> f32 {
    text_metrics("", "0").width.0.max(1.0)
}

/// Height of one terminal Cell in points, measured by the platform text engine.
pub(crate) fn cell_height() -> f32 {
    text_metrics("", "0").height.0.max(1.0)
}

/// Encodes a 5x5 LED dot mask into two rows of three Braille characters.
///
/// The top row holds dot rows 0-3 and the bottom row holds dot row 4 in its
/// first Braille dot row, so a 5x5 mask occupies two 3-Cell lines.
pub(crate) fn braille_5x5(mask: u32) -> [String; 2] {
    let mut top = String::with_capacity(3);
    let mut bottom = String::with_capacity(3);
    for cx in 0..3 {
        let mut top_mask = 0u32;
        let mut bottom_mask = 0u32;
        for dx in 0..2 {
            let x = cx * 2 + dx;
            if x >= 5 {
                continue;
            }
            for (dy, bit_row) in BRAILLE_BITS.iter().enumerate() {
                if mask & (1u32 << (dy * 5 + x)) != 0 {
                    top_mask |= bit_row[dx];
                }
                let y = 4 + dy;
                if y < 5 && mask & (1u32 << (y * 5 + x)) != 0 {
                    bottom_mask |= bit_row[dx];
                }
            }
        }
        top.push(char::from_u32(0x2800 | top_mask).unwrap_or('⠀'));
        bottom.push(char::from_u32(0x2800 | bottom_mask).unwrap_or('⠀'));
    }
    [top, bottom]
}

/// A presentation dialect's surface capabilities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dialect {
    terminal: bool,
    pixel: bool,
    pointer: bool,
    hover: bool,
}

impl Dialect {
    /// The dialect of the running app, derived from capability queries.
    pub fn current() -> Self {
        if nsh_base::terminal::is_terminal() {
            Self::terminal()
        } else {
            let desktop = is_desktop();
            Self {
                terminal: false,
                pixel: true,
                pointer: desktop,
                hover: desktop,
            }
        }
    }

    /// The desktop GUI pixel dialect.
    pub fn gui() -> Self {
        Self {
            terminal: false,
            pixel: true,
            pointer: true,
            hover: true,
        }
    }

    /// The terminal Cell dialect.
    pub fn terminal() -> Self {
        Self {
            terminal: true,
            pixel: false,
            pointer: false,
            hover: false,
        }
    }

    /// Whether this dialect is the terminal Cell grid.
    pub fn is_terminal(self) -> bool {
        self.terminal
    }

    /// Whether this dialect is the GUI pixel surface.
    pub fn is_gui(self) -> bool {
        !self.terminal
    }

    /// Whether sub-Cell pixels, fills, rings and shadows can be drawn.
    pub fn has_pixel(self) -> bool {
        self.pixel
    }

    /// Whether a pointing device can target individual controls.
    pub fn has_pointer(self) -> bool {
        self.pointer
    }

    /// Whether pointer hover exists for this dialect.
    pub fn has_hover(self) -> bool {
        self.hover
    }

    /// The width of one terminal Cell in points.
    pub fn cell_width(self) -> f32 {
        cell_width()
    }

    /// The height of one terminal Cell in points.
    pub fn cell_height(self) -> f32 {
        cell_height()
    }

    /// Grid columns available in `width`.
    ///
    /// The terminal counts character Cells; the GUI counts its 2-point pixel
    /// lattice columns.
    pub fn columns(self, width: Points) -> usize {
        let unit = if self.terminal {
            self.cell_width()
        } else {
            2.0
        };
        (width.0 / unit).floor().max(0.0) as usize
    }

    /// Grid columns available in `width` for an explicit Cell width.
    pub fn columns_for_cell(self, width: Points, cell_width: f32) -> usize {
        let unit = if self.terminal {
            cell_width.max(1.0)
        } else {
            2.0
        };
        (width.0 / unit).floor().max(0.0) as usize
    }

    /// A horizontal rule `len` cells wide.
    pub fn rule(self, len: usize) -> String {
        "─".repeat(len)
    }

    /// A vertical rule `len` cells tall.
    pub fn rule_vertical(self, len: usize) -> String {
        "│".repeat(len)
    }

    /// The checkable mark for `checked`.
    pub fn mark(self, checked: bool) -> &'static str {
        if checked { "[x]" } else { "[ ]" }
    }

    /// The indeterminate checkable mark.
    pub fn mark_indeterminate(self) -> &'static str {
        "[-]"
    }

    /// The single-choice mark for `checked`.
    pub fn radio(self, checked: bool) -> &'static str {
        if checked { "(•)" } else { "( )" }
    }

    /// Encodes a 5x5 LED mask into two Braille rows.
    pub fn encode_dot(self, mask: u32) -> [String; 2] {
        braille_5x5(mask)
    }

    /// The dialect's ellipsis: `…` in the terminal, `...` in the GUI.
    pub fn ellipsis(self) -> &'static str {
        if self.terminal { "…" } else { "..." }
    }

    /// Shortens `text` to `max_columns` display columns with a middle ellipsis,
    /// keeping the head and the tail. Wide characters count as two columns.
    pub fn truncate_middle(self, text: &str, max_columns: usize) -> String {
        let total = display_width(text);
        if total <= max_columns {
            return text.to_string();
        }
        let ellipsis = self.ellipsis();
        let ellipsis_width = display_width(ellipsis);
        if max_columns <= ellipsis_width {
            return ellipsis.chars().take(max_columns).collect();
        }
        let budget = max_columns - ellipsis_width;
        let head_budget = budget / 2;
        let tail_budget = budget - head_budget;
        let head = take_columns(text.chars(), head_budget);
        let tail = take_columns(text.chars().rev(), tail_budget)
            .chars()
            .rev()
            .collect::<String>();
        format!("{head}{ellipsis}{tail}")
    }

    /// Shortens `text` to `max_columns` display columns with an ellipsis at the
    /// start, keeping the end (for file paths).
    pub fn truncate_tail(self, text: &str, max_columns: usize) -> String {
        let total = display_width(text);
        if total <= max_columns {
            return text.to_string();
        }
        let ellipsis = self.ellipsis();
        let ellipsis_width = display_width(ellipsis);
        if max_columns <= ellipsis_width {
            return ellipsis.chars().take(max_columns).collect();
        }
        let tail = take_columns(text.chars().rev(), max_columns - ellipsis_width)
            .chars()
            .rev()
            .collect::<String>();
        format!("{ellipsis}{tail}")
    }

    /// A block meter of `width` cells for `ratio` in `0..=1`.
    pub fn meter(self, ratio: f32, width: usize) -> String {
        const PARTIAL: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
        let ratio = ratio.clamp(0.0, 1.0);
        let filled = ratio * width as f32;
        let full = filled.floor() as usize;
        let remaining = filled - full as f32;
        let mut out = String::with_capacity(width * 3);
        for index in 0..width {
            if index < full {
                out.push('█');
            } else if index == full && remaining >= 0.125 {
                out.push(PARTIAL[(remaining * 8.0).round().clamp(0.0, 7.0) as usize]);
            } else {
                out.push('░');
            }
        }
        out
    }

    /// The 10-frame Braille busy sequence.
    pub fn spinner_frames(self) -> [&'static str; 10] {
        ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"]
    }
}

/// Width of `text` in display columns: ASCII and box drawing are one column,
/// CJK and full-width characters are two.
pub fn display_width(text: &str) -> usize {
    text.chars().map(char_width).sum()
}

/// Width of one character in display columns.
pub fn char_width(ch: char) -> usize {
    let code = ch as u32;
    match code {
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        0x0300..=0x036F | 0x200B..=0x200D | 0xFE00..=0xFE0F => 0,
        _ => 1,
    }
}

fn take_columns(chars: impl Iterator<Item = char>, mut budget: usize) -> String {
    let mut out = String::new();
    for ch in chars {
        let width = char_width(ch);
        if width > budget {
            break;
        }
        out.push(ch);
        budget -= width;
    }
    out
}

/// Whether the running app uses the terminal Cell dialect.
pub fn is_terminal() -> bool {
    Dialect::current().is_terminal()
}

/// Whether the running app can draw sub-Cell pixels.
pub fn has_pixel() -> bool {
    Dialect::current().has_pixel()
}

/// Whether a pointing device can target controls.
pub fn has_pointer() -> bool {
    Dialect::current().has_pointer()
}

/// Whether pointer hover exists.
pub fn has_hover() -> bool {
    Dialect::current().has_hover()
}

/// Grid columns available in `width`.
pub fn columns(width: Points) -> usize {
    Dialect::current().columns(width)
}

/// A horizontal rule `len` cells wide.
pub fn rule(len: usize) -> String {
    Dialect::current().rule(len)
}

/// The checkable mark for `checked`.
pub fn mark(checked: bool) -> &'static str {
    Dialect::current().mark(checked)
}

/// Encodes a 5x5 LED dot mask into two Braille rows.
pub fn encode_dot(mask: u32) -> [String; 2] {
    Dialect::current().encode_dot(mask)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let entries = std::fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", dir.display()));
        for entry in entries {
            let path = entry.expect("directory entry").path();
            if path.is_dir() {
                collect_rust_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }

    #[test]
    fn components_query_dialect_capabilities_instead_of_platform_checks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui");
        let mut files = Vec::new();
        collect_rust_files(&root, &mut files);
        let forbidden = [
            "is_terminal(",
            "nsh_base::terminal",
            "platform_name",
            "is_desktop(",
            "target_os",
            "target_family",
            "target_pointer",
            "cfg!(target",
            "cfg(target",
        ];
        for path in files {
            let relative = path.strip_prefix(&root).unwrap_or(&path);
            if relative == Path::new("foundation/dialect.rs")
                || relative == Path::new("foundation/terminal.rs")
            {
                continue;
            }
            let source = std::fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
            for token in forbidden {
                assert!(
                    !source.contains(token),
                    "{} uses platform check `{token}`; query Dialect capabilities instead",
                    relative.display()
                );
            }
        }
    }

    #[test]
    fn gui_has_pixels_pointer_and_hover_while_terminal_does_not() {
        let gui = Dialect::gui();
        assert!(gui.is_gui());
        assert!(!gui.is_terminal());
        assert!(gui.has_pixel());
        assert!(gui.has_pointer());
        assert!(gui.has_hover());

        let terminal = Dialect::terminal();
        assert!(terminal.is_terminal());
        assert!(!terminal.is_gui());
        assert!(!terminal.has_pixel());
        assert!(!terminal.has_pointer());
        assert!(!terminal.has_hover());
    }

    #[test]
    fn marks_and_rules_are_ascii_cells() {
        let terminal = Dialect::terminal();
        assert_eq!(terminal.mark(true), "[x]");
        assert_eq!(terminal.mark(false), "[ ]");
        assert_eq!(terminal.mark_indeterminate(), "[-]");
        assert_eq!(terminal.radio(true), "(•)");
        assert_eq!(terminal.radio(false), "( )");
        assert_eq!(terminal.rule(3), "───");
        assert_eq!(terminal.rule_vertical(2), "││");
        assert_eq!(Dialect::gui().rule(2), "──");
    }

    #[test]
    fn terminal_and_gui_use_their_own_middle_ellipsis() {
        assert_eq!(Dialect::terminal().ellipsis(), "…");
        assert_eq!(Dialect::gui().ellipsis(), "...");
        assert_eq!(
            Dialect::terminal().truncate_middle("src/components/workspace.ts", 15),
            "src/com…pace.ts"
        );
        assert_eq!(
            Dialect::gui().truncate_middle("src/components/workspace.ts", 15),
            "src/co...ace.ts"
        );
        assert_eq!(
            Dialect::terminal().truncate_tail("src/components/workspace.ts", 12),
            "…orkspace.ts"
        );
        assert_eq!(
            Dialect::gui().truncate_tail("src/components/workspace.ts", 12),
            "...kspace.ts"
        );
    }

    #[test]
    fn truncation_counts_cjk_as_two_columns() {
        let terminal = Dialect::terminal();
        assert_eq!(display_width("构建"), 4);
        assert_eq!(display_width("ab构建"), 6);
        let clipped = terminal.truncate_middle("项目/组件/汇总.tsx", 12);
        assert!(display_width(&clipped) <= 12);
        assert!(clipped.contains('…'));
        assert!(clipped.starts_with('项'));
        assert!(clipped.ends_with("tsx"));
    }

    #[test]
    fn columns_count_cells_on_the_terminal_and_lattice_columns_on_gui() {
        let terminal = Dialect::terminal();
        assert_eq!(terminal.columns_for_cell(Points(80.0), 8.0), 10);
        assert_eq!(terminal.columns_for_cell(Points(7.0), 8.0), 0);
        let gui = Dialect::gui();
        assert_eq!(gui.columns_for_cell(Points(80.0), 8.0), 40);
        assert_eq!(gui.columns(Points(80.0)), 40);
    }

    #[test]
    fn meter_fills_whole_and_partial_cells() {
        let terminal = Dialect::terminal();
        assert_eq!(terminal.meter(0.0, 4), "░░░░");
        assert_eq!(terminal.meter(1.0, 4), "████");
        assert_eq!(terminal.meter(0.5, 4), "██░░");
        assert_eq!(terminal.meter(0.6, 5), "███░░");
        assert_eq!(terminal.meter(2.0, 3), "███");
        assert_eq!(terminal.meter(-1.0, 3), "░░░");
    }

    #[test]
    fn an_empty_mask_is_blank_braille() {
        assert_eq!(
            Dialect::terminal().encode_dot(0),
            ["⠀⠀⠀".to_string(), "⠀⠀⠀".to_string()]
        );
    }

    #[test]
    fn dots_land_on_their_braille_cells() {
        let [top, bottom] = braille_5x5(1 << (2 * 5 + 2));
        assert_eq!(top, "⠀⠄⠀");
        assert_eq!(bottom, "⠀⠀⠀");
        let [top, bottom] = braille_5x5(1 << (4 * 5));
        assert_eq!(top, "⠀⠀⠀");
        assert_eq!(bottom, "⠁⠀⠀");
    }

    #[test]
    fn every_dot_of_the_corner_mask_lands_in_its_own_dot() {
        let [top, bottom] = braille_5x5(1 | (1 << 4) | (1 << 20) | (1 << 24));
        assert_eq!(top.chars().count(), 3);
        assert_eq!(bottom.chars().count(), 3);
        assert_ne!(top, "⠀⠀⠀");
        assert_ne!(bottom, "⠀⠀⠀");
    }
}
