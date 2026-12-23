//! A character-grid, Braille 2x4 and LED dot matrix renderer.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::style::sx;

const BASE: &str = sx![
    "inline-flex flex-col border",
    line,
    card_bg,
    "p-2",
    mono,
    meta,
    "leading-none",
    ink
];
const ROW: &str = "flex flex-row";
const CELL: &str = "w-[7px] text-center";
const BRAILLE_ROW: &str = sx![
    "whitespace-nowrap",
    mono,
    "text-xs leading-none tracking-normal"
];
const LED_GRID: &str = "flex flex-col gap-[2px]";
const LED_ROW: &str = "flex flex-row gap-[2px]";
const LED_DOT_BASE: &str = sx!["size-[5px] shrink-0", square];
const LED_OFF: &str = sx![muted_bg];

/// The rendering mode of a [`DotMatrix`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotMatrixMode {
    /// One character cell per value using [`DotRamp`] and optional Bayer dithering.
    #[default]
    Characters,
    /// Packs every 2x4 block of values into a single Unicode Braille cell (`U+2800..=U+28FF`),
    /// multiplying visual density by 8x while staying pure selectable text.
    Braille,
    /// Renders physical lit/unlit square LED / flip-dot pixels.
    Led,
}

/// The foreground tone of lit cells in a [`DotMatrix`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotMatrixTone {
    /// Page ink.
    #[default]
    Default,
    /// Theme accent (acid green / amber phosphor).
    Accent,
    /// Destructive / alert tone.
    Danger,
    /// Quiet muted ink.
    Muted,
}

impl DotMatrixTone {
    fn text_class(self) -> &'static str {
        match self {
            DotMatrixTone::Default => sx![ink],
            DotMatrixTone::Accent => sx![signal_ink],
            DotMatrixTone::Danger => sx![danger_ink],
            DotMatrixTone::Muted => sx![muted_ink],
        }
    }

    fn led_on_class(self) -> &'static str {
        match self {
            DotMatrixTone::Default => sx![ink_bg],
            DotMatrixTone::Accent => sx![signal_bg],
            DotMatrixTone::Danger => sx![danger_bg],
            DotMatrixTone::Muted => sx![muted_ink_bg],
        }
    }

    fn border_class(self) -> &'static str {
        match self {
            DotMatrixTone::Default | DotMatrixTone::Muted => sx![line],
            DotMatrixTone::Accent => sx![signal_line],
            DotMatrixTone::Danger => sx![danger_line],
        }
    }
}

/// The character ramp a [`DotMatrix`] maps its depth values to in `Characters` mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotRamp {
    /// Unicode shade blocks: ` ░▒▓█`.
    #[default]
    Shade,
    /// Unicode Braille density ramp: `⠀⠁⠃⠇⠏⠟⠿⡿⣿`.
    Braille,
    /// A four-step ASCII dot ramp: ` .:+*`.
    Dots,
    /// A ten-step ASCII tone ramp: ` .:-=+*#%@`.
    Ascii,
    /// A three-step ASCII block ramp: ` .#`.
    Block,
}

impl DotRamp {
    fn glyphs(self) -> &'static [char] {
        match self {
            DotRamp::Shade => &[' ', '░', '▒', '▓', '█'],
            DotRamp::Braille => &['⠀', '⠁', '⠃', '⠇', '⠏', '⠟', '⠿', '⡿', '⣿'],
            DotRamp::Dots => &[' ', '.', ':', '+', '*'],
            DotRamp::Ascii => &[' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'],
            DotRamp::Block => &[' ', '.', '#'],
        }
    }
}

/// Props for [`DotMatrix`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DotMatrixProps {
    /// Columns of cells (or sub-dots in `Braille` mode).
    #[prop(default = 24)]
    pub columns: Prop<u32>,
    /// Rows of cells (or sub-dots in `Braille` mode).
    #[prop(default = 10)]
    pub rows: Prop<u32>,
    /// One depth per cell, row-major, from 0 (empty) to 1 (solid). Missing
    /// cells read as 0.
    pub values: Prop<Vec<f32>>,
    /// Rendering mode: character ramp, 2x4 Braille, or physical LED dots.
    #[prop(default)]
    pub mode: Prop<DotMatrixMode>,
    /// The glyph ramp used in `Characters` mode.
    #[prop(default)]
    pub ramp: Prop<DotRamp>,
    /// Foreground tone for lit cells and frame highlight.
    #[prop(default)]
    pub tone: Prop<DotMatrixTone>,
    /// Applies a 4x4 Bayer threshold before mapping values.
    #[prop(default = true)]
    pub dither: Prop<bool>,
    /// Hides the matrix from assistive technology.
    #[prop(default = true)]
    pub decorative: Prop<bool>,
    /// Spoken label when not decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The 4x4 Bayer threshold matrix, from 0 to 15.
const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

/// Unicode Braille dot bit positions for (dx in 0..2, dy in 0..4).
const BRAILLE_BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

fn is_lit(value: f32, dither: bool, x: usize, y: usize) -> bool {
    let value = value.clamp(0.0, 1.0);
    if !dither {
        return value >= 0.5;
    }
    let threshold = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
    value > threshold
}

/// The glyph a depth maps to at a cell in `Characters` mode.
fn cell_glyph(value: f32, ramp: DotRamp, dither: bool, x: usize, y: usize) -> char {
    let glyphs = ramp.glyphs();
    let last = glyphs.len() - 1;
    let value = value.clamp(0.0, 1.0);
    if !dither {
        return glyphs[(value * last as f32).round() as usize];
    }
    let threshold = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
    let scaled = value * last as f32;
    let floor = scaled.floor() as usize;
    let fract = scaled - floor as f32;
    let index = if fract > threshold { floor + 1 } else { floor };
    glyphs[index.min(last)]
}

/// Encodes a `columns x rows` value grid into lines of 2x4 Unicode Braille characters.
fn braille_lines(values: &[f32], columns: usize, rows: usize, dither: bool) -> Vec<String> {
    let char_cols = columns.div_ceil(2);
    let char_rows = rows.div_ceil(4);
    let mut lines = Vec::with_capacity(char_rows);
    for cy in 0..char_rows {
        let mut line = String::with_capacity(char_cols * 3);
        for cx in 0..char_cols {
            let mut mask = 0u32;
            for (dy, bit_row) in BRAILLE_BITS.iter().enumerate() {
                let y = cy * 4 + dy;
                if y >= rows {
                    continue;
                }
                for (dx, &bit) in bit_row.iter().enumerate() {
                    let x = cx * 2 + dx;
                    if x >= columns {
                        continue;
                    }
                    let value = values.get(y * columns + x).copied().unwrap_or_default();
                    if is_lit(value, dither, x, y) {
                        mask |= bit;
                    }
                }
            }
            let ch = char::from_u32(0x2800 | mask).unwrap_or('⠀');
            line.push(ch);
        }
        lines.push(line);
    }
    lines
}

/// A dot-matrix surface supporting Unicode shade/ASCII ramps, 2x4 Braille grids,
/// and physical lit/unlit LED dot arrays.
#[component]
pub fn DotMatrix(props: DotMatrixProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .accessibility_elements_hidden(move || props.decorative.get())
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .app_class(move || {
            let tone = props.tone.get();
            Some(cn([BASE, tone.border_class(), tone.text_class()]))
        })
        .child(dynamic(move || {
            let mode = props.mode.get();
            let values = props.values.get();
            let dither = props.dither.get();
            let tone = props.tone.get();
            match mode {
                DotMatrixMode::Braille => {
                    let columns = props.columns.get().clamp(2, 160) as usize;
                    let rows = props.rows.get().clamp(4, 80) as usize;
                    let mut matrix = view().flex_col();
                    for line in braille_lines(&values, columns, rows, dither) {
                        matrix = matrix
                            .child(text(line).app_class(Some(SharedString::from(BRAILLE_ROW))));
                    }
                    matrix.into_element()
                }
                DotMatrixMode::Led if !Dialect::current().has_pixel() => {
                    let columns = props.columns.get().clamp(1, 160) as usize;
                    let rows = props.rows.get().clamp(1, 80) as usize;
                    let mut matrix = view().flex_col();
                    for line in braille_lines(&values, columns, rows, dither) {
                        matrix = matrix
                            .child(text(line).app_class(Some(SharedString::from(BRAILLE_ROW))));
                    }
                    matrix.into_element()
                }
                DotMatrixMode::Led => {
                    let columns = props.columns.get().clamp(1, 48) as usize;
                    let rows = props.rows.get().clamp(1, 24) as usize;
                    let on_class = cn([LED_DOT_BASE, tone.led_on_class()]);
                    let off_class = cn([LED_DOT_BASE, LED_OFF]);
                    let mut matrix = view().app_class(Some(SharedString::from(LED_GRID)));
                    for y in 0..rows {
                        let mut row = view().app_class(Some(SharedString::from(LED_ROW)));
                        for x in 0..columns {
                            let value = values.get(y * columns + x).copied().unwrap_or_default();
                            let dot_class = if is_lit(value, dither, x, y) {
                                on_class.clone()
                            } else {
                                off_class.clone()
                            };
                            row = row.child(view().app_class(Some(dot_class)));
                        }
                        matrix = matrix.child(row);
                    }
                    matrix.into_element()
                }
                DotMatrixMode::Characters => {
                    let columns = props.columns.get().clamp(1, 80) as usize;
                    let rows = props.rows.get().clamp(1, 40) as usize;
                    let ramp = props.ramp.get();
                    let mut matrix = view().flex_col();
                    for y in 0..rows {
                        let mut row = view().app_class(Some(SharedString::from(ROW)));
                        for x in 0..columns {
                            let value = values.get(y * columns + x).copied().unwrap_or_default();
                            row = row.child(
                                text(cell_glyph(value, ramp, dither, x, y).to_string())
                                    .app_class(Some(SharedString::from(CELL))),
                            );
                        }
                        matrix = matrix.child(row);
                    }
                    matrix.into_element()
                }
            }
        }))
}

impl DotMatrixElement {
    /// `.mode(DotMatrixMode::Braille)`.
    pub fn braille(self) -> Self {
        self.mode(DotMatrixMode::Braille)
    }

    /// `.mode(DotMatrixMode::Led)`.
    pub fn led(self) -> Self {
        self.mode(DotMatrixMode::Led)
    }

    /// `.ramp(DotRamp::Ascii)`.
    pub fn ascii(self) -> Self {
        self.ramp(DotRamp::Ascii)
    }

    /// `.ramp(DotRamp::Shade)`.
    pub fn shade(self) -> Self {
        self.ramp(DotRamp::Shade)
    }

    /// `.tone(DotMatrixTone::Accent)`.
    pub fn accent(self) -> Self {
        self.tone(DotMatrixTone::Accent)
    }

    /// `.dither(false)`.
    pub fn plain(self) -> Self {
        self.dither(false)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DotMatrix>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![
            BASE,
            ROW,
            CELL,
            BRAILLE_ROW,
            LED_GRID,
            LED_ROW,
            LED_DOT_BASE,
            LED_OFF,
        ];
        for tone in [
            DotMatrixTone::Default,
            DotMatrixTone::Accent,
            DotMatrixTone::Danger,
            DotMatrixTone::Muted,
        ] {
            all.push(tone.text_class());
            all.push(tone.led_on_class());
            all.push(tone.border_class());
        }
        let unknown = crate::cn::unknown_classes(&cn(all));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn ascii_ramps_stay_printable_ascii() {
        for ramp in [DotRamp::Dots, DotRamp::Ascii, DotRamp::Block] {
            for step in 0..=10 {
                let value = step as f32 / 10.0;
                for y in 0..4 {
                    for x in 0..4 {
                        let glyph = cell_glyph(value, ramp, true, x, y);
                        assert!(
                            (' '..='~').contains(&glyph),
                            "not printable ASCII: {glyph:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn braille_mode_packs_2x4_cells_into_unicode_braille() {
        let full = vec![1.0; 8];
        assert_eq!(braille_lines(&full, 2, 4, false), vec!["⣿"]);
        let empty = vec![0.0; 8];
        assert_eq!(braille_lines(&empty, 2, 4, false), vec!["⠀"]);
        let top_left = vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        assert_eq!(braille_lines(&top_left, 2, 4, false), vec!["⠁"]);
    }
}
