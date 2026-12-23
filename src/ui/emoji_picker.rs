//! A terminal-framed emoji picker on `nsh/base`.

#[cfg(test)]
use nsh_core::element::Registry;
use nsh_core::element::{Component, Element, IntoElement, Scope, SharedString};

use crate::ui::base_component::base_component;

use crate::ui::foundation::style::sx;
pub use nsh_base::{
    EmojiAnnotation, EmojiEntry, EmojiGroup, EmojiGroupId, EmojiGroupLabels, EmojiPickerApi,
    EmojiPickerElement, EmojiPickerEvent, EmojiPickerProps, EmojiSkinTone, emoji_picker,
};

const ROOT: &str = sx![
    "flex h-[360px] w-full flex-col overflow-hidden border",
    line,
    popover_bg,
    mono,
    popover_ink
];

/// An emoji picker with a square terminal frame.
pub fn emoji_picker_view() -> EmojiPickerElement {
    nsh_base::emoji_picker().app_class(Some(SharedString::from(ROOT)))
}

pub(crate) mod native {
    use super::*;

    base_component!(
        EmojiPicker,
        nsh_base::EmojiPicker,
        EmojiPickerProps,
        EmojiPickerEvent,
        ROOT,
        "A searchable emoji picker with grouped recent emoji, skin tones, custom \
         cells and the keyboard and accessibility behavior of nsh/base.",
    );
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<native::EmojiPicker>();
}

#[cfg(test)]
mod tests {
    use nsh_core::element::Registry;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(super::ROOT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn the_native_export_keeps_the_upstream_name() {
        let mut registry = Registry::ui_set("nsh-glyph");
        super::register(&mut registry);
        assert!(
            registry
                .specs()
                .iter()
                .any(|spec| spec.export == "EmojiPicker")
        );
    }
}
