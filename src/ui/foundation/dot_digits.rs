//! 5x7 matrix-dot numerals and short readouts.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{TickRun, motion_active};
use crate::ui::foundation::style::sx;

const ROOT: &str = "inline-flex flex-row items-center";
const LED_CHAR: &str = "flex flex-col";
const LED_ROW: &str = "flex flex-row";
const DOT_BASE: &str = sx!["shrink-0", square];
const DOT_OFF: &str = sx![muted_bg];
const BRAILLE_TEXT: &str = sx!["whitespace-nowrap", mono, "leading-none tracking-normal"];

/// The rendering style of [`DotDigits`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotDigitsStyle {
    /// Physical lit/unlit square LED / flip-dot cells.
    #[default]
    Led,
    /// Compact 2x4 Unicode Braille text encoding.
    Braille,
    /// Unicode block/dot character grid (`■` / `·`).
    Unicode,
}

/// The size of [`DotDigits`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotDigitsSize {
    /// Compact readout.
    Sm,
    /// Standard telemetry readout.
    #[default]
    Md,
    /// Hero / panel display.
    Lg,
}

impl DotDigitsSize {
    fn dot_class(self) -> &'static str {
        match self {
            DotDigitsSize::Sm => "size-[2px]",
            DotDigitsSize::Md => "size-[4px]",
            DotDigitsSize::Lg => "size-[6px]",
        }
    }

    fn gap_class(self) -> &'static str {
        match self {
            DotDigitsSize::Sm => "gap-[1px]",
            DotDigitsSize::Md => "gap-[2px]",
            DotDigitsSize::Lg => "gap-[2px]",
        }
    }

    fn char_gap_class(self) -> &'static str {
        match self {
            DotDigitsSize::Sm => "gap-1.5",
            DotDigitsSize::Md => "gap-2",
            DotDigitsSize::Lg => "gap-3",
        }
    }

    fn text_class(self) -> &'static str {
        match self {
            DotDigitsSize::Sm => "text-xs",
            DotDigitsSize::Md => "text-sm",
            DotDigitsSize::Lg => "text-base",
        }
    }
}

/// The tone of lit dots in [`DotDigits`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum DotDigitsTone {
    /// Page ink.
    #[default]
    Default,
    /// Theme accent.
    Accent,
    /// Destructive / alert tone.
    Danger,
    /// Quiet muted ink.
    Muted,
}

impl DotDigitsTone {
    fn dot_on_class(self) -> &'static str {
        match self {
            DotDigitsTone::Default => sx![ink_bg],
            DotDigitsTone::Accent => sx![signal_bg],
            DotDigitsTone::Danger => sx![danger_bg],
            DotDigitsTone::Muted => sx![muted_ink_bg],
        }
    }

    fn text_class(self) -> &'static str {
        match self {
            DotDigitsTone::Default => sx![ink],
            DotDigitsTone::Accent => sx![signal_ink],
            DotDigitsTone::Danger => sx![danger_ink],
            DotDigitsTone::Muted => sx![muted_ink],
        }
    }
}

/// Props for [`DotDigits`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DotDigitsProps {
    /// Text to render (digits, punctuation and uppercase letters).
    pub value: Prop<Option<SharedString>>,
    /// Rendering style (`Led`, `Braille` or `Unicode`).
    #[prop(default)]
    pub style: Prop<DotDigitsStyle>,
    /// Visual scale.
    #[prop(default)]
    pub size: Prop<DotDigitsSize>,
    /// Lit dot tone.
    #[prop(default)]
    pub tone: Prop<DotDigitsTone>,
    /// Optional spoken label override (defaults to `value`).
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Where a readout rests once its write head has crossed it.
const SCRAMBLE_IDLE: u32 = u32::MAX;

/// The visible cells of a readout `head` ticks into a change: columns left
/// of the three-column head show the new value, the head burns a garbage
/// digit, and columns ahead of it show the previous value until reached.
fn scramble_cells(current: &str, previous: &str, head: u32) -> Vec<(char, bool)> {
    let mut now: Vec<char> = current.chars().collect();
    let mut old: Vec<char> = previous.chars().collect();
    now.truncate(16);
    old.truncate(16);
    let len = now.len() as u32;
    let idle = head > len + 1;
    (0..now.len())
        .map(|index| {
            let index = index as u32;
            if idle || index < head.saturating_sub(2) {
                (now[index as usize], false)
            } else if index > head {
                (old.get(index as usize).copied().unwrap_or(' '), false)
            } else if index == head {
                let digit = (head * 7 + index * 3) % 10;
                (char::from(b'0' + digit as u8), true)
            } else {
                (now[index as usize], true)
            }
        })
        .collect()
}

/// 5x7 bitmap font (each row uses the lowest 5 bits, MSB = left column).
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        ':' => [
            0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '%' => [
            0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        ' ' => [0; 7],
        _ => [
            0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111,
        ],
    }
}

const BRAILLE_BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

fn encode_braille_string(input: &str) -> [String; 2] {
    let mut top = String::new();
    let mut bottom = String::new();
    for (idx, ch) in input.chars().take(16).enumerate() {
        if idx > 0 {
            top.push('⠀');
            bottom.push('⠀');
        }
        let rows = glyph_5x7(ch);
        for cx in 0..3 {
            let mut m_top = 0u32;
            let mut m_bot = 0u32;
            for dx in 0..2 {
                let x = cx * 2 + dx;
                if x >= 5 {
                    continue;
                }
                let bit = 1u8 << (4 - x);
                for (dy, bit_row) in BRAILLE_BITS.iter().enumerate() {
                    if rows[dy] & bit != 0 {
                        m_top |= bit_row[dx];
                    }
                }
                for (dy, bit_row) in BRAILLE_BITS.iter().take(3).enumerate() {
                    if rows[4 + dy] & bit != 0 {
                        m_bot |= bit_row[dx];
                    }
                }
            }
            top.push(char::from_u32(0x2800 | m_top).unwrap_or('⠀'));
            bottom.push(char::from_u32(0x2800 | m_bot).unwrap_or('⠀'));
        }
    }
    [top, bottom]
}

fn encode_unicode_rows(input: &str) -> [String; 7] {
    let mut out = std::array::from_fn(|_| String::new());
    for (idx, ch) in input.chars().take(16).enumerate() {
        let rows = glyph_5x7(ch);
        for y in 0..7 {
            if idx > 0 {
                out[y].push(' ');
            }
            for x in 0..5 {
                let lit = rows[y] & (1u8 << (4 - x)) != 0;
                out[y].push(if lit { '■' } else { '·' });
            }
        }
    }
    out
}

/// A 5x7 dot-matrix readout for focal numerals, clocks and telemetry figures.
#[component]
pub fn DotDigits(props: DotDigitsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let value = props.value;
    let head = signal(SCRAMBLE_IDLE);
    let previous = signal(None::<SharedString>);
    let run = TickRun::new();
    let initial = value.get_untracked().unwrap_or_default();
    let last = stored(initial);
    effect(move || {
        let next = value.get().unwrap_or_default();
        let old = last.replace(next.clone());
        if old == next {
            return;
        }
        let ticks = next.chars().count() as u32 + 2;
        let active = motion_active(true);
        untracked(|| previous.set(Some(old)));
        run.play(active, ticks, move |elapsed| {
            head.set(elapsed);
        });
    });
    view()
        .role(AccessibilityRole::Text)
        .label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| value.get())
                .unwrap_or_default()
        })
        .app_class(move || Some(cn([ROOT, props.size.get().char_gap_class()])))
        .child(dynamic(move || {
            let raw = value.get().unwrap_or_default();
            let style = props.style.get();
            let size = props.size.get();
            let tone = props.tone.get();
            match style {
                DotDigitsStyle::Led if !Dialect::current().has_pixel() => {
                    let [top, bottom] = encode_braille_string(raw.as_ref());
                    let cls = cn([BRAILLE_TEXT, size.text_class(), tone.text_class()]);
                    view()
                        .accessibility_elements_hidden(true)
                        .flex_col()
                        .child(text(top).app_class(Some(cls.clone())))
                        .child(text(bottom).app_class(Some(cls)))
                        .into_element()
                }
                DotDigitsStyle::Led => {
                    let dot_on = cn([DOT_BASE, size.dot_class(), tone.dot_on_class()]);
                    let dot_hot = cn([DOT_BASE, size.dot_class(), sx![signal_bg]]);
                    let dot_off = cn([DOT_BASE, size.dot_class(), DOT_OFF]);
                    let char_class = cn([LED_CHAR, size.gap_class()]);
                    let row_class = cn([LED_ROW, size.gap_class()]);
                    let old = previous.get().unwrap_or_default();
                    let cells = scramble_cells(raw.as_ref(), old.as_ref(), head.get());
                    let mut group = view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(cn([ROOT, size.char_gap_class()])));
                    for (ch, hot) in cells {
                        let rows = glyph_5x7(ch);
                        let on = if hot { &dot_hot } else { &dot_on };
                        let mut letter = view().app_class(Some(char_class.clone()));
                        for &bits in &rows {
                            let mut row = view().app_class(Some(row_class.clone()));
                            for x in 0..5 {
                                let lit = bits & (1u8 << (4 - x)) != 0;
                                row = row.child(view().app_class(Some(if lit {
                                    on.clone()
                                } else {
                                    dot_off.clone()
                                })));
                            }
                            letter = letter.child(row);
                        }
                        group = group.child(letter);
                    }
                    group.into_element()
                }
                DotDigitsStyle::Braille => {
                    let [top, bottom] = encode_braille_string(raw.as_ref());
                    let cls = cn([BRAILLE_TEXT, size.text_class(), tone.text_class()]);
                    view()
                        .accessibility_elements_hidden(true)
                        .flex_col()
                        .child(text(top).app_class(Some(cls.clone())))
                        .child(text(bottom).app_class(Some(cls)))
                        .into_element()
                }
                DotDigitsStyle::Unicode => {
                    let rows = encode_unicode_rows(raw.as_ref());
                    let cls = cn([BRAILLE_TEXT, size.text_class(), tone.text_class()]);
                    let mut group = view().accessibility_elements_hidden(true).flex_col();
                    for line in rows {
                        group = group.child(text(line).app_class(Some(cls.clone())));
                    }
                    group.into_element()
                }
            }
        }))
}

impl DotDigitsElement {
    /// `.style(DotDigitsStyle::Braille)`.
    pub fn braille(self) -> Self {
        self.style(DotDigitsStyle::Braille)
    }

    /// `.style(DotDigitsStyle::Unicode)`.
    pub fn unicode(self) -> Self {
        self.style(DotDigitsStyle::Unicode)
    }

    /// `.tone(DotDigitsTone::Accent)`.
    pub fn accent(self) -> Self {
        self.tone(DotDigitsTone::Accent)
    }

    /// `.size(DotDigitsSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(DotDigitsSize::Sm)
    }

    /// `.size(DotDigitsSize::Lg)`.
    pub fn lg(self) -> Self {
        self.size(DotDigitsSize::Lg)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DotDigits>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![ROOT, LED_CHAR, LED_ROW, DOT_BASE, DOT_OFF, BRAILLE_TEXT];
        for size in [DotDigitsSize::Sm, DotDigitsSize::Md, DotDigitsSize::Lg] {
            all.push(size.dot_class());
            all.push(size.gap_class());
            all.push(size.char_gap_class());
            all.push(size.text_class());
        }
        for tone in [
            DotDigitsTone::Default,
            DotDigitsTone::Accent,
            DotDigitsTone::Danger,
            DotDigitsTone::Muted,
        ] {
            all.push(tone.dot_on_class());
            all.push(tone.text_class());
        }
        let unknown = crate::cn::unknown_classes(&cn(all));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn scramble_head_writes_three_columns_then_settles() {
        let start = scramble_cells("071.3", "042.7", 0);
        assert_eq!(start[0], ('0', true));
        assert_eq!(start[1], ('4', false));
        assert_eq!(start[4], ('7', false));

        let mid = scramble_cells("071.3", "042.7", 2);
        assert_eq!(mid[0], ('0', true));
        assert_eq!(mid[1], ('7', true));
        assert_eq!(mid[2], ('0', true));
        assert_eq!(mid[3], ('.', false));

        let idle = scramble_cells("071.3", "042.7", SCRAMBLE_IDLE);
        assert_eq!(idle.iter().map(|(ch, _)| *ch).collect::<String>(), "071.3");
        assert!(idle.iter().all(|(_, hot)| !hot));
    }

    #[test]
    fn braille_encoding_produces_two_rows() {
        let [top, bottom] = encode_braille_string("42%");
        assert!(!top.is_empty());
        assert_eq!(top.chars().count(), bottom.chars().count());
    }
}
