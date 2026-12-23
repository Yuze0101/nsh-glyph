//! A hard-cut Unicode / matrix-dot terminal cursor.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

#[cfg(test)]
use crate::cn::cn;
use crate::ui::foundation::motion::{BLINK_INTERVAL, motion_active};

const BASE: &str = sx![
    "inline-flex shrink-0 items-center justify-center",
    mono,
    body,
    "font-bold leading-none",
    ink
];
/// The cursor shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CursorMode {
    /// A solid Unicode block `█`.
    #[default]
    Block,
    /// A lower half block `▄`.
    Half,
    /// A full 2x4 Braille dot block `⣿`.
    Braille,
    /// An underscore `_`.
    Underscore,
    /// A crisp vertical bar `▏`.
    Bar,
    /// A 7-bit ASCII `#` block.
    Ascii,
}

impl CursorMode {
    fn symbol(self) -> &'static str {
        match self {
            CursorMode::Block => "█",
            CursorMode::Half => "▄",
            CursorMode::Braille => "⣿",
            CursorMode::Underscore => "_",
            CursorMode::Bar => "▏",
            CursorMode::Ascii => "#",
        }
    }
}

/// Props for [`Cursor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CursorProps {
    /// Cursor shape.
    #[prop(default)]
    pub mode: Prop<CursorMode>,
    /// Toggles hard-cut visibility stepping when true.
    #[prop(default)]
    pub blink: Prop<bool>,
    /// Hides decorative cursors from assistive technology.
    #[prop(default = true)]
    pub decorative: Prop<bool>,
    /// Spoken label when not decorative.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// A hard-cut terminal cursor (`█`, `▄`, `⣿`, `_`, `▏`, `#`).
#[component]
pub fn Cursor(props: CursorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let visible = signal(true);
    effect(move || {
        if !motion_active(props.blink.get()) {
            untracked(|| visible.set(true));
            return;
        }
        let task = set_interval(BLINK_INTERVAL, move || {
            untracked(|| visible.update(|v| *v = !*v));
        });
        cleanup(move || task.cancel());
    });

    view()
        .accessibility_elements_hidden(move || props.decorative.get())
        .label(move || props.accessibility_label.get().unwrap_or_default())
        .app_class(Some(SharedString::from(BASE)))
        .child(text(move || {
            if props.blink.get() && motion_active(true) && !visible.get() {
                " "
            } else {
                props.mode.get().symbol()
            }
        }))
}

impl CursorElement {
    /// `.mode(CursorMode::Half)`.
    pub fn half(self) -> Self {
        self.mode(CursorMode::Half)
    }

    /// `.mode(CursorMode::Braille)`.
    pub fn braille(self) -> Self {
        self.mode(CursorMode::Braille)
    }

    /// `.mode(CursorMode::Underscore)`.
    pub fn underscore(self) -> Self {
        self.mode(CursorMode::Underscore)
    }

    /// `.mode(CursorMode::Bar)`.
    pub fn bar(self) -> Self {
        self.mode(CursorMode::Bar)
    }

    /// `.mode(CursorMode::Ascii)`.
    pub fn ascii(self) -> Self {
        self.mode(CursorMode::Ascii)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Cursor>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([BASE]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
