//! A theme picker of mini-workbench previews rather than color blocks.

use std::{cell::RefCell, rc::Rc};

use nsh_core::Checked;
use nsh_core::prelude::*;

use crate::cn::cn;

const ROOT: &str = "flex w-full min-w-0 flex-wrap gap-3 bg-background font-mono text-foreground";
const ROWS: &str = "flex w-full min-w-0 flex-row flex-wrap gap-3";
const CARD: &str = "flex min-w-[210px] max-w-[320px] flex-1 flex-col gap-2 border-0 \
    bg-transparent p-0 text-left font-mono text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const CARD_OFF: &str = "cursor-default";
const THUMB: &str = "flex h-[76px] w-full min-w-0 flex-col overflow-hidden border";
const THUMB_CURRENT: &str = "border border-primary";
const THUMB_IDLE: &str = "border-border hover:border-foreground";
const THUMB_TOP: &str = "flex h-4 shrink-0 flex-row items-center gap-1 border-b px-1.5";
const THUMB_BODY: &str = "flex min-w-0 flex-1 flex-col justify-center gap-1 px-2";
const THUMB_LINE: &str = "h-1 w-3/4";
const THUMB_LINE_SHORT: &str = "h-1 w-1/2";
const THUMB_CONTROLS: &str = "mt-0.5 flex flex-row items-center justify-between";
const THUMB_FIELD: &str = "flex h-4 w-16 items-center border px-1";
const THUMB_FIELD_LINE: &str = "h-1 w-5";
const THUMB_BUTTON: &str = "flex h-4 w-9 items-center justify-center";
const THUMB_BUTTON_LINE: &str = "h-1 w-5";
const THUMB_SPLIT: &str = "flex w-full min-w-0 flex-row";
const HEAD: &str = "flex min-w-0 flex-row flex-wrap items-baseline gap-2";
const NAME: &str = "min-w-0 font-mono text-[13px] font-bold text-foreground";
const NAME_OFF: &str = "min-w-0 font-mono text-[13px] font-bold text-muted-foreground";
const CURRENT: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const BADGE: &str = "shrink-0 border border-border px-1 font-mono text-[11px] font-bold \
    text-muted-foreground";
const DESCRIPTION: &str = "line-clamp-2 font-mono text-[13px] leading-snug text-muted-foreground";
const REASON: &str = "font-mono text-[11px] text-muted-foreground";

/// The palette a [`ThemeOption`] previews without embedding literal colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ThemePalette {
    /// The app's active theme tokens.
    #[default]
    App,
    /// Built-in ASCII light palette.
    AsciiLight,
    /// Built-in ASCII dark palette.
    AsciiDark,
    /// Built-in Monochrome light palette.
    MonochromeLight,
    /// Built-in Monochrome dark palette.
    MonochromeDark,
    /// Built-in Amber light palette.
    AmberLight,
    /// Built-in Amber dark palette.
    AmberDark,
    /// Follows the system: split light/dark preview.
    Auto,
}

/// One selectable theme card.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ThemeOption {
    /// Stable identifier reported by `onPreview` and `onSelect`.
    pub id: SharedString,
    /// Theme name.
    pub name: SharedString,
    /// One-line description.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Which real token palette draws the mini workbench.
    #[prop(default)]
    pub palette: ThemePalette,
    /// Blocks selection and mutes the card.
    #[prop(default)]
    pub disabled: bool,
    /// Why the theme is unavailable.
    #[prop(skip_none)]
    pub disabled_reason: Option<SharedString>,
    /// Optional short tag shown beside the name.
    #[prop(skip_none)]
    pub badge: Option<SharedString>,
    /// Spoken palette description overriding the default English palette name.
    #[prop(skip_none)]
    pub palette_label: Option<SharedString>,
}

impl ThemeOption {
    /// A theme option with an id, name and palette.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        palette: ThemePalette,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: None,
            palette,
            disabled: false,
            disabled_reason: None,
            badge: None,
            palette_label: None,
        }
    }

    /// Adds a description.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Marks the option unavailable with a reason.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = true;
        self.disabled_reason = Some(reason.into());
        self
    }

    /// Overrides the spoken palette description for assistive labels.
    pub fn palette_label(mut self, label: impl Into<SharedString>) -> Self {
        self.palette_label = Some(label.into());
        self
    }
}

/// Copy and accessibility overrides for [`ThemeSwatches`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ThemeSwatchesLabels {
    /// Visible current-theme marker; defaults to `[✓] Current`.
    #[prop(skip_none)]
    pub current: Option<SharedString>,
    /// Visible Auto palette badge; defaults to `[A] Auto`.
    #[prop(skip_none)]
    pub auto: Option<SharedString>,
    /// Visible unavailable marker; defaults to `[i] Unavailable`.
    #[prop(skip_none)]
    pub unavailable: Option<SharedString>,
    /// Spoken radiogroup label; defaults to `Theme`.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Spoken current marker in an option's label; defaults to `current`.
    #[prop(skip_none)]
    pub current_spoken: Option<SharedString>,
    /// Spoken unavailable marker in an option's label; defaults to `unavailable`.
    #[prop(skip_none)]
    pub unavailable_spoken: Option<SharedString>,
}

impl ThemeSwatchesLabels {
    fn current_text(&self) -> SharedString {
        self.current
            .clone()
            .unwrap_or_else(|| SharedString::from("[✓] Current"))
    }

    fn auto_text(&self) -> SharedString {
        self.auto
            .clone()
            .unwrap_or_else(|| SharedString::from("[A] Auto"))
    }

    fn unavailable_text(&self) -> SharedString {
        self.unavailable
            .clone()
            .unwrap_or_else(|| SharedString::from("[i] Unavailable"))
    }

    fn unavailable_text_with_reason(&self, reason: Option<&str>) -> SharedString {
        match reason {
            Some(reason) => SharedString::from(format!("{} · {reason}", self.unavailable_text())),
            None => self.unavailable_text(),
        }
    }

    fn group_text(&self) -> SharedString {
        self.group
            .clone()
            .unwrap_or_else(|| SharedString::from("Theme"))
    }

    fn current_spoken_text(&self) -> SharedString {
        self.current_spoken
            .clone()
            .unwrap_or_else(|| SharedString::from("current"))
    }

    fn unavailable_spoken_text(&self) -> SharedString {
        self.unavailable_spoken
            .clone()
            .unwrap_or_else(|| SharedString::from("unavailable"))
    }
}

fn palette_description(theme: &ThemeOption) -> SharedString {
    if let Some(label) = &theme.palette_label {
        return label.clone();
    }
    SharedString::from(match theme.palette {
        ThemePalette::Auto => "system auto light and dark",
        ThemePalette::AsciiLight => "ASCII light",
        ThemePalette::AsciiDark => "ASCII dark",
        ThemePalette::MonochromeLight => "Monochrome light",
        ThemePalette::MonochromeDark => "Monochrome dark",
        ThemePalette::AmberLight => "Amber light",
        ThemePalette::AmberDark => "Amber dark",
        ThemePalette::App => "current theme",
    })
}

/// Props for [`ThemeSwatches`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThemeSwatchesProps {
    /// Available themes.
    #[prop(default)]
    pub themes: Prop<Vec<ThemeOption>>,
    /// Controlled selected theme id; `None` keeps local selection.
    pub value: Prop<Option<SharedString>>,
    /// Optional localized copy and accessibility labels.
    #[prop(default)]
    pub labels: Prop<ThemeSwatchesLabels>,
}

/// Events emitted by [`ThemeSwatches`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThemeSwatchesEvent {
    /// Hovering or focusing a card previews it; `None` clears the preview.
    /// The selection does not change until `Select`.
    #[args(id)]
    Preview(Option<SharedString>),
    /// The user explicitly selected a theme by click, Enter or Space.
    #[args(id)]
    Select(SharedString),
}

/// The token roles a mini workbench preview needs.
#[derive(Clone, Copy)]
struct MiniPalette {
    background: AdaptiveColor,
    card: AdaptiveColor,
    foreground: AdaptiveColor,
    secondary: AdaptiveColor,
    muted_foreground: AdaptiveColor,
    primary: AdaptiveColor,
    primary_foreground: AdaptiveColor,
    input: AdaptiveColor,
}

impl MiniPalette {
    fn app() -> Self {
        let theme = nsh_base::theme();
        Self {
            background: theme.background,
            card: theme.card,
            foreground: theme.foreground,
            secondary: theme.secondary,
            muted_foreground: theme.muted_foreground,
            primary: theme.primary,
            primary_foreground: theme.primary_foreground,
            input: theme.input,
        }
    }
}

fn force_appearance(color: AdaptiveColor, dark: bool) -> AdaptiveColor {
    let value = if dark { color.dark } else { color.light };
    AdaptiveColor::new(value, value)
}

fn built_in_theme(id: &str) -> Option<nsh_base::Theme> {
    crate::theme::theme_of(id).and_then(|info| nsh_base::Theme::from_json(info.file).ok())
}

fn built_in_palette(id: &str, dark: bool) -> MiniPalette {
    let Some(theme) = built_in_theme(id) else {
        return MiniPalette::app();
    };
    MiniPalette::from_theme(&theme, dark)
}

impl MiniPalette {
    fn from_theme(theme: &nsh_base::Theme, dark: bool) -> Self {
        Self {
            background: force_appearance(theme.background, dark),
            card: force_appearance(theme.card, dark),
            foreground: force_appearance(theme.foreground, dark),
            secondary: force_appearance(theme.secondary, dark),
            muted_foreground: force_appearance(theme.muted_foreground, dark),
            primary: force_appearance(theme.primary, dark),
            primary_foreground: force_appearance(theme.primary_foreground, dark),
            input: force_appearance(theme.input, dark),
        }
    }
}

fn palette_for(palette: ThemePalette) -> MiniPalette {
    match palette {
        ThemePalette::App | ThemePalette::Auto => MiniPalette::app(),
        ThemePalette::AsciiLight => built_in_palette("ascii", false),
        ThemePalette::AsciiDark => built_in_palette("ascii", true),
        ThemePalette::MonochromeLight => built_in_palette("monochrome", false),
        ThemePalette::MonochromeDark => built_in_palette("monochrome", true),
        ThemePalette::AmberLight => built_in_palette("amber", false),
        ThemePalette::AmberDark => built_in_palette("amber", true),
    }
}

fn workbench(palette: &MiniPalette) -> AnyElement {
    view()
        .bg(palette.background)
        .text_color(palette.foreground)
        .border_color(palette.input)
        .app_class(Some(SharedString::from(
            "flex h-full min-w-0 flex-1 flex-col",
        )))
        .child(
            view()
                .bg(palette.card)
                .border_color(palette.input)
                .app_class(Some(SharedString::from(THUMB_TOP)))
                .child(
                    view()
                        .bg(palette.primary)
                        .app_class(Some(SharedString::from("size-1.5 shrink-0"))),
                )
                .child(
                    view()
                        .bg(palette.foreground)
                        .app_class(Some(SharedString::from("h-1 w-6 shrink-0"))),
                )
                .child(
                    view()
                        .bg(palette.muted_foreground)
                        .app_class(Some(SharedString::from("ml-auto h-1 w-3 shrink-0"))),
                ),
        )
        .child(
            view()
                .app_class(Some(SharedString::from(THUMB_BODY)))
                .child(
                    view()
                        .bg(palette.foreground)
                        .app_class(Some(SharedString::from(THUMB_LINE))),
                )
                .child(
                    view()
                        .bg(palette.muted_foreground)
                        .app_class(Some(SharedString::from(THUMB_LINE_SHORT))),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(THUMB_CONTROLS)))
                        .child(
                            view()
                                .bg(palette.secondary)
                                .border_color(palette.input)
                                .app_class(Some(SharedString::from(THUMB_FIELD)))
                                .child(
                                    view()
                                        .bg(palette.muted_foreground)
                                        .app_class(Some(SharedString::from(THUMB_FIELD_LINE))),
                                ),
                        )
                        .child(
                            view()
                                .bg(palette.primary)
                                .app_class(Some(SharedString::from(THUMB_BUTTON)))
                                .child(
                                    view()
                                        .bg(palette.primary_foreground)
                                        .app_class(Some(SharedString::from(THUMB_BUTTON_LINE))),
                                ),
                        ),
                ),
        )
        .into_element()
}

fn thumbnail(palette: ThemePalette) -> AnyElement {
    if palette == ThemePalette::Auto {
        let light = palette_for(ThemePalette::AsciiLight);
        let dark = palette_for(ThemePalette::AsciiDark);
        return view()
            .app_class(Some(SharedString::from(THUMB_SPLIT)))
            .child(workbench(&light))
            .child(workbench(&dark))
            .into_element();
    }
    workbench(&palette_for(palette))
}

fn move_focus(refs: &Rc<RefCell<Vec<ElementRef>>>, index: usize, forward: bool) {
    let refs = refs.borrow();
    let len = refs.len();
    if len == 0 {
        return;
    }
    let next = if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    };
    if let Some(target) = refs.get(next) {
        target.focus();
    }
}

/// Theme cards showing mini-workbench previews; hover previews, explicit select commits.
#[component]
pub fn ThemeSwatches(props: ThemeSwatchesProps, cx: Scope<ThemeSwatchesEvent>) -> impl IntoElement {
    let initial_id = props
        .value
        .get_untracked()
        .or_else(|| {
            props
                .themes
                .get_untracked()
                .into_iter()
                .find(|theme| !theme.disabled)
                .map(|theme| theme.id.clone())
        })
        .unwrap_or_default();
    let own_value = signal(initial_id);
    let selected = computed(move || {
        props
            .value
            .get()
            .or_else(|| Some(own_value.get()))
            .unwrap_or_default()
    });
    effect(move || {
        if props.value.get().is_some() {
            return;
        }
        let themes = props.themes.get();
        let current = own_value.get_untracked();
        if themes
            .iter()
            .any(|theme| !theme.disabled && theme.id.as_str() == current.as_str())
        {
            return;
        }
        if let Some(first) = themes.iter().find(|theme| !theme.disabled) {
            untracked(|| own_value.set(first.id.clone()));
        }
    });
    let refs = Rc::new(RefCell::new(Vec::<ElementRef>::new()));
    let preview = Rc::new(move |id: Option<SharedString>| {
        cx.emit(ThemeSwatchesEvent::Preview(id));
    });
    let select = Rc::new(move |id: SharedString| {
        untracked(|| own_value.set(id.clone()));
        cx.emit(ThemeSwatchesEvent::Select(id));
    });
    let labels = props.labels;
    view()
        .role(AccessibilityRole::Radiogroup)
        .label(move || labels.get().group_text())
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            refs.borrow_mut().clear();
            let copy = labels.get();
            let themes = props.themes.get();
            let current = selected.get();
            let mut row = view().app_class(Some(SharedString::from(ROWS)));
            for theme in themes {
                let id = theme.id.clone();
                let disabled = theme.disabled;
                let is_current = current == id && !disabled;
                let row_ref = element_ref();
                let index = {
                    refs.borrow_mut().push(row_ref);
                    refs.borrow().len().saturating_sub(1)
                };
                let refs_keys = refs.clone();
                let preview_enter = preview.clone();
                let preview_leave = preview.clone();
                let preview_focus = preview.clone();
                let preview_blur = preview.clone();
                let select_press = select.clone();
                let id_press = id.clone();
                let id_enter = id.clone();
                let id_leave = id.clone();
                let id_focus = id.clone();
                let palette = theme.palette;
                let palette_name = palette_description(&theme);
                let spoken = format!(
                    "{}, {palette_name}{}{}{}",
                    theme.name,
                    if is_current {
                        format!(", {}", copy.current_spoken_text())
                    } else {
                        String::new()
                    },
                    if let Some(desc) = theme.description.as_ref() {
                        format!(", {desc}")
                    } else {
                        String::new()
                    },
                    if disabled {
                        format!(
                            ", {}{}",
                            copy.unavailable_spoken_text(),
                            theme
                                .disabled_reason
                                .as_ref()
                                .map_or_else(String::new, |reason| format!(": {reason}"))
                        )
                    } else {
                        String::new()
                    }
                );
                let mut card = view()
                    .role(AccessibilityRole::Radio)
                    .element_ref(&row_ref)
                    .label(spoken)
                    .focusable(!disabled)
                    .disabled(disabled)
                    .accessibility_state(move || AccessibilityState {
                        checked: Some(if is_current {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        disabled,
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(cn([CARD, if disabled { CARD_OFF } else { "" }])));
                if !disabled {
                    let id_press = id_press.clone();
                    card = card
                        .on_press(move |_: &()| {
                            (select_press)(id_press.clone());
                        })
                        .on_mouse_enter(move |_: &MouseEvent| {
                            (preview_enter)(Some(id_enter.clone()));
                        })
                        .on_mouse_leave(move |_: &MouseEvent| {
                            (preview_leave)(None);
                        })
                        .on_focus(move || {
                            (preview_focus)(Some(id_focus.clone()));
                        })
                        .on_blur(move || {
                            (preview_blur)(None);
                        })
                        .on_key_down(move |event: &KeyEvent| {
                            if event.is_composing {
                                return;
                            }
                            if event.key.as_str() == "ArrowRight" {
                                move_focus(&refs_keys, index, true);
                            } else if event.key.as_str() == "ArrowLeft" {
                                move_focus(&refs_keys, index, false);
                            }
                        });
                }
                let mut head = view().app_class(Some(SharedString::from(HEAD))).child(
                    text(theme.name.clone()).app_class(Some(SharedString::from(if disabled {
                        NAME_OFF
                    } else {
                        NAME
                    }))),
                );
                if palette == ThemePalette::Auto {
                    head = head
                        .child(text(copy.auto_text()).app_class(Some(SharedString::from(BADGE))));
                } else if let Some(badge) = theme.badge.clone() {
                    head = head.child(text(badge).app_class(Some(SharedString::from(BADGE))));
                }
                if is_current {
                    head = head.child(
                        text(copy.current_text()).app_class(Some(SharedString::from(CURRENT))),
                    );
                }
                let mut body = card
                    .child(
                        view()
                            .app_class(Some(cn([
                                THUMB,
                                if is_current {
                                    THUMB_CURRENT
                                } else {
                                    THUMB_IDLE
                                },
                            ])))
                            .child(thumbnail(palette)),
                    )
                    .child(head);
                if let Some(description) = theme.description.clone() {
                    body = body
                        .child(text(description).app_class(Some(SharedString::from(DESCRIPTION))));
                }
                if disabled {
                    body = body.child(
                        text(copy.unavailable_text_with_reason(theme.disabled_reason.as_deref()))
                            .app_class(Some(SharedString::from(REASON))),
                    );
                }
                row = row.child(body);
            }
            Some(row.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ThemeSwatches>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_palettes_resolve_real_theme_tokens() {
        let light = palette_for(ThemePalette::AsciiLight);
        let dark = palette_for(ThemePalette::AsciiDark);
        assert_ne!(light.background.light, dark.background.light);
        let mono = palette_for(ThemePalette::MonochromeLight);
        assert_eq!(mono.background.light, mono.background.dark);
    }

    #[test]
    fn default_labels_keep_english_copy() {
        let labels = ThemeSwatchesLabels::default();
        assert_eq!(labels.current_text().as_ref(), "[✓] Current");
        assert_eq!(labels.auto_text().as_ref(), "[A] Auto");
        assert_eq!(labels.unavailable_text().as_ref(), "[i] Unavailable");
        assert_eq!(
            labels.unavailable_text_with_reason(None).as_ref(),
            "[i] Unavailable"
        );
        assert_eq!(
            labels
                .unavailable_text_with_reason(Some("No theme file"))
                .as_ref(),
            "[i] Unavailable · No theme file"
        );
        assert_eq!(labels.group_text().as_ref(), "Theme");
        assert_eq!(labels.current_spoken_text().as_ref(), "current");
        assert_eq!(labels.unavailable_spoken_text().as_ref(), "unavailable");
    }

    #[test]
    fn label_overrides_replace_visible_and_spoken_copy() {
        let labels = ThemeSwatchesLabels {
            current: Some(SharedString::from("[✓] 当前")),
            auto: Some(SharedString::from("[A] 自动")),
            unavailable: Some(SharedString::from("[i] 不可用")),
            group: Some(SharedString::from("主题")),
            current_spoken: Some(SharedString::from("当前主题")),
            unavailable_spoken: Some(SharedString::from("不可用")),
        };
        assert_eq!(labels.current_text().as_ref(), "[✓] 当前");
        assert_eq!(labels.auto_text().as_ref(), "[A] 自动");
        assert_eq!(labels.unavailable_text().as_ref(), "[i] 不可用");
        assert_eq!(
            labels
                .unavailable_text_with_reason(Some("缺少主题文件"))
                .as_ref(),
            "[i] 不可用 · 缺少主题文件"
        );
        assert_eq!(labels.group_text().as_ref(), "主题");
        assert_eq!(labels.current_spoken_text().as_ref(), "当前主题");
        assert_eq!(labels.unavailable_spoken_text().as_ref(), "不可用");
    }

    #[test]
    fn option_palette_label_overrides_spoken_palette_description() {
        let default = ThemeOption::new("ascii", "ASCII", ThemePalette::AsciiLight);
        assert_eq!(palette_description(&default).as_ref(), "ASCII light");
        let localized = default.palette_label("ASCII 浅色");
        assert_eq!(palette_description(&localized).as_ref(), "ASCII 浅色");
        assert_eq!(
            palette_description(&ThemeOption::new("auto", "Auto", ThemePalette::Auto)).as_ref(),
            "system auto light and dark"
        );
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            ROWS,
            CARD,
            CARD_OFF,
            THUMB,
            THUMB_CURRENT,
            THUMB_IDLE,
            THUMB_TOP,
            THUMB_BODY,
            THUMB_LINE,
            THUMB_LINE_SHORT,
            THUMB_CONTROLS,
            THUMB_FIELD,
            THUMB_FIELD_LINE,
            THUMB_BUTTON,
            THUMB_BUTTON_LINE,
            THUMB_SPLIT,
            HEAD,
            NAME,
            NAME_OFF,
            CURRENT,
            BADGE,
            DESCRIPTION,
            REASON,
            "size-1.5 shrink-0",
            "h-1 w-6 shrink-0",
            "ml-auto h-1 w-3 shrink-0",
            "flex h-full min-w-0 flex-1 flex-col",
            "flex-row flex-wrap gap-3",
            "gap-3",
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
