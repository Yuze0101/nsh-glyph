//! Pixel, Unicode block and Braille progress indicators.

use nsh_core::{AccessibilityValue, prelude::*};

use crate::cn::cn;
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
const BUDGET_ROOT: &str = "flex w-full min-w-0 flex-col gap-1.5 font-mono text-foreground";
const BUDGET_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const BUDGET_BAR: &str = "h-4 min-w-[120px] flex-1 overflow-hidden rounded-none \
    border border-border bg-secondary p-0.5";
const BUDGET_BAR_EXCEEDED: &str = "h-4 min-w-[120px] flex-1 overflow-hidden rounded-none \
    border border-destructive bg-secondary p-0.5";
const BUDGET_PERCENT: &str = "shrink-0 font-[family-name:Doto,monospace] text-[15px] font-bold leading-none \
    tabular-nums text-foreground";
const BUDGET_PERCENT_WARN: &str = "shrink-0 font-[family-name:Doto,monospace] text-[15px] font-bold leading-none \
    tabular-nums text-primary";
const BUDGET_PERCENT_BAD: &str = "shrink-0 font-[family-name:Doto,monospace] text-[15px] font-bold leading-none \
    tabular-nums text-destructive";
const BUDGET_COPY: &str = "flex min-w-0 flex-row flex-wrap items-center gap-x-2 gap-y-1 \
    font-mono text-xs tabular-nums text-foreground";
const BUDGET_MUTED: &str = "font-mono text-[11px] text-muted-foreground";
const BUDGET_WARN: &str = "font-mono text-[11px] font-bold text-primary";
const BUDGET_BAD: &str = "font-mono text-[11px] font-bold text-destructive";
const BUDGET_ACTION: &str = "ml-auto flex shrink-0 flex-row items-center gap-1";
const BUDGET_DISABLED: &str = "opacity-40";

/// The budget state of a [`Progress`] driven by `used` and `limit`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum BudgetState {
    /// Below 80% of the limit.
    #[default]
    Normal,
    /// At or above 80% of the limit, up to the limit.
    Warning,
    /// Above the limit; the bar fills and turns destructive.
    Exceeded,
    /// No limit is configured; only `used` is shown and no track is drawn.
    Unlimited,
    /// The limit is not known yet; the copy shows `—` and no track is drawn.
    Unknown,
}

impl BudgetState {
    fn from_values(used: f64, limit: Option<f64>, limit_known: bool) -> Self {
        if !limit_known {
            return BudgetState::Unknown;
        }
        let Some(limit) = limit else {
            return BudgetState::Unlimited;
        };
        if limit <= 0.0 {
            return if used > 0.0 {
                BudgetState::Exceeded
            } else {
                BudgetState::Normal
            };
        }
        if used > limit {
            BudgetState::Exceeded
        } else if used / limit >= 0.8 {
            BudgetState::Warning
        } else {
            BudgetState::Normal
        }
    }
}

/// Formats a budget figure with a template: `{value}` is replaced by the
/// number formatted to `decimals` digits; a template without `{value}` is used
/// as a prefix.
fn format_budget_value(template: Option<&str>, value: f64, decimals: u32) -> String {
    let decimals = decimals as usize;
    let number = format!("{value:.decimals$}");
    match template {
        None => number,
        Some(template) if template.contains("{value}") => template.replace("{value}", &number),
        Some(template) => format!("{template}{number}"),
    }
}

fn budget_percent(used: f64, limit: f64) -> f64 {
    if limit > 0.0 {
        (used / limit * 100.0).max(0.0)
    } else if used > 0.0 {
        100.0
    } else {
        0.0
    }
}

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
    /// Amount used when the bar tracks a budget against a limit.
    pub used: Prop<Option<f64>>,
    /// Budget limit; `None` means no limit unless `limit_known` is false.
    pub limit: Prop<Option<f64>>,
    /// Whether the limit is known; false renders the unknown `—` state.
    #[prop(default = true)]
    pub limit_known: Prop<bool>,
    /// Decimal places used by `format_value`.
    #[prop(default = 2)]
    pub decimals: Prop<u32>,
    /// Template or prefix for budget figures (`${value}` renders `$12.40`).
    pub format_value: Prop<Option<SharedString>>,
    /// Explicit budget state; omitted, it derives from `used` and `limit`.
    pub state: Prop<Option<BudgetState>>,
    /// Greys the control and its action slot.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the control is disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// An optional action slot, such as a `Set limit` button.
    pub action: Prop<Option<Slot>>,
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
    let budget = computed(move || {
        let used = props.used.get();
        let limit = props.limit.get();
        let limit_known = props.limit_known.get();
        let decimals = props.decimals.get();
        let template = props.format_value.get();
        let state = match (props.state.get(), used) {
            (Some(state), _) => state,
            (None, Some(used)) => BudgetState::from_values(used, limit, limit_known),
            (None, None) => BudgetState::Normal,
        };
        let used_figure =
            used.map(|value| format_budget_value(template.as_deref(), value, decimals));
        let limit_figure =
            limit.map(|value| format_budget_value(template.as_deref(), value, decimals));
        let overage_figure = match (used, limit) {
            (Some(used), Some(limit)) if used > limit => Some(format_budget_value(
                template.as_deref(),
                used - limit,
                decimals,
            )),
            _ => None,
        };
        let percent = match (state, limit) {
            (BudgetState::Unlimited | BudgetState::Unknown, _) => None,
            (_, Some(limit)) => used.map(|used| budget_percent(used, limit)),
            (_, None) => None,
        };
        BudgetView {
            active: used.is_some(),
            state,
            used: used_figure,
            limit: limit_figure,
            overage: overage_figure,
            percent,
        }
    });
    let budget_active = computed(move || props.used.get().is_some());
    let budget_label = computed(move || {
        if let Some(label) = props.accessibility_label.get() {
            return Some(label);
        }
        let view = budget.get();
        if !view.active {
            return None;
        }
        let used = view.used.unwrap_or_default();
        Some(SharedString::from(match view.state {
            BudgetState::Exceeded => match (&view.limit, &view.overage) {
                (Some(limit), Some(overage)) => {
                    let pct = view.percent.unwrap_or_default().round();
                    format!(
                        "Budget exceeded: {used} of {limit} used ({pct:.0}%). Over limit by {overage}"
                    )
                }
                _ => format!("Budget exceeded: {used} used"),
            },
            BudgetState::Warning => match &view.limit {
                Some(limit) => {
                    let pct = view.percent.unwrap_or_default().round();
                    format!("Budget warning: {used} of {limit} used ({pct:.0}%). Near limit")
                }
                None => format!("Budget warning: {used} used"),
            },
            BudgetState::Unlimited => format!("Budget: {used} used. No limit"),
            BudgetState::Unknown => format!("Budget: {used} used. Limit unknown"),
            BudgetState::Normal => match &view.limit {
                Some(limit) => {
                    let pct = view.percent.unwrap_or_default().round();
                    format!("Budget: {used} of {limit} used ({pct:.0}%)")
                }
                None => format!("Budget: {used} used"),
            },
        }))
    });
    view().child(dynamic(move || {
        if budget_active.get() {
            return Some(budget_root(props.clone(), &budget, &budget_label, gui));
        }
        Some(legacy_progress(props.clone(), glow, previous, head, gui))
    }))
}

#[derive(Clone, PartialEq)]
struct BudgetView {
    active: bool,
    state: BudgetState,
    used: Option<String>,
    limit: Option<String>,
    overage: Option<String>,
    percent: Option<f64>,
}

fn legacy_progress(
    props: ProgressProps,
    glow: Glow,
    previous: Signal<f32>,
    head: Signal<usize>,
    gui: bool,
) -> AnyElement {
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
        let children = props.children;
        node.child(
            view()
                .app_class(Some(SharedString::from(LABEL_SLOT)))
                .child(children),
        )
    } else {
        node.child(props.children)
    }
    .into_element()
}

fn budget_root(
    props: ProgressProps,
    budget: &Memo<BudgetView>,
    budget_label: &Memo<Option<SharedString>>,
    gui: bool,
) -> AnyElement {
    let budget_copy = *budget;
    let label_copy = *budget_label;
    let disabled = props.disabled;
    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .label(move || label_copy.get().unwrap_or_default())
        .accessibility_value(move || {
            let view = budget_copy.get();
            Some(AccessibilityValue {
                min: Some(0.0),
                max: Some(100.0),
                now: view.percent.map(|value| value.clamp(0.0, 100.0) as f32),
                text: None,
                ..Default::default()
            })
        })
        .app_class(move || {
            Some(if disabled.get() {
                cn([BUDGET_ROOT, BUDGET_DISABLED])
            } else {
                SharedString::from(BUDGET_ROOT)
            })
        })
        .child(dynamic(move || {
            Some(budget_body(&props, &budget_copy, gui))
        }))
        .into_element()
}

fn budget_body(props: &ProgressProps, budget: &Memo<BudgetView>, gui: bool) -> AnyElement {
    let disabled = props.disabled.get();
    let state = budget.get().state;
    let terminal = !gui;
    let draw_track = matches!(
        state,
        BudgetState::Normal | BudgetState::Warning | BudgetState::Exceeded
    );
    let mut root = view();
    if !terminal && draw_track {
        let bar_class = if state == BudgetState::Exceeded {
            BUDGET_BAR_EXCEEDED
        } else {
            BUDGET_BAR
        };
        let tone = if state == BudgetState::Exceeded {
            LedTone::Danger
        } else {
            LedTone::Primary
        };
        let pct = budget.get().percent.unwrap_or(0.0) as f32;
        let percent_class = match state {
            BudgetState::Exceeded => BUDGET_PERCENT_BAD,
            BudgetState::Warning => BUDGET_PERCENT_WARN,
            _ => BUDGET_PERCENT,
        };
        let mut row = view()
            .app_class(Some(SharedString::from(BUDGET_ROW)))
            .child(
                view()
                    .app_class(Some(SharedString::from(bar_class)))
                    .child(segmented_led_bar(pct, SEGMENTS, None, tone, None)),
            );
        if let Some(percent) = budget.get().percent {
            row = row.child(
                text(format!("{:.0}%", percent.round()))
                    .app_class(Some(SharedString::from(percent_class))),
            );
        }
        root = root.child(row);
    }
    if terminal && draw_track {
        let pct = budget.get().percent.unwrap_or(0.0) as f32;
        root = root.child(
            nsh_base::progress()
                .value(move || pct.clamp(0.0, 100.0))
                .indeterminate(false)
                .accessibility_label(None)
                .app_class(Some(SharedString::from("w-full"))),
        );
    }
    let view_data = budget.get();
    let mut copy = view().app_class(Some(SharedString::from(BUDGET_COPY)));
    let percent_text = view_data
        .percent
        .map(|percent| format!("{:.0}%", percent.round()));
    match state {
        BudgetState::Normal => {
            let used = view_data.used.clone().unwrap_or_default();
            match &view_data.limit {
                Some(limit) => {
                    copy = copy.child(text(format!("{used} / {limit}"))).child(
                        text(percent_text.unwrap_or_default())
                            .app_class(Some(SharedString::from(BUDGET_MUTED))),
                    );
                }
                None => {
                    copy = copy.child(text(format!("{used} used")));
                }
            }
        }
        BudgetState::Warning => {
            let used = view_data.used.clone().unwrap_or_default();
            let limit = view_data.limit.clone().unwrap_or_default();
            let class = if terminal { BUDGET_WARN } else { BUDGET_MUTED };
            copy = copy
                .child(text(format!("{used} / {limit}")))
                .child(
                    text(percent_text.unwrap_or_default())
                        .app_class(Some(SharedString::from(class))),
                )
                .child(text("[~] Near limit").app_class(Some(SharedString::from(BUDGET_WARN))));
        }
        BudgetState::Exceeded => {
            let used = view_data.used.clone().unwrap_or_default();
            let limit = view_data.limit.clone().unwrap_or_default();
            let over = view_data
                .overage
                .clone()
                .unwrap_or_else(|| "over limit".to_owned());
            copy = copy
                .child(text(format!("{used} / {limit}")))
                .child(
                    text(percent_text.unwrap_or_default())
                        .app_class(Some(SharedString::from(BUDGET_BAD))),
                )
                .child(
                    text(format!("[!] Over limit {over}"))
                        .app_class(Some(SharedString::from(BUDGET_BAD))),
                );
        }
        BudgetState::Unlimited => {
            let used = view_data.used.clone().unwrap_or_default();
            copy = copy
                .child(text(format!("{used} used")))
                .child(text("No limit").app_class(Some(SharedString::from(BUDGET_MUTED))));
        }
        BudgetState::Unknown => {
            let used = view_data.used.clone().unwrap_or_default();
            copy = copy
                .child(text(format!("{used} used")))
                .child(text("[i] Limit —").app_class(Some(SharedString::from(BUDGET_MUTED))));
        }
    }
    if props.action.get().is_some() {
        copy = copy.child(
            view()
                .app_class(Some(SharedString::from(BUDGET_ACTION)))
                .child(props.action.place(|slot| slot)),
        );
    }
    root = root.child(copy);
    if disabled {
        let reason = props
            .disabled_reason
            .get()
            .unwrap_or_else(|| SharedString::from("Budget tracking is disabled"));
        root = root
            .child(text(format!("[!] {reason}")).app_class(Some(SharedString::from(BUDGET_MUTED))));
    }
    root.into_element()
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
        let all = format!(
            "{ROOT} {ROOT_GUI} {BAR_GUI} {LABEL_SLOT} {TRACK} {INDICATOR} {METER} \
             {BUDGET_ROOT} {BUDGET_ROW} {BUDGET_BAR} {BUDGET_BAR_EXCEEDED} {BUDGET_PERCENT} \
             {BUDGET_PERCENT_WARN} {BUDGET_PERCENT_BAD} {BUDGET_COPY} {BUDGET_MUTED} \
             {BUDGET_WARN} {BUDGET_BAD} {BUDGET_ACTION} {BUDGET_DISABLED} w-full"
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn budget_states_follow_the_eighty_percent_threshold() {
        assert_eq!(
            BudgetState::from_values(12.4, Some(20.0), true),
            BudgetState::Normal
        );
        assert_eq!(
            BudgetState::from_values(16.0, Some(20.0), true),
            BudgetState::Warning
        );
        assert_eq!(
            BudgetState::from_values(20.0, Some(20.0), true),
            BudgetState::Warning
        );
        assert_eq!(
            BudgetState::from_values(20.6, Some(20.0), true),
            BudgetState::Exceeded
        );
        assert_eq!(
            BudgetState::from_values(12.4, None, true),
            BudgetState::Unlimited
        );
        assert_eq!(
            BudgetState::from_values(12.4, None, false),
            BudgetState::Unknown
        );
    }

    #[test]
    fn budget_figures_use_the_template() {
        assert_eq!(format_budget_value(Some("${value}"), 12.4, 2), "$12.40");
        assert_eq!(format_budget_value(Some("$"), 0.6, 2), "$0.60");
        assert_eq!(format_budget_value(None, 12.4, 2), "12.40");
        assert_eq!(format_budget_value(None, 12.4, 0), "12");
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
