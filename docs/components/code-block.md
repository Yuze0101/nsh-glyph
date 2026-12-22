# CodeBlock

Status: stable.

## Usage

```rust
ui::code_block()
    .child(ui::code_block_header().child(ui::code_block_title().title("main.rs")))
    .child(
        ui::code_block_content()
            .code("fn main() {\n    run();\n}")
            .line_numbers(true)
            .language("rust"),
    )
```

```tsx
import { CodeBlockView as CodeBlock } from "nsh-glyph";

<CodeBlock>
  <CodeBlockHeader>
    <CodeBlockTitle title="main.rs" />
    <CodeBlockActions>
      <CodeBlockCopyButton value={source} accessibilityLabel="Copy main.rs" />
    </CodeBlockActions>
  </CodeBlockHeader>
  <CodeBlockContent code={source} lineNumbers language="rust" wrap={false} />
</CodeBlock>
```

## Parts

- `CodeBlockView` (aliased as `CodeBlock` in the example): the bordered block
  surface (`Group`), with `variant` (`default` or `destructive`) and `size`
  (`md` or `sm`). The Rust constructor is `ui::code_block()`.
- `CodeBlockHeader`, `CodeBlockTitle`, `CodeBlockActions`: the row above the
  code with a hairline bottom border, its filename (`title`, or `children`),
  and the buttons at its end.
- `CodeBlockCopyButton`: a copy control taking `value` to copy and an optional
  `accessibilityLabel` (defaults to `Copy`, or `Copied` during the receipt);
  its press copies `value`, holds a check icon with `[OK] COPIED`, then
  settles back to `COPY`, and emits `Press`.
- `CodeBlockContent`: the code. `code` may be one string (split at its
  newlines) or line-by-line content; `children` draw additional structure.
  `lineNumbers=false` numbers nothing; `startLine=1` is the first number.
  `language` enables syntax highlighting. `wrap=true` by default wraps long
  lines; `wrap=false` keeps one line per row. Unnumbered and editor-rendered
  content scrolls horizontally inside the block when wrapping is off.
- `CodeBlockLine`: one line for app-drawn code, with `variant` (`default`,
  `highlighted`, `added`, `removed`), optional `lineNumber` (numbered when the
  surrounding content is numbered) and `text`. Added lines show a `+` marker
  and removed lines a `-` marker.
- `CodeBlockFooter`: a row under the code, above a hairline.

## Language highlighting and wrap

`CodeBlockContent` chooses its renderer from `language`, `lineNumbers` and
`wrap`:

- **With `language` and `wrap=true` (default)**: a string `code` renders
  through the syntax-highlighted read-only text view on desktop and the shared
  `nsh/base` syntax palette in the terminal. `language` may be a name,
  extension or file name. Only a string `code` can be highlighted; app-drawn
  child lines keep the theme ink. When `lineNumbers` is also true and
  `startLine=1`, the content uses the read-only editor with a gutter, line
  numbers and `softWrap` following `wrap`; `startLine` other than 1 falls back
  to the plain numbered rows.
- **With `language` unset and `wrap=false`**: the content renders through the
  plain text view with horizontal scrolling rather than wrapping.
- **Otherwise** (no `language`, `wrap=true`): unnumbered content uses
  `CodeText`; numbered content draws fixed-width gutters with tab-expanded
  lines. Tabs expand to ordinary spaces at 4-column stops in every path.

Both dialects render the same text; the terminal uses the shared syntax
palette in Cells.

## Accessibility

The block is a `Group`; the content is a labelled group with selectable text.
The copy button is a named button that swaps its spoken label during the copy
receipt. Non-ASCII decoration is not the only signal for line state: added and
removed lines carry their `+`/`-` markers, and the title words name the file.
