//! A titled block of code or output, with a copy button and optional line numbers.

use nsh_core::prelude::*;

use super::code_text::{code_text, expand_tabs};
use crate::ui::foundation::motion::{BLINK_TICKS, Receipt, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

use crate::cn::cn;

const ROOT: &str = "flex min-w-0 flex-col overflow-hidden rounded-none border border-border \
    bg-card font-mono text-card-foreground";
const ROOT_DESTRUCTIVE: &str = "border-destructive";
const HEADER: &str = "flex flex-row items-center justify-between gap-2 border-b border-border \
    bg-background px-3 py-2";
const TITLE: &str = "min-w-0 truncate font-mono text-[13px] font-bold text-foreground";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-1";
use nsh_base::editor::EditorClasses;
use nsh_base::text_view::{
    Block as BaseBlock, CodeBlock as BaseCodeBlock, Document, TextViewClasses,
};

const CONTENT: &str = "min-w-0 flex-col overflow-hidden p-3";
const HIGHLIGHT_BLOCK: &str = "w-full min-w-0 rounded-none border-0 bg-transparent p-0";
const HIGHLIGHT_CODE: &str = "p-0 font-mono text-[13px] leading-relaxed text-foreground";
const HIGHLIGHT_SCROLL: &str = "w-full min-w-0";
const EDITOR_FLAT: &str = "w-full min-w-0";
const EDITOR_GUTTER: &str = "bg-transparent pl-2 pr-1";
const EDITOR_CONTENT: &str = "bg-transparent pl-1 pr-2";
const EDITOR_LINE_NUMBER: &str = "font-mono text-[11px] text-muted-foreground";
const CONTENT_SM: &str = "p-2";
const CODE: &str = "font-mono text-[13px] leading-relaxed text-foreground";
const CODE_SM: &str = "text-[13px]";
const LINE: &str = "flex w-full flex-row items-baseline gap-3";
const LINE_HIGHLIGHTED: &str = "bg-muted";
const LINE_ADDED: &str = "bg-accent text-accent-foreground";
const LINE_REMOVED: &str = "text-muted-foreground";
const GUTTER: &str = "w-8 shrink-0 select-none text-right font-mono text-[11px] \
    tabular-nums text-muted-foreground";
const MARKER: &str = "w-4 shrink-0 select-none font-mono text-[11px] font-bold";
const TEXT: &str = "min-w-0 flex-1 font-mono text-[13px] leading-relaxed";
const FOOTER: &str = "flex flex-row items-center gap-2 border-t border-border bg-background \
    px-3 py-2 font-mono text-[11px] text-muted-foreground";
const COPY_BUTTON: &str = "inline-flex h-7 items-center justify-center gap-1 px-2 \
    font-mono text-[11px] font-bold \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const COPY_REST: &str = "border border-border bg-card text-foreground \
    hover:border-foreground hover:bg-secondary hover:text-foreground active:translate-y-px";
const COPY_COPIED: &str = "bg-primary text-primary-foreground";

/// The variant of a [`CodeBlock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockVariant {
    /// The inset well.
    #[default]
    Default,
    /// The danger tone's, for errors and failed output.
    Destructive,
}

/// The size of a [`CodeBlock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockSize {
    /// Tight padding and smaller code, for a tool's output.
    Sm,
    /// The block's own.
    #[default]
    Md,
}

impl CodeBlockSize {
    fn content(self) -> &'static str {
        match self {
            CodeBlockSize::Sm => CONTENT_SM,
            CodeBlockSize::Md => CONTENT,
        }
    }

    fn code(self) -> &'static str {
        match self {
            CodeBlockSize::Sm => CODE_SM,
            CodeBlockSize::Md => CODE,
        }
    }
}

/// The variant of a single [`CodeBlockLine`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockLineVariant {
    /// A plain line.
    #[default]
    Default,
    /// A line called out.
    Highlighted,
    /// An added line, marked with `+`.
    Added,
    /// A removed line, marked with `-`.
    Removed,
}

impl CodeBlockLineVariant {
    fn classes(self) -> &'static str {
        match self {
            CodeBlockLineVariant::Default => "",
            CodeBlockLineVariant::Highlighted => LINE_HIGHLIGHTED,
            CodeBlockLineVariant::Added => LINE_ADDED,
            CodeBlockLineVariant::Removed => LINE_REMOVED,
        }
    }

    fn marker(self) -> &'static str {
        match self {
            CodeBlockLineVariant::Added => "+",
            CodeBlockLineVariant::Removed => "-",
            _ => "",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct CodeBlockContext {
    size: CodeBlockSize,
}

#[derive(Clone, Copy, Debug)]
struct CodeBlockLinesContext {
    numbered: bool,
}

/// Props for [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// The visual treatment.
    #[prop(default)]
    pub variant: Prop<CodeBlockVariant>,
    /// The block's density.
    #[prop(default)]
    pub size: Prop<CodeBlockSize>,
    /// The variant nesting context supplied by the parent, when it has one.
    pub children: Prop<Children>,
}

/// Props for a [`CodeBlockHeader`] or a [`CodeBlockFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockPartProps {
    /// The row's content.
    pub children: Prop<Children>,
}

/// Props for [`CodeBlockTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockTitleProps {
    /// The title.
    pub title: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Props for [`CodeBlockContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockContentProps {
    /// The code, line by line, or as one string split at its newlines.
    pub code: Prop<Option<SharedString>>,
    /// Numbers each line.
    #[prop(default)]
    pub line_numbers: Prop<bool>,
    /// The first line's number, with `line_numbers`.
    #[prop(default = 1)]
    pub start_line: Prop<u32>,
    /// A language to highlight the code in (the syntax is only shown when
    /// it is set, and only a string `code` can be highlighted).
    pub language: Prop<Option<SharedString>>,
    /// Long lines wrap instead of scrolling horizontally (default true).
    #[prop(default = true)]
    pub wrap: Prop<bool>,
    /// Rows drawn by the app; used when `code` is not set.
    pub children: Prop<Children>,
}

/// Props for [`CodeBlockLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockLineProps {
    /// The line's state.
    #[prop(default)]
    pub variant: Prop<CodeBlockLineVariant>,
    /// The line's number; the block numbers it when it can.
    pub line_number: Prop<Option<u32>>,
    /// The line's text.
    pub text: Prop<Option<SharedString>>,
    /// Additional content.
    pub children: Prop<Children>,
}

/// Props for [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockCopyButtonProps {
    /// The text copied on press.
    pub value: Prop<SharedString>,
    /// The accessible name.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockCopyButtonEvent {
    /// It was pressed, and the copy attempted.
    Press,
}

/// The block surface with a header, content and optional footer.
#[component]
pub fn CodeBlockView(props: CodeBlockProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_context(CodeBlockContext {
        size: props.size.get_untracked(),
    });
    view()
        .role(AccessibilityRole::Group)
        .app_class(move || {
            Some(cn([
                ROOT,
                if props.variant.get() == CodeBlockVariant::Destructive {
                    ROOT_DESTRUCTIVE
                } else {
                    ""
                },
            ]))
        })
        .child(props.children)
}

/// A row above the code.
#[component]
pub fn CodeBlockHeader(props: CodeBlockPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(HEADER)))
        .child(props.children)
}

/// The title in the header.
#[component]
pub fn CodeBlockTitle(props: CodeBlockTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let title = props.title;
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            title.get().map(|value| text(value).into_element())
        }))
        .child(props.children)
}

/// The buttons at the header's end.
#[component]
pub fn CodeBlockActions(props: CodeBlockPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(ACTIONS)))
        .child(props.children)
}

/// A copy button that names the code it copies.
#[component]
pub fn CodeBlockCopyButton(
    props: CodeBlockCopyButtonProps,
    cx: Scope<CodeBlockCopyButtonEvent>,
) -> impl IntoElement {
    let value = props.value;
    let receipt = Receipt::new();
    view()
        .role(AccessibilityRole::Button)
        .label(move || {
            props.accessibility_label.get().unwrap_or_else(|| {
                SharedString::from(if receipt.lit() { "Copied" } else { "Copy" })
            })
        })
        .cursor_pointer()
        .app_class(move || {
            Some(cn([
                COPY_BUTTON,
                if receipt.lit() {
                    COPY_COPIED
                } else {
                    COPY_REST
                },
            ]))
        })
        .on_press(move |_: &()| {
            let answer = nsh_core::element::set_clipboard_text(value.get_untracked().to_string());
            drop(answer);
            receipt.hold(motion_active(true), BLINK_TICKS);
            cx.emit(CodeBlockCopyButtonEvent::Press);
        })
        .child(dynamic(move || {
            Some(pixel_icon_inline(
                if receipt.lit() { "check" } else { "copy" },
                PixelIconSize::Xs,
                PixelIconTone::Inherit,
            ))
        }))
        .child(text(
            move || {
                if receipt.lit() { "[OK] COPIED" } else { "COPY" }
            },
        ))
}

/// The selectable code, numbered as asked.
#[component]
pub fn CodeBlockContent(props: CodeBlockContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let block = use_context::<CodeBlockContext>().unwrap_or(CodeBlockContext {
        size: CodeBlockSize::Md,
    });
    let code = props.code;
    let numbered = props.line_numbers.get_untracked();
    let start_line = props.start_line.get_untracked();
    let language = props.language;
    let wrap = props.wrap;
    let content_class = move || Some(cn([block.size.content()]));
    let has_language = language.get_untracked().is_some();
    let wraps = wrap.get_untracked();
    if numbered {
        if has_language && start_line == 1 {
            let editor = nsh_base::editor()
                .app_class(Some(SharedString::from(EDITOR_FLAT)))
                .value(move || code.get())
                .language(move || language.get())
                .read_only(true)
                .line_numbers(true)
                .soft_wrap(move || wrap.get())
                .folding(false)
                .auto_close(false)
                .auto_indent(false)
                .active_line(false)
                .indent_guides(false)
                .highlighting(true)
                .min_rows(move || {
                    code.get()
                        .map(|code| lines_of(code.as_ref()).len().max(1) as u32)
                })
                .classes(editor_classes());
            return view()
                .app_class(content_class)
                .role(AccessibilityRole::Group)
                .child(editor)
                .child(props.children)
                .into_element();
        }
        provide_context(CodeBlockLinesContext { numbered: true });
        return view()
            .app_class(content_class)
            .child(dynamic(move || {
                code.get()
                    .map(|code| numbered_lines(code.as_ref(), block.size, start_line))
            }))
            .child(props.children)
            .into_element();
    }
    if has_language || !wraps {
        let text_view = super::text_view::text_view()
            .document(move || {
                let code = code.get()?;
                let mut block = BaseCodeBlock::new(
                    language.get().map(|language| language.to_string()),
                    expand_tabs(code.as_ref(), 4),
                );
                block.wrap = wrap.get();
                Some(Document::new(vec![BaseBlock::CodeBlock(block)]))
            })
            .classes(highlighted_classes())
            .selectable(true)
            .code_block_language_label(false)
            .code_block_scrollbar(true);
        return view()
            .app_class(content_class)
            .role(AccessibilityRole::Group)
            .child(text_view)
            .child(props.children)
            .into_element();
    }
    view()
        .app_class(content_class)
        .role(AccessibilityRole::Group)
        .child(dynamic(move || {
            code.get().map(|code| {
                code_text()
                    .text(Some(code))
                    .app_class(move || Some(cn([TEXT, block.size.code()])))
                    .into_element()
            })
        }))
        .child(props.children)
        .into_element()
}

fn highlighted_classes() -> TextViewClasses {
    TextViewClasses {
        code_block: Some(SharedString::from(HIGHLIGHT_BLOCK)),
        code_block_code: Some(SharedString::from(HIGHLIGHT_CODE)),
        code_block_scroll: Some(SharedString::from(HIGHLIGHT_SCROLL)),
        ..Default::default()
    }
}

fn editor_classes() -> EditorClasses {
    let mut classes = EditorClasses::default();
    classes.gutter = Some(SharedString::from(EDITOR_GUTTER));
    classes.content = Some(SharedString::from(EDITOR_CONTENT));
    classes.line_number = Some(SharedString::from(EDITOR_LINE_NUMBER));
    classes
}

/// The numbered lines, with their gutter.
fn numbered_lines(code: &str, size: CodeBlockSize, start_line: u32) -> AnyElement {
    let lines = lines_of(code);
    let digits = format!("{}", start_line as usize + lines.len().saturating_sub(1))
        .len()
        .max(2);
    view()
        .flex_col()
        .app_class(Some(SharedString::from("p-2")))
        .children(lines.iter().enumerate().map(|(index, line)| {
            let number = start_line as usize + index;
            view()
                .app_class(Some(SharedString::from(LINE)))
                .child(
                    text(format!("{:digits$}", number, digits = digits))
                        .app_class(Some(SharedString::from(GUTTER))),
                )
                .child(
                    text(SharedString::from(expand_tabs(line, 4)))
                        .app_class(Some(cn([TEXT, size.code()]))),
                )
                .into_element()
        }))
        .into_element()
}

/// One line of code, for the lines the app draws itself.
#[component]
pub fn CodeBlockLine(props: CodeBlockLineProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let block = use_context::<CodeBlockContext>().unwrap_or(CodeBlockContext {
        size: CodeBlockSize::Md,
    });
    let lines = use_context::<CodeBlockLinesContext>();
    let variant = props.variant.get_untracked();
    let marker = variant.marker();
    let line_number = props.line_number;
    let label = props.text;
    view()
        .app_class(move || {
            Some(cn([
                LINE,
                if props.variant.get() == CodeBlockLineVariant::Default {
                    ""
                } else {
                    props.variant.get().classes()
                },
            ]))
        })
        .child(dynamic(move || {
            let numbered = lines.map(|context| context.numbered).unwrap_or(false);
            let number = line_number
                .get()
                .map(|number| format!("{number}"))
                .unwrap_or_default();
            numbered.then_some(
                text(number)
                    .app_class(Some(SharedString::from(GUTTER)))
                    .into_element(),
            )
        }))
        .child(text(SharedString::from(marker)).app_class(Some(SharedString::from(MARKER))))
        .child(dynamic(move || {
            label.get().map(|value| {
                text(SharedString::from(expand_tabs(value.as_ref(), 4)))
                    .app_class(Some(SharedString::from(block.size.code())))
                    .into_element()
            })
        }))
        .child(props.children)
}

/// A row below the code, under a hairline.
#[component]
pub fn CodeBlockFooter(props: CodeBlockPartProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(FOOTER)))
        .child(props.children)
}

fn lines_of(code: &str) -> Vec<String> {
    let mut lines: Vec<String> = code.split('\n').map(str::to_owned).collect();
    if lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    lines
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<CodeBlockView>();
    registry.register::<CodeBlockHeader>();
    registry.register::<CodeBlockTitle>();
    registry.register::<CodeBlockActions>();
    registry.register::<CodeBlockCopyButton>();
    registry.register::<CodeBlockContent>();
    registry.register::<CodeBlockLine>();
    registry.register::<CodeBlockFooter>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            ROOT_DESTRUCTIVE,
            HIGHLIGHT_BLOCK,
            HIGHLIGHT_CODE,
            HIGHLIGHT_SCROLL,
            EDITOR_FLAT,
            EDITOR_GUTTER,
            EDITOR_CONTENT,
            EDITOR_LINE_NUMBER,
            HEADER,
            TITLE,
            ACTIONS,
            CONTENT,
            CONTENT_SM,
            CODE,
            CODE_SM,
            LINE,
            LINE_HIGHLIGHTED,
            LINE_ADDED,
            LINE_REMOVED,
            GUTTER,
            MARKER,
            TEXT,
            FOOTER,
            COPY_BUTTON,
            COPY_REST,
            COPY_COPIED,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn a_trailing_newline_does_not_add_a_line() {
        assert_eq!(lines_of("a\nb\n"), vec!["a", "b"]);
        assert_eq!(lines_of("a\nb"), vec!["a", "b"]);
        assert_eq!(lines_of(""), Vec::<String>::new());
    }
}
