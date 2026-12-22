# Dialog

Status: stable.

## Usage

```rust
ui::dialog()
    .trigger(ui::button("Open settings"))
    .child(
        ui::dialog_content().child(
            ui::dialog_header()
                .child(ui::dialog_title().text("Settings"))
                .child(ui::dialog_description().text("Choose what the workspace keeps.")),
        )
        .child(ui::dialog_body().size(DialogBodySize::Sm).child(long_content))
        .child(ui::dialog_footer().child(ui::dialog_close().button(ui::button("Save")))),
    );
```

```tsx
<Dialog>
  <DialogTrigger label="Open settings" />
  <DialogContent>
    <DialogHeader><DialogTitle text="Settings" /></DialogHeader>
    <DialogBody size="sm" gutter accessibilityLabel="Settings">
      {longContent}
    </DialogBody>
    <DialogFooter><DialogClose button={<Button label="Save" size="sm" />} /></DialogFooter>
  </DialogContent>
</Dialog>
```

## Parts

`Dialog`, `DialogTrigger`, `DialogContent`, `DialogHeader`, `DialogTitle`,
`DialogDescription`, `DialogBody`, `DialogFooter`, `DialogClose`.

## Props and defaults

- `Dialog`: `open` (controlled), `defaultOpen=false`, `children` holding the
  trigger and content, and an optional `trigger` slot for custom trigger
  content; prefer a `DialogTrigger` child. The slot toggles the dialog and
  exposes expanded and has-popup state. Events: `onOpenChange({ open })`.
- `DialogTrigger`: `label`, `accessibilityLabel` (when the label is not
  enough), `disabled=false`, `children` (additional content after the label).
- `DialogContent`: `showCloseButton=true`.
- `DialogTitle` / `DialogDescription`: `text`, shown and registered with the
  modal as its name and description.
- `DialogBody`: `size="md"` (maximum `160 / 320 / 480` points for
  `sm / md / lg`), `gutter=true` (trailing padding so an overlay scrollbar
  does not cover text), `accessibilityLabel`, `children`.
- `DialogClose`: `button` slot holding the app's element that closes the
  dialog.

## Layout and bounded content

`DialogContent` is capped by the modal viewport (`max-h-full` inside the
centered padded modal layer), `min-h-0` and `overflow-hidden`. Header and
footer are `shrink-0`. `DialogBody` is content-sized (`flex-none`) rather
than a zero-basis flex child, so it grows naturally with its content up to
its semantic size cap; the inner native scroll view carries that maximum
height and scrolls beyond it. No application height classes are needed:
short bodies fit their content, long bodies stop at the cap, and the header
and footer remain visible.

## Accessibility

The modal keeps native focus containment, Escape dismissal and title/
description registration. `DialogBody` is a labelled native scroll region when
given a label; gutter padding applies to visual content only. Focus returns
through the underlying `nsh/base` modal behavior. The overlay closes the
dialog when pressed.

## TUI dialect

The terminal modal uses the same capped content box and Cell-based scroll
region. Scrollable bodies respond to the terminal key scheme; header and footer
remain visible. Because the terminal does not paint overlay scrollbars,
`gutter` is a harmless trailing padding; no pixel-only styling is required.
