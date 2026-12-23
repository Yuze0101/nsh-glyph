//! Whitespace-preserving, selectable code and output text.

use crate::ui::foundation::style::sx;
use nsh_core::prelude::*;

const CODE_TEXT: &str = sx!["min-w-0 w-full", mono, body, "leading-relaxed", ink];

/// Props for [`CodeText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeTextProps {
    /// The code or output text.
    pub text: Prop<Option<SharedString>>,
    /// Whether the text can be selected and copied.
    #[prop(default = true)]
    pub selectable: Prop<bool>,
    /// Whether long lines wrap; off keeps one line per row.
    #[prop(default = true)]
    pub wrap: Prop<bool>,
    /// Maximum visible lines; 0 shows every line.
    #[prop(default)]
    pub max_lines: Prop<u32>,
    /// Columns between tab stops.
    #[prop(default = 4)]
    pub tab_size: Prop<u32>,
    /// Spoken label for the text region.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Expands tabs to ordinary spaces at fixed column stops.
///
/// Terminal hosts draw a tab as a control character (often zero cells), so
/// expanding it before layout keeps command and source indentation aligned in
/// both dialects. Spaces are never collapsed.
pub(crate) fn expand_tabs(text: &str, tab_size: u32) -> String {
    let stop = tab_size.max(1) as usize;
    let mut output = String::with_capacity(text.len());
    let mut column = 0;
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '\n' => {
                output.push('\n');
                column = 0;
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                output.push('\n');
                column = 0;
            }
            '\t' => {
                let spaces = stop - column % stop;
                output.extend(std::iter::repeat_n(' ', spaces));
                column += spaces;
            }
            _ => {
                output.push(character);
                column += 1;
            }
        }
    }
    output
}

/// Selectable code or command output with stable leading whitespace.
#[component]
pub fn CodeText(props: CodeTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let text_value = props.text;
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .selectable(move || props.selectable.get())
        .app_class(Some(SharedString::from(CODE_TEXT)))
        .child(dynamic(move || {
            let value = text_value.get()?;
            let expanded = SharedString::from(expand_tabs(value.as_ref(), props.tab_size.get()));
            let mut node = text(expanded);
            if !props.wrap.get() {
                node = node.whitespace_nowrap();
            }
            if props.max_lines.get() > 0 {
                let lines = props.max_lines;
                node = node.number_of_lines(move || lines.get());
            }
            Some(node.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<CodeText>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(super::CODE_TEXT);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn tabs_expand_to_columns_without_collapsing_spaces() {
        assert_eq!(expand_tabs("    run();", 4), "    run();");
        assert_eq!(expand_tabs("\trun();", 4), "    run();");
        assert_eq!(expand_tabs("  \tif ok", 4), "    if ok");
        assert_eq!(expand_tabs("a\n\tb", 4), "a\n    b");
        assert_eq!(expand_tabs("x\r\ny", 4), "x\ny");
        assert_eq!(expand_tabs("x\ry", 4), "x\ny");
    }
}
