//! Pixel, Unicode block and Braille progress indicators.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::matrix::{LedTone, segmented_led_bar};
use crate::ui::foundation::motion::{Glow, Rung, SCAN_INTERVAL, motion_active};

const ROOT: &str = "h-4 w-full overflow-hidden rounded-none border border-border \
    bg-secondary p-0.5";
const ROOT_GUI: &str = "flex h-4 w-full min-w-0 flex-row items-center gap-2 rounded-none";
const BAR_GUI: &str = "h-4 min-w-0 flex-1 overflow-hidden rounded-none border border-border \
    bg-secondary p-0.5";
const LABEL_SLOT: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const TRACK: &str = "hidden";
const INDICATOR: &str = "hidden";
const SEGMENTS: usize = 16;
const METER: &str = "font-mono text-xs font-bold tracking-normal text-foreground tabular-nums";

/// The glyph style of an [`AsciiMeter`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MeterStyle {
    /// Sub-character 1/8th Unicode blocks (`█▉▊▋▌▍▎▏` + `░`).
    #[default]
    Blocks,
    /// Matrix-dot Braille fill (`⣿` + `⡇` + `⠀`).
    Braille,
    /// Classic 7-bit ASCII (`#` + `.`).
    Ascii,
}

/// Props for [`Progress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressProps {
    /// Completion from 0 to 100.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The work is under way but its extent is unknown.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Content after the bar, such as a status label.
    pub children: Prop<Children>,
}

/// A segmented physical LED progress bar.
#[component]
pub fn Progress(props: ProgressProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let head = signal(0usize);
    effect(move || {
        if !motion_active(props.indeterminate.get()) {
            untracked(|| head.set(0));
            return;
        }
        let task = set_interval(SCAN_INTERVAL, move || {
            untracked(|| head.update(|n| *n = n.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });
    let glow = Glow::new();
    let previous = signal(props.value.get_untracked());
    let last = stored(props.value.get_untracked());
    effect(move || {
        let value = props.value.get();
        let before = last.replace(value);
        if before != value {
            let active = motion_active(true) && !props.indeterminate.get_untracked();
            untracked(|| {
                previous.set(before);
                glow.pulse(active);
            });
        }
    });

    let gui = Dialect::current().has_pixel();
    let node = nsh_base::progress()
        .value(props.value)
        .indeterminate(props.indeterminate)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(if gui { ROOT_GUI } else { ROOT })))
        .track_class(Some(SharedString::from(TRACK)))
        .indicator_class(Some(SharedString::from(INDICATOR)))
        .child(dynamic(move || {
            if !gui {
                return None;
            }
            let scan = props
                .indeterminate
                .get()
                .then(|| if motion_active(true) { head.get() } else { 0 });
            let ghost = (glow.rung() != Rung::Rest).then(|| previous.get());
            Some(
                view()
                    .app_class(Some(SharedString::from(BAR_GUI)))
                    .child(segmented_led_bar(
                        props.value.get(),
                        SEGMENTS,
                        scan,
                        LedTone::Primary,
                        ghost,
                    ))
                    .into_element(),
            )
        }));
    if gui {
        node.child(
            view()
                .app_class(Some(SharedString::from(LABEL_SLOT)))
                .child(props.children),
        )
    } else {
        node.child(props.children)
    }
}

/// Props for [`AsciiMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AsciiMeterProps {
    /// Completion from 0 to 100.
    #[prop(default)]
    pub value: Prop<f32>,
    /// Number of character cells.
    #[prop(default = 24)]
    pub width: Prop<u32>,
    /// Glyph style (`Blocks`, `Braille` or `Ascii`).
    #[prop(default)]
    pub style: Prop<MeterStyle>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

const EIGHTH_BLOCKS: [char; 8] = ['░', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
const BRAILLE_STEPS: [char; 5] = ['⠀', '⡀', '⡄', '⡆', '⡇'];

fn format_meter(value: f32, width: usize, style: MeterStyle) -> String {
    let value = value.clamp(0.0, 100.0);
    let pct = value.round() as u32;
    let exact = (value / 100.0) * width as f32;
    let bar = match style {
        MeterStyle::Blocks => {
            let full = (exact.floor() as usize).min(width);
            let frac = exact - full as f32;
            let partial_idx = (frac * 8.0).floor() as usize;
            let mut s = String::with_capacity(width * 3);
            for _ in 0..full {
                s.push('█');
            }
            if full < width {
                s.push(EIGHTH_BLOCKS[partial_idx.min(7)]);
                for _ in (full + 1)..width {
                    s.push('░');
                }
            }
            s
        }
        MeterStyle::Braille => {
            let full = (exact.floor() as usize).min(width);
            let frac = exact - full as f32;
            let partial_idx = (frac * 5.0).floor() as usize;
            let mut s = String::with_capacity(width * 3);
            for _ in 0..full {
                s.push('⣿');
            }
            if full < width {
                s.push(BRAILLE_STEPS[partial_idx.min(4)]);
                for _ in (full + 1)..width {
                    s.push('⠀');
                }
            }
            s
        }
        MeterStyle::Ascii => {
            let filled = exact.round() as usize;
            format!(
                "{}{}",
                "#".repeat(filled.min(width)),
                ".".repeat(width.saturating_sub(filled))
            )
        }
    };
    format!("[{bar}] {pct:>3}%")
}

/// A text progress meter supporting 1/8th Unicode blocks, Braille dots or ASCII.
#[component]
pub fn AsciiMeter(props: AsciiMeterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(METER)))
        .role(AccessibilityRole::Progressbar)
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .child(dynamic(move || {
            let width = props.width.get().max(4) as usize;
            text(format_meter(props.value.get(), width, props.style.get())).into_element()
        }))
}

impl AsciiMeterElement {
    /// `.style(MeterStyle::Braille)`.
    pub fn braille(self) -> Self {
        self.style(MeterStyle::Braille)
    }

    /// `.style(MeterStyle::Ascii)`.
    pub fn ascii(self) -> Self {
        self.style(MeterStyle::Ascii)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Progress>();
    registry.register::<AsciiMeter>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{ROOT} {ROOT_GUI} {BAR_GUI} {LABEL_SLOT} {TRACK} {INDICATOR} {METER}");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn meter_styles_format_cleanly() {
        assert_eq!(
            format_meter(50.0, 10, MeterStyle::Blocks),
            "[█████░░░░░]  50%"
        );
        assert_eq!(
            format_meter(50.0, 10, MeterStyle::Braille),
            "[⣿⣿⣿⣿⣿⠀⠀⠀⠀⠀]  50%"
        );
        assert_eq!(
            format_meter(50.0, 10, MeterStyle::Ascii),
            "[#####.....]  50%"
        );
    }
}
