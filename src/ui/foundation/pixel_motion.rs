//! Reusable 5x5 LED frame motion for busy and live readouts.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::{Dialect, braille_5x5};
use crate::ui::foundation::motion::{
    BLINK_INTERVAL, FRAME_INTERVAL, SCAN_INTERVAL, WAVE_INTERVAL, motion_active,
};
use crate::ui::foundation::style::sx;

const BASE: &str = "inline-flex shrink-0 items-center justify-center";
const GRID: &str = "inline-flex shrink-0 flex-col";
const TERMINAL_FRAME: &str = sx!["whitespace-nowrap", mono, "leading-none tracking-normal"];
const ROW: &str = "flex flex-row";
const CELL: &str = sx!["shrink-0", square];
const CELL_OFF: &str = sx![muted_bg];

const ORBIT_RING: [(usize, usize); 16] = [
    (0, 0),
    (1, 0),
    (2, 0),
    (3, 0),
    (4, 0),
    (4, 1),
    (4, 2),
    (4, 3),
    (4, 4),
    (3, 4),
    (2, 4),
    (1, 4),
    (0, 4),
    (0, 3),
    (0, 2),
    (0, 1),
];

const SCAN_COLUMNS: [usize; 8] = [0, 1, 2, 3, 4, 3, 2, 1];

const WAVE_HEIGHTS: [[usize; 5]; 5] = [
    [2, 3, 4, 3, 2],
    [2, 2, 3, 4, 3],
    [3, 2, 2, 3, 4],
    [4, 3, 2, 2, 3],
    [3, 4, 3, 2, 2],
];

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

const DITHER_DENSITY: [f32; 8] = [0.15, 0.3, 0.5, 0.7, 0.9, 0.7, 0.5, 0.3];

/// The frame pattern drawn by [`PixelMotion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PixelMotionPattern {
    /// A fixed-density three-dot arc moving clockwise around the perimeter.
    #[default]
    Orbit,
    /// A full-height column scanning across the grid and back.
    Scan,
    /// A five-frame travelling signal wave with fixed total density.
    Wave,
    /// Two complementary checkerboards swapping through a diagonal flip wave.
    Flip,
    /// An ordered Bayer-density cycle that reveals and retreats.
    Dither,
    /// A hard-cut plus sign blinking on and off.
    Blink,
}

impl PixelMotionPattern {
    pub(crate) fn frame_count(self) -> usize {
        match self {
            PixelMotionPattern::Orbit | PixelMotionPattern::Scan => 8,
            PixelMotionPattern::Wave => WAVE_HEIGHTS.len(),
            PixelMotionPattern::Flip | PixelMotionPattern::Dither => 8,
            PixelMotionPattern::Blink => 2,
        }
    }

    fn resting_phase(self) -> usize {
        match self {
            PixelMotionPattern::Dither => 2,
            _ => 0,
        }
    }

    fn interval(self) -> Duration {
        match self {
            PixelMotionPattern::Orbit | PixelMotionPattern::Flip | PixelMotionPattern::Dither => {
                FRAME_INTERVAL
            }
            PixelMotionPattern::Scan => SCAN_INTERVAL,
            PixelMotionPattern::Wave => WAVE_INTERVAL,
            PixelMotionPattern::Blink => BLINK_INTERVAL,
        }
    }

    fn mask(self, phase: usize) -> u32 {
        let phase = phase % self.frame_count();
        match self {
            PixelMotionPattern::Orbit => orbit_mask(phase),
            PixelMotionPattern::Scan => scan_mask(phase),
            PixelMotionPattern::Wave => wave_mask(phase),
            PixelMotionPattern::Flip => flip_mask(phase),
            PixelMotionPattern::Dither => dither_mask(phase),
            PixelMotionPattern::Blink => blink_mask(phase),
        }
    }
}

/// The physical scale of a [`PixelMotion`] grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PixelMotionSize {
    /// Inline activity next to 11-point labels.
    Xs,
    /// Compact status readout.
    Sm,
    /// Standard panel indicator.
    #[default]
    Md,
    /// Prominent hero or empty-state indicator.
    Lg,
}

impl PixelMotionSize {
    fn dot_class(self) -> &'static str {
        match self {
            PixelMotionSize::Xs => "size-[2px]",
            PixelMotionSize::Sm => "size-[3px]",
            PixelMotionSize::Md => "size-[4px]",
            PixelMotionSize::Lg => "size-[6px]",
        }
    }

    fn gap_class(self) -> &'static str {
        match self {
            PixelMotionSize::Xs | PixelMotionSize::Sm => "gap-[1px]",
            PixelMotionSize::Md | PixelMotionSize::Lg => "gap-[2px]",
        }
    }
}

/// The tone of lit cells in a [`PixelMotion`] grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PixelMotionTone {
    /// Page ink.
    #[default]
    Default,
    /// Theme accent for a live or primary signal.
    Accent,
    /// Destructive or failing signal.
    Danger,
    /// Quiet secondary signal.
    Muted,
    /// Inherits the surrounding text color.
    Inherit,
}

impl PixelMotionTone {
    fn on_class(self) -> &'static str {
        match self {
            PixelMotionTone::Default => sx![ink_bg],
            PixelMotionTone::Accent => sx![signal_bg],
            PixelMotionTone::Danger => sx![danger_bg],
            PixelMotionTone::Muted => sx![muted_ink_bg],
            PixelMotionTone::Inherit => "bg-current",
        }
    }

    fn text_class(self) -> &'static str {
        match self {
            PixelMotionTone::Default => sx![ink],
            PixelMotionTone::Accent => sx![signal_ink],
            PixelMotionTone::Danger => sx![danger_ink],
            PixelMotionTone::Muted => sx![muted_ink],
            PixelMotionTone::Inherit => "text-current",
        }
    }
}

fn bit(x: usize, y: usize) -> u32 {
    1 << (y * 5 + x)
}

fn orbit_mask(phase: usize) -> u32 {
    let start = phase * 2;
    let mut mask = 0;
    for offset in 0..3 {
        let (x, y) = ORBIT_RING[(start + offset) % ORBIT_RING.len()];
        mask |= bit(x, y);
    }
    mask
}

fn scan_mask(phase: usize) -> u32 {
    let x = SCAN_COLUMNS[phase % SCAN_COLUMNS.len()];
    (0..5).fold(0, |mask, y| mask | bit(x, y))
}

fn wave_mask(phase: usize) -> u32 {
    let heights = WAVE_HEIGHTS[phase % WAVE_HEIGHTS.len()];
    let mut mask = 0;
    for (x, height) in heights.into_iter().enumerate() {
        for offset in 0..height {
            mask |= bit(x, 4 - offset);
        }
    }
    mask
}

fn flip_mask(phase: usize) -> u32 {
    let step = phase % 8;
    let (from_a, progress) = if step < 4 {
        (true, step)
    } else {
        (false, step - 4)
    };
    let cut = progress * 3;
    let mut mask = 0;
    for y in 0..5 {
        for x in 0..5 {
            let a = (x + y) % 2 == 0;
            let old = if from_a { a } else { !a };
            let lit = if x + y < cut { !old } else { old };
            if lit {
                mask |= bit(x, y);
            }
        }
    }
    mask
}

fn dither_mask(phase: usize) -> u32 {
    let density = DITHER_DENSITY[phase % DITHER_DENSITY.len()];
    let mut mask = 0;
    for y in 0..5 {
        for x in 0..5 {
            let threshold = (BAYER[y % 4][x % 4] as f32 + 0.5) / 16.0;
            if threshold < density {
                mask |= bit(x, y);
            }
        }
    }
    mask
}

fn blink_mask(phase: usize) -> u32 {
    if phase % 2 == 1 {
        return 0;
    }
    let mut mask = 0;
    for y in 0..5 {
        for x in 0..5 {
            if x == 2 || y == 2 {
                mask |= bit(x, y);
            }
        }
    }
    mask
}

/// The terminal (Cell) form of a 5x5 LED mask: two rows of three Braille
/// Cells, in the tone's ink.
pub(crate) fn pixel_motion_terminal_frame(
    pattern: PixelMotionPattern,
    phase: usize,
    tone: PixelMotionTone,
) -> AnyElement {
    let [top, bottom] = braille_5x5(pattern.mask(phase));
    let cls = cn([TERMINAL_FRAME, tone.text_class()]);
    view()
        .accessibility_elements_hidden(true)
        .flex_col()
        .child(text(top).app_class(Some(cls.clone())))
        .child(text(bottom).app_class(Some(cls)))
        .into_element()
}

pub(crate) fn pixel_motion_frame(
    pattern: PixelMotionPattern,
    phase: usize,
    size: PixelMotionSize,
    tone: PixelMotionTone,
) -> AnyElement {
    pixel_motion_mask_frame(pattern.mask(phase), size, tone)
}

pub(crate) fn single_dot_orbit_mask(phase: usize) -> u32 {
    let (x, y) = ORBIT_RING[phase % ORBIT_RING.len()];
    bit(x, y)
}

pub(crate) fn pixel_motion_mask_frame(
    mask: u32,
    size: PixelMotionSize,
    tone: PixelMotionTone,
) -> AnyElement {
    let dot = size.dot_class();
    let gap = size.gap_class();
    let on = tone.on_class();
    let mut grid = view()
        .accessibility_elements_hidden(true)
        .app_class(Some(cn([GRID, gap])));
    for y in 0..5 {
        let mut row = view().app_class(Some(cn([ROW, gap])));
        for x in 0..5 {
            let lit = mask & bit(x, y) != 0;
            row =
                row.child(view().app_class(Some(cn([CELL, dot, if lit { on } else { CELL_OFF }]))));
        }
        grid = grid.child(row);
    }
    grid.into_element()
}

/// Props for [`PixelMotion`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PixelMotionProps {
    /// The 5x5 LED frame pattern.
    #[prop(default)]
    pub pattern: Prop<PixelMotionPattern>,
    /// Physical cell scale.
    #[prop(default)]
    pub size: Prop<PixelMotionSize>,
    /// Tone of lit cells.
    #[prop(default)]
    pub tone: Prop<PixelMotionTone>,
    /// Advances frames while the environment allows motion.
    #[prop(default = true)]
    pub animated: Prop<bool>,
    /// Hides decorative motion from assistive technology.
    #[prop(default = true)]
    pub decorative: Prop<bool>,
    /// Spoken label when the motion is not decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A 5x5 LED frame animation for busy, live and telemetry surfaces.
#[component]
pub fn PixelMotion(props: PixelMotionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let initial = props.pattern.get_untracked();
    let phase = signal(initial.resting_phase());
    effect(move || {
        let pattern = props.pattern.get();
        if !motion_active(props.animated.get()) {
            untracked(|| phase.set(pattern.resting_phase()));
            return;
        }
        untracked(|| phase.set(pattern.resting_phase()));
        let count = pattern.frame_count();
        let task = set_interval(pattern.interval(), move || {
            untracked(|| phase.update(|n| *n = (*n + 1) % count));
        });
        cleanup(move || task.cancel());
    });

    view()
        .role(AccessibilityRole::Image)
        .accessibility_elements_hidden(move || props.decorative.get())
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .app_class(Some(SharedString::from(BASE)))
        .child(dynamic(move || {
            let pattern = props.pattern.get();
            let phase = if motion_active(props.animated.get()) {
                phase.get()
            } else {
                pattern.resting_phase()
            };
            if !Dialect::current().has_pixel() {
                pixel_motion_terminal_frame(pattern, phase, props.tone.get())
            } else {
                pixel_motion_frame(pattern, phase, props.size.get(), props.tone.get())
            }
        }))
}

impl PixelMotionElement {
    /// `.pattern(PixelMotionPattern::Scan)`.
    pub fn scan(self) -> Self {
        self.pattern(PixelMotionPattern::Scan)
    }

    /// `.pattern(PixelMotionPattern::Wave)`.
    pub fn wave(self) -> Self {
        self.pattern(PixelMotionPattern::Wave)
    }

    /// `.pattern(PixelMotionPattern::Flip)`.
    pub fn flip(self) -> Self {
        self.pattern(PixelMotionPattern::Flip)
    }

    /// `.pattern(PixelMotionPattern::Dither)`.
    pub fn dither(self) -> Self {
        self.pattern(PixelMotionPattern::Dither)
    }

    /// `.pattern(PixelMotionPattern::Blink)`.
    pub fn blink(self) -> Self {
        self.pattern(PixelMotionPattern::Blink)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<PixelMotion>();
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATTERNS: [PixelMotionPattern; 6] = [
        PixelMotionPattern::Orbit,
        PixelMotionPattern::Scan,
        PixelMotionPattern::Wave,
        PixelMotionPattern::Flip,
        PixelMotionPattern::Dither,
        PixelMotionPattern::Blink,
    ];

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = cn([BASE, GRID, ROW, CELL, CELL_OFF, TERMINAL_FRAME]).to_string();
        for size in [
            PixelMotionSize::Xs,
            PixelMotionSize::Sm,
            PixelMotionSize::Md,
            PixelMotionSize::Lg,
        ] {
            all.push(' ');
            all.push_str(&cn([size.dot_class(), size.gap_class()]));
        }
        for tone in [
            PixelMotionTone::Default,
            PixelMotionTone::Accent,
            PixelMotionTone::Danger,
            PixelMotionTone::Muted,
            PixelMotionTone::Inherit,
        ] {
            all.push(' ');
            all.push_str(tone.on_class());
            all.push(' ');
            all.push_str(tone.text_class());
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn loops_keep_a_stable_density() {
        for pattern in [
            PixelMotionPattern::Orbit,
            PixelMotionPattern::Scan,
            PixelMotionPattern::Wave,
        ] {
            let expected = pattern.mask(pattern.resting_phase()).count_ones();
            for phase in 0..pattern.frame_count() {
                assert_eq!(
                    pattern.mask(phase).count_ones(),
                    expected,
                    "{pattern:?} changed density at frame {phase}"
                );
            }
        }
    }

    #[test]
    fn every_pattern_has_distinct_frames_and_a_resting_phase() {
        for pattern in PATTERNS {
            let frames = (0..pattern.frame_count())
                .map(|phase| pattern.mask(phase))
                .collect::<std::collections::BTreeSet<_>>();
            assert!(frames.len() > 1, "{pattern:?} does not move");
            assert!(pattern.resting_phase() < pattern.frame_count());
            assert!(!pattern.interval().is_zero());
        }
    }

    #[test]
    fn blink_is_a_hard_two_frame_cut() {
        assert_eq!(blink_mask(0).count_ones(), 9);
        assert_eq!(blink_mask(1), 0);
        assert_eq!(blink_mask(2), blink_mask(0));
    }
}
