# Trace

Status: stable.

## Usage

```tsx
<Trace>
  <TraceLine status="running">
    <TraceIcon>[ ]</TraceIcon>
    <TraceTitle title="Compiling the crate" />
    <TraceDescription>2.4s</TraceDescription>
  </TraceLine>
  <TraceCollapsible
    summary="Explored 4 files"
    count={4}
    duration="2.4s"
    status="done"
    defaultOpen={false}
  >
    <TraceCollapsibleContent>
      <Trace>
        <TraceLine status="done">
          <TraceIcon>›</TraceIcon>
          <TraceTitle title="Read composer.rs" />
        </TraceLine>
      </Trace>
    </TraceCollapsibleContent>
  </TraceCollapsible>
</Trace>
```

## Parts and props

- `Trace`: a column of lines (`children`).
- `TraceLine`: one step, with `status="done"` (default), `"running"`,
  `"pending"` or `"error"`, `pressable=false`, optional `accessibilityLabel`
  and `children`. When `pressable` is true it is a button and a press emits
  `onPress`; otherwise it is a group. Status sets the line ink: done and
  pending are muted, running uses foreground ink, error uses the destructive
  ink.
- `TraceIcon`: the icon slot; its `children` are drawn as text content inside
  a fixed square frame.
- `TraceTitle`: `title` plus optional `children`. While its line's status is
  `running` and motion is active, the title streams in at 3 characters per
  lattice tick and shows a blinking `█` cursor; under reduced motion or when
  the line is not running, the full title is shown without animation.
- `TraceDescription`: the quieter note after the title (`children`, such as a
  duration or count).
- `TraceCollapsible`: `open` (controlled), `defaultOpen=false`, optional
  `summary`, `count`, `duration`, `status="done"` and `children`. It emits
  `onOpenChange({ open })`. When `summary` is set, it draws a built-in group
  header above the children: a chevron (`▾`/`▸`), the summary, optional
  `<count> steps`, optional duration, and a status mark (`●` done, blinking
  `●`/`○` running, `◐` running under reduced motion, `[!]` error, `[~]`
  pending). A group with a summary and `status="error"` is forced open and its
  header ignores presses; its spoken label is `<summary>, failed[, N steps][,
  duration]`.
- `TraceCollapsibleTrigger`: `children`, `disabled=false`, optional
  `accessibilityLabel`. Draws the pressable row with a decorative chevron
  (`chevron-right`/`chevron-down` pixel icons on pixel surfaces, `▸`/`▾` in
  the terminal) over the summary row.
- `TraceCollapsibleContent`: `children` shown while the collapsible is open;
  a plain string child is drawn as muted text.

## Accessibility

A pressable `TraceLine` is announced as a button, and a plain line is a group
with its optional label. The group header of a `TraceCollapsible` is a button
that exposes its expanded state, a composed spoken summary including the
status word (`running`, `done`, `failed`, `pending`), count and duration; the
chevron and status mark are hidden from assistive technology. Under reduced
motion, the title stream and blink hold their complete resting frame.
