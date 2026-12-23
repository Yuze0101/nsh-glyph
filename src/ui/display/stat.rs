//! A labelled figure for grids of metrics.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dot_digits::{DotDigitsSize, DotDigitsStyle, DotDigitsTone, dot_digits};
use crate::ui::foundation::motion::{Glow, Rung, motion_active};
use crate::ui::foundation::style::sx;

const STAT: &str = "flex min-w-0 flex-col gap-1 py-1";
const GROUPED: &str = "min-w-[108px] flex-[1_0_108px]";
const LABEL: &str = sx![mono, meta, "font-bold", muted_ink];
const VALUE_ROW: &str = "flex flex-row items-baseline gap-1";
const VALUE: &str = sx![display_hero, ink];
const UNIT: &str = sx![mono, meta, "font-bold", muted_ink];
const NOTE: &str = sx![mono, meta, "leading-relaxed", muted_ink];
const GROUP: &str = "flex flex-row flex-wrap gap-3";
const ACCENT_RULE: &str = sx![signal_rule_end, "pl-2"];

/// The tone of a [`Stat`] value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum StatTone {
    /// The page ink.
    #[default]
    Default,
    /// Marked by a primary accent rule while keeping ink readability.
    Accent,
    /// A destructive or failing figure.
    Danger,
    /// A quiet figure.
    Muted,
}

/// How a [`Stat`] renders its primary numeral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum StatDisplay {
    /// Crisp monospace display numerals.
    #[default]
    Text,
    /// Physical 5×7 LED dot-matrix numerals via [`DotDigits`].
    Matrix,
}

impl StatTone {
    fn classes(self) -> &'static str {
        match self {
            StatTone::Default | StatTone::Accent => sx![ink],
            StatTone::Danger => sx![danger_ink],
            StatTone::Muted => sx![muted_ink],
        }
    }

    fn root_classes(self) -> &'static str {
        match self {
            StatTone::Accent => ACCENT_RULE,
            _ => "",
        }
    }

    fn dot_tone(self) -> DotDigitsTone {
        match self {
            StatTone::Default => DotDigitsTone::Default,
            StatTone::Accent => DotDigitsTone::Accent,
            StatTone::Danger => DotDigitsTone::Danger,
            StatTone::Muted => DotDigitsTone::Muted,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct StatGroupContext;

/// Props for [`Stat`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatProps {
    /// The small label above the value.
    pub label: Prop<Option<SharedString>>,
    /// The figure itself.
    pub value: Prop<Option<SharedString>>,
    /// A unit drawn beside the value, such as `ms` or `%`.
    pub unit: Prop<Option<SharedString>>,
    /// A quieter line under the value.
    pub note: Prop<Option<SharedString>>,
    /// The value's tone.
    #[prop(default)]
    pub tone: Prop<StatTone>,
    /// Renders the numeral as monospace text or 5×7 LED dot-matrix digits.
    #[prop(default)]
    pub display: Prop<StatDisplay>,
    /// Keeps a long value on one line, ending in an ellipsis.
    #[prop(default)]
    pub truncate: Prop<bool>,
}

/// Props for [`StatGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatGroupProps {
    /// The stats.
    pub children: Prop<Children>,
}

/// A small muted label over a larger value, for grids of figures.
#[component]
pub fn Stat(props: StatProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    let value = props.value;
    let unit = props.unit;
    let note = props.note;
    let grouped = use_context::<StatGroupContext>().is_some();
    let glow = Glow::new();
    let last = stored(value.get_untracked());
    effect(move || {
        let now = value.get();
        let before = last.replace(now.clone());
        if before != now {
            glow.pulse(motion_active(true));
        }
    });
    view()
        .app_class(move || {
            Some(cn([
                STAT,
                if grouped { GROUPED } else { "" },
                if props.truncate.get() { TRUNCATE } else { "" },
                props.tone.get().root_classes(),
            ]))
        })
        .child(
            view()
                .app_class(Some(SharedString::from(LABEL)))
                .child(dynamic(move || {
                    label.get().map(|value| text(value).into_element())
                })),
        )
        .child(
            view()
                .app_class(Some(SharedString::from(VALUE_ROW)))
                .child(dynamic(move || {
                    let display = props.display.get();
                    let tone = props.tone.get();
                    value.get().map(|val| match display {
                        StatDisplay::Matrix => dot_digits()
                            .value(val)
                            .style(DotDigitsStyle::Led)
                            .size(DotDigitsSize::Sm)
                            .tone(tone.dot_tone())
                            .into_element(),
                        StatDisplay::Text => {
                            let rung = glow.rung();
                            let classes = if rung == Rung::Rest {
                                cn([VALUE, tone.classes()])
                            } else {
                                cn([VALUE, rung.surface(), rung.ink()])
                            };
                            view()
                                .app_class(Some(classes))
                                .child(text(val))
                                .into_element()
                        }
                    })
                }))
                .child(dynamic(move || {
                    unit.get().map(|value| {
                        view()
                            .app_class(Some(SharedString::from(UNIT)))
                            .child(text(value))
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            note.get().map(|value| {
                view()
                    .app_class(Some(SharedString::from(NOTE)))
                    .child(text(value))
                    .into_element()
            })
        }))
}

const TRUNCATE: &str = "truncate";

/// Several stats on one wrapping row, each sharing the width.
#[component]
pub fn StatGroup(props: StatGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(StatGroupContext);
    view()
        .app_class(Some(SharedString::from(GROUP)))
        .child(props.children)
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Stat>();
    registry.register::<StatGroup>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            STAT,
            GROUPED,
            LABEL,
            VALUE_ROW,
            VALUE,
            UNIT,
            NOTE,
            TRUNCATE,
            GROUP,
            ACCENT_RULE,
            StatTone::Default.classes(),
            StatTone::Accent.classes(),
            StatTone::Danger.classes(),
            StatTone::Muted.classes(),
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
