//! A preview address bar with local-URL validation, navigation, viewport
//! width selection, external opening and annotation mode.

use nsh_core::{Checked, prelude::*};

use crate::ui::actions::{ToggleGroupType, toggle_group, toggle_group_item};
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::forms_ext::toggle::{ToggleSize, ToggleVariant};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col border-y border-border bg-background \
    font-mono text-foreground";
const ROOT_OFF: &str = "flex w-full min-w-0 flex-col border-y border-border bg-background \
    font-mono text-muted-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-2 py-1.5";
const INPUT: &str = "h-8 min-w-[160px] flex-1 border border-input bg-card px-2 font-mono \
    text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const INPUT_BAD: &str = "h-8 min-w-[160px] flex-1 border border-destructive bg-card px-2 \
    font-mono text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-destructive focus-visible:ring-2 focus-visible:ring-destructive";
const NAV_BUTTON: &str = "inline-flex size-8 shrink-0 cursor-pointer items-center justify-center \
    border border-border bg-card font-mono text-[13px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const NAV_OFF: &str = "inline-flex size-8 shrink-0 items-center justify-center border \
    border-border bg-card font-mono text-[13px] font-bold text-muted-foreground";
const BREAKPOINT: &str = "shrink-0 px-1.5 py-0.5 font-mono text-[11px] font-bold \
    tabular-nums text-muted-foreground";
const LOADING: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const ANNOTATE: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center gap-1.5 \
    border border-border bg-card px-2 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ANNOTATE_ON: &str = "inline-flex h-8 shrink-0 cursor-pointer flex-row items-center gap-1.5 \
    border border-border border-l-2 border-l-primary bg-secondary px-2 font-mono text-[11px] \
    font-bold text-accent-foreground hover:border-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";
const ANNOTATE_OFF: &str = "inline-flex h-8 shrink-0 items-center gap-1.5 border border-border \
    bg-card px-2 font-mono text-[11px] font-bold text-muted-foreground";
const ERROR: &str = "flex min-w-0 flex-row items-center gap-1 px-2 pb-1.5 font-mono text-[11px] \
    font-bold text-destructive";
const REASON: &str = "flex min-w-0 flex-row items-center gap-1 px-2 pb-1.5 font-mono \
    text-[11px] text-muted-foreground";
const INLINE_REASON: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";

/// The preview viewport width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum PreviewWidth {
    /// Desktop viewport, 1280 wide by default.
    #[default]
    Desktop,
    /// Mobile viewport, 390 wide by default.
    Mobile,
}

impl PreviewWidth {
    fn id(self) -> &'static str {
        match self {
            PreviewWidth::Desktop => "desktop",
            PreviewWidth::Mobile => "mobile",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "desktop" => Some(PreviewWidth::Desktop),
            "mobile" => Some(PreviewWidth::Mobile),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            PreviewWidth::Desktop => "Desktop",
            PreviewWidth::Mobile => "Mobile",
        }
    }
}

/// Props for [`BrowserBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BrowserBarProps {
    /// Controlled preview address.
    pub url: Prop<Option<SharedString>>,
    /// Initial address when uncontrolled.
    pub default_url: Prop<Option<SharedString>>,
    /// A refresh or navigation is in progress.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Controlled viewport width.
    #[prop(default)]
    pub width: Prop<PreviewWidth>,
    /// Desktop breakpoint shown beside the segmented control.
    #[prop(default = 1280)]
    pub desktop_breakpoint: Prop<u32>,
    /// Mobile breakpoint shown beside the segmented control.
    #[prop(default = 390)]
    pub mobile_breakpoint: Prop<u32>,
    /// Whether the host can pick elements in the preview for annotations.
    #[prop(default)]
    pub annotation_available: Prop<bool>,
    /// Controlled annotation mode.
    #[prop(default)]
    pub annotation_active: Prop<bool>,
    /// Why annotation mode is unavailable.
    pub annotation_unavailable_reason: Prop<Option<SharedString>>,
    /// Whether back and forward controls are shown.
    #[prop(default = true)]
    pub show_navigation: Prop<bool>,
    /// Back history is available.
    #[prop(default)]
    pub can_go_back: Prop<bool>,
    /// Forward history is available.
    #[prop(default)]
    pub can_go_forward: Prop<bool>,
    /// Disables the whole bar.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the bar is disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Spoken bar label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`BrowserBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BrowserBarEvent {
    /// The address text changed.
    #[args(url)]
    UrlChange(SharedString),
    /// Enter or a valid action requested navigation to this address.
    #[args(url)]
    Submit(SharedString),
    /// Refresh the current preview.
    Refresh,
    /// Go back in preview history.
    Back,
    /// Go forward in preview history.
    Forward,
    /// The viewport width changed.
    #[args(width)]
    WidthChange(PreviewWidth),
    /// Open the current address in an external browser.
    #[args(url)]
    ExternalOpen(SharedString),
    /// Annotation mode was toggled.
    #[args(active)]
    AnnotationChange(bool),
}

/// Whether an address is a usable local preview URL.
fn is_valid_preview_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return false;
    }
    let lower = trimmed.to_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("nsh://")
        || lower.starts_with("asset:/")
        || lower.starts_with("localhost")
        || lower.starts_with("127.0.0.1")
        || lower.starts_with("0.0.0.0")
        || lower.starts_with("[::1]")
        || lower.starts_with('/')
        || lower.starts_with("./")
        || lower.starts_with("../")
}

/// A preview address bar with navigation, viewport width and annotation mode.
#[component]
pub fn BrowserBar(props: BrowserBarProps, cx: Scope<BrowserBarEvent>) -> impl IntoElement {
    let own_url = signal(props.default_url.get_untracked().unwrap_or_default());
    let current_url = computed(move || props.url.get().unwrap_or_else(|| own_url.get()));
    let set_url = move |next: SharedString| {
        if props.url.get_untracked().is_none() {
            untracked(|| own_url.set(next.clone()));
        }
        cx.emit(BrowserBarEvent::UrlChange(next));
    };
    let input_ref = element_ref();
    view()
        .role(AccessibilityRole::Toolbar)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Preview browser bar"))
        })
        .app_class(move || {
            Some(SharedString::from(if props.disabled.get() {
                ROOT_OFF
            } else {
                ROOT
            }))
        })
        .child(dynamic(move || {
            let url = current_url.get();
            let valid = is_valid_preview_url(url.as_str());
            let loading = props.loading.get();
            let width = props.width.get();
            let breakpoint = match width {
                PreviewWidth::Desktop => props.desktop_breakpoint.get(),
                PreviewWidth::Mobile => props.mobile_breakpoint.get(),
            };
            let annotation_available = props.annotation_available.get();
            let annotation_active = props.annotation_active.get();
            let disabled = props.disabled.get();
            let terminal = !Dialect::current().has_pixel();
            let mut row = view().app_class(Some(SharedString::from(ROW)));
            if props.show_navigation.get() {
                let can_back = props.can_go_back.get() && !disabled;
                let can_forward = props.can_go_forward.get() && !disabled;
                let cx_back = cx;
                let mut back = view()
                    .role(AccessibilityRole::Button)
                    .label("Back")
                    .disabled(!can_back)
                    .focusable(can_back)
                    .accessibility_state(move || AccessibilityState {
                        disabled: !can_back,
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(if can_back {
                        NAV_BUTTON
                    } else {
                        NAV_OFF
                    })));
                if can_back {
                    back = back.on_press(move |_: &()| cx_back.emit(BrowserBarEvent::Back));
                }
                if terminal {
                    back = back.child(text("←"));
                } else {
                    back = back.child(pixel_icon_inline(
                        "arrow-left",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ));
                }
                let cx_forward = cx;
                let mut forward = view()
                    .role(AccessibilityRole::Button)
                    .label("Forward")
                    .disabled(!can_forward)
                    .focusable(can_forward)
                    .accessibility_state(move || AccessibilityState {
                        disabled: !can_forward,
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(if can_forward {
                        NAV_BUTTON
                    } else {
                        NAV_OFF
                    })));
                if can_forward {
                    forward =
                        forward.on_press(move |_: &()| cx_forward.emit(BrowserBarEvent::Forward));
                }
                if terminal {
                    forward = forward.child(text("→"));
                } else {
                    forward = forward.child(pixel_icon_inline(
                        "arrow-right",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ));
                }
                row = row.child(back).child(forward);
            }
            let address = nsh_base::input()
                .element_ref(&input_ref)
                .value(move || current_url.get().to_string())
                .placeholder(|| "http://localhost:3000".to_owned())
                .label(SharedString::from("Preview address"))
                .disabled(disabled)
                .readonly(disabled)
                .app_class(Some(SharedString::from(if valid {
                    INPUT
                } else {
                    INPUT_BAD
                })))
                .on_change(move |value: &str| {
                    set_url(SharedString::from(value.to_owned()));
                })
                .on_submit(move |value: &str| {
                    let value = SharedString::from(value.to_owned());
                    if is_valid_preview_url(value.as_str()) {
                        cx.emit(BrowserBarEvent::Submit(value));
                    }
                })
                .on_key_press(move |key: &str| {
                    if key == "Escape" {
                        input_ref.blur();
                    }
                });
            row = row.child(address);
            let cx_refresh = cx;
            row = row.child(
                button()
                    .label(Some(SharedString::from("Refresh")))
                    .icon(if terminal {
                        None
                    } else {
                        Some(SharedString::from("refresh"))
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(disabled || loading || !valid)
                    .accessibility_label(Some(SharedString::from("Refresh preview")))
                    .on_press(move || cx_refresh.emit(BrowserBarEvent::Refresh)),
            );
            if loading {
                row = row.child(text("[i] Loading").app_class(Some(SharedString::from(LOADING))));
            }
            let cx_width = cx;
            let width_group = toggle_group(vec![])
                .r#type(ToggleGroupType::Single)
                .variant(ToggleVariant::Segmented)
                .size(ToggleSize::Sm)
                .disabled(disabled)
                .value(Some(vec![SharedString::from(width.id())]))
                .on_value_change(move |values: &Vec<SharedString>| {
                    if let Some(next) = values.first().and_then(|id| PreviewWidth::from_id(id)) {
                        cx_width.emit(BrowserBarEvent::WidthChange(next));
                    }
                })
                .child(
                    toggle_group_item("desktop", "Desktop")
                        .icon(Some(SharedString::from("monitor"))),
                )
                .child(
                    toggle_group_item("mobile", "Mobile").icon(Some(SharedString::from("phone"))),
                );
            row = row.child(width_group).child(
                text(format!("{} {breakpoint}", width.label()))
                    .app_class(Some(SharedString::from(BREAKPOINT))),
            );
            let cx_external = cx;
            row = row.child(
                button()
                    .label(Some(SharedString::from(if terminal {
                        "↗ Open"
                    } else {
                        "Open"
                    })))
                    .icon(if terminal {
                        None
                    } else {
                        Some(SharedString::from("external-link"))
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(disabled || !valid)
                    .accessibility_label(Some(SharedString::from(
                        "Open address in external browser",
                    )))
                    .on_press(move || {
                        cx_external.emit(BrowserBarEvent::ExternalOpen(current_url.get_untracked()))
                    }),
            );
            if annotation_available {
                let cx_annotation = cx;
                let mut annotate = view()
                    .role(AccessibilityRole::Button)
                    .label(format!(
                        "Annotation mode: {}",
                        if annotation_active { "on" } else { "off" }
                    ))
                    .disabled(disabled)
                    .focusable(!disabled)
                    .accessibility_state(move || AccessibilityState {
                        pressed: Some(if annotation_active {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        disabled,
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(if disabled {
                        ANNOTATE_OFF
                    } else if annotation_active {
                        ANNOTATE_ON
                    } else {
                        ANNOTATE
                    })));
                if !disabled {
                    annotate = annotate.on_press(move |_: &()| {
                        cx_annotation.emit(BrowserBarEvent::AnnotationChange(!annotation_active));
                    });
                }
                if terminal {
                    annotate = annotate.child(text(if annotation_active {
                        "[✓] Annotate"
                    } else {
                        "Annotate"
                    }));
                } else {
                    annotate = annotate
                        .child(pixel_icon_inline(
                            "pencil",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        ))
                        .child(text(if annotation_active {
                            "[✓] Annotate"
                        } else {
                            "Annotate"
                        }));
                }
                row = row.child(annotate);
            } else {
                let mut unavailable = view()
                    .role(AccessibilityRole::Button)
                    .label("Annotation mode unavailable")
                    .disabled(true)
                    .focusable(false)
                    .accessibility_state(move || AccessibilityState {
                        disabled: true,
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(ANNOTATE_OFF)));
                if !terminal {
                    unavailable = unavailable.child(pixel_icon_inline(
                        "pencil",
                        PixelIconSize::Xs,
                        PixelIconTone::Muted,
                    ));
                }
                row = row.child(unavailable.child(text("Annotate")));
            }
            let mut root = view().child(row);
            if !valid {
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(ERROR)))
                        .child(text("[!] Address is invalid or empty")),
                );
            }
            let mut reasons: Vec<SharedString> = Vec::new();
            if !annotation_available {
                reasons.push(
                    props
                        .annotation_unavailable_reason
                        .get()
                        .unwrap_or_else(|| {
                            SharedString::from("Host does not provide element picking")
                        }),
                );
            }
            if disabled {
                reasons.push(
                    props
                        .disabled_reason
                        .get()
                        .unwrap_or_else(|| SharedString::from("Preview bar is disabled")),
                );
            }
            if !reasons.is_empty() {
                let reason = reasons
                    .iter()
                    .map(|reason| reason.as_str())
                    .collect::<Vec<_>>()
                    .join(" · ");
                root = root.child(
                    view().app_class(Some(SharedString::from(REASON))).child(
                        text(format!("[i] {reason}"))
                            .app_class(Some(SharedString::from(INLINE_REASON))),
                    ),
                );
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<BrowserBar>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROOT_OFF,
            ROW,
            INPUT,
            INPUT_BAD,
            NAV_BUTTON,
            NAV_OFF,
            BREAKPOINT,
            LOADING,
            ANNOTATE,
            ANNOTATE_ON,
            ANNOTATE_OFF,
            ERROR,
            REASON,
            INLINE_REASON,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn local_addresses_validate() {
        assert!(is_valid_preview_url("http://localhost:4173/"));
        assert!(is_valid_preview_url(
            "https://yuze0101.github.io/nsh-glyph/"
        ));
        assert!(is_valid_preview_url("127.0.0.1:3000"));
        assert!(is_valid_preview_url("/preview/index.html"));
        assert!(!is_valid_preview_url(""));
        assert!(!is_valid_preview_url("   "));
        assert!(!is_valid_preview_url("not a url"));
        assert!(!is_valid_preview_url("javascript:alert(1)"));
    }
}
