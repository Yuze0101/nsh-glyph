# Textarea and Composer

Status: stable.

## Usage

```rust
let composer = component_ref::<Composer>();

ui::textarea()
    .default_value("Ship the change.")
    .submit_behavior(SubmitBehavior::Submit)
    .auto_correct(false)
    .on_change(|value| note.set(value.clone()))
    .on_submit(|value| send(value.clone()));

ui::composer()
    .component_ref(&composer)
    .value(draft.get())
    .running(running.get())
    .cancelling(cancelling.get())
    .mode(ComposerMode::Normal)
    .field_test_id("prompt")
    .hint("Enter sends / Shift+Enter adds a line")
    .trailing(ui::button("Retry").outline())
    .footer(text("CMD+N NEW · ENTER SEND"))
    .on_change(|value| draft.set(value.clone()))
    .on_submit(|value| send(value.clone()))
    .on_stop(|| cancel());

// Move focus back to the prompt from a command or shortcut:
if let Some(api) = composer.api::<ComposerApi>() {
    api.focus();
}
```

```tsx
<Textarea
  value={notes()}
  submitBehavior="submit"
  autoCorrect={false}
  onChange={(event) => notes.set(event.value)}
  onSubmit={(event) => submit(event.value)}
/>

<Composer
  ref={(node) => {
    composerRef = node;
  }}
  value={draft()}
  running={running()}
  cancelling={cancelling()}
  mode={mode()}
  fieldTestID="prompt"
  hint="Enter sends / Shift+Enter adds a line"
  trailing={
    <Button label="Retry" variant="outline" size="sm" onPress={retry} />
  }
  footer={
    <Text class="font-mono text-[11px] text-muted-foreground">
      CMD+N NEW · ENTER SEND
    </Text>
  }
  onChange={(event) => draft.set(event.value)}
  onSubmit={(event) => send(event.value)}
  onStop={cancel}
/>

<Button label="Focus prompt" onPress={() => composerRef?.focus()} />
```

## Parts

- `Textarea`: the native multiline field with glyph edges. `InputGroupTextarea`
  forwards the same props and events inside an `InputGroup`. `Textarea` also
  exposes a ref with `focus()`.
- `Composer`: a thin composition of an ASCII prompt (`>`), a native multiline
  field configured for submission, a toolbar with Send/Stop, a hint or error
  row, and optional `header`, `queue`, `toolbar`, `trailing` and `footer` slots.
  It does not reimplement editing, IME, selection or paste. Its ref exposes
  `focus()` to return keyboard focus to the prompt field. `fieldTestID`
  forwards a stable test identity to the inner native multiline field so a
  test can target it by `id:<fieldTestID>` instead of its accessibility label.

## Props and defaults

`Textarea` and `InputGroupTextarea` share:

- `value`, `defaultValue`, `placeholder`: optional text or controlled value;
  without `value`, `defaultValue` is the initial text.
- `disabled=false`, `readonly=false` (selectable but not editable, and
  `disabled` also implies read-only), `invalid=false`.
- `maxLength`: optional character limit.
- `autoFill="default"`, `autoCapitalize="sentences"`, `autoCorrect=true`,
  `keyboardType="default"`, `returnKeyType="default"`.
- `submitBehavior="newline"` by default for the multiline field;
  `"submit"` reports `Submit` and keeps focus, `"blurAndSubmit"` reports
  `Submit` and unfocuses, and `"newline"` inserts a line break (Shift+Return
  inserts a line break even when submitting).
- `pasteBehavior="insert"` or `"report"` (reports the paste without
  inserting).
- `autoFocus=false`, `selectTextOnFocus=false`, `caret=true` (hidden while
  disabled).
- `accessibilityLabel`, `accessibilityHint`.

`Composer`:

- `value`, `defaultValue`, `placeholder`.
- `prompt=">"`, `submitLabel="Send"`, `stopLabel="Stop"`.
- `hint`, `error`; `running=false`, `cancelling=false`, `disabled=false`,
  `invalid=false`.
- `accessibilityLabel` for the field.
- `mode="normal"` (default), `"shell"`, `"waiting"` or `"invalid"`;
  `ComposerMode` in Rust (`Normal`, `Shell`, `Waiting`, `Invalid`).
- `header`: optional slot above the field for mode tags or reference chips.
  The header row appears when `header` is provided or the effective mode is
  not `normal`; in that case it also carries the mode badge.
- `queue`: optional slot for queued follow-up content shown above the input
  row. The row is omitted when the slot is absent.
- `toolbar`: optional slot for a chip row below the input and above the
  actions row. The row is omitted when the slot is absent.
- `ghostSuggestion`: optional muted inline suggestion for an empty field in
  `normal` mode. It renders as a dashed inline overlay in the desktop field
  (the terminal shows a `Tab ↵ <suggestion>` row). Tab or Right accepts it into
  the editable value and focuses the field; it is hidden once the field is not
  empty, dismissed by Esc or blur, is shown again when the suggestion prop
  changes, and never auto-sends.
- `disabledReason`: optional muted note shown as `[i] <reason>` below the
  toolbar while `disabled` is true.
- `history`: earlier submitted prompts (strings, oldest to newest), used for
  shell completion and Up/Down history navigation.
- `historySearch=false`: enables Up/Down history navigation while the field
  is focused and `history` is non-empty. Up starts at the newest entry, saves
  the current draft, then steps older; Down steps forward and restores the
  saved draft past the newest. Each step emits `Change`; typing resets the
  position.
- `fieldTestID`: optional test identity forwarded to the inner native
  multiline field (`id:<fieldTestID>` in tests; `field_test_id` in Rust). It
  does not change the Composer's outer test identity.
- `trailing`: optional named slot for extra action controls (for example
  Retry or Cancel). It renders in the actions row before the built-in
  Send/Stop button; the app owns the controls' labels, disabled state and
  events.
- `footer`: optional named slot rendered as a separate full-width row below
  the toolbar (for example shortcut hints). It is omitted entirely when not
  provided.

`Composer` and `Textarea` refs expose `focus()`. In Rust this is
`ComposerApi::focus` / `TextareaApi::focus`; in TSX it is
`composerRef?.focus()` / `textareaRef?.focus()`. A disabled composer or
disabled textarea stays unfocused.

## Events

`Textarea` emits `Change`, `Submit`, `SelectionChange { start, end }` (in
UTF-16 code units), `Paste { text }`, `KeyPress { key }`, `Focus` and `Blur`.

`Composer` emits:

- `Change { value }`, `Submit { value }`, `Stop`.
- `ModeChange { mode }`: the effective mode changed, including automatic `!`
  shell entry and Esc exit.
- `Answer { value }`: the user submitted text in `waiting` mode; this is an
  answer to the host question, not a new task.
- `Complete { value }`: Tab was pressed in shell mode and no history entry
  matched.
- `Background { value }`: Ctrl+B was pressed in shell mode.

## States and keys

- Empty: placeholder shown; the Composer's Send action is disabled and Return
  does not emit `Submit` for whitespace-only text. In shell mode the default
  placeholder is `! command`; in waiting mode it is `Answer the question
  above...`.
- Focused: visible `focus-within` frame; the native caret and selection remain
  available.
- Disabled: editing and actions are blocked; the value stays legible; the
  optional `disabledReason` note is shown.
- Running: Composer shows Stop instead of Send and marks the group busy; the
  field remains editable so the next prompt can be written. When no custom
  `hint` is set, the status row shows `Running. Press Stop to cancel.`.
- Cancelling (`running` with `cancelling`): the field remains editable (unless
  `disabled` is set), the Stop action is disabled and does not emit `Stop`,
  and the status row shows `Cancelling. Stop is unavailable.` as a polite live
  region. Pressing Return does not emit `Submit` while running or cancelling.
  Clearing `cancelling` or setting `running=false` restores the normal action
  state.
- Error: destructive frame, `invalid` accessibility state and a plain-language
  error line. `error` takes precedence over the hint and running/cancelling
  text in the status row.
- Return with `submitBehavior="newline"` inserts a newline. With `"submit"` it
  emits `Submit` and keeps focus; Shift+Return inserts a newline. The TUI uses
  the same keys through `nsh/base`'s terminal input.

### Composer modes

- **Normal**: ordinary prompt (`prompt`, `>` by default), ghost suggestion
  available, Return submits.
- **Shell**: shows a `! SHELL` badge (a dot appears while running), the prompt
  becomes `!`, the field hint is `Shell mode`, and a hint row shows `Tab
  complete · Ctrl+B background · Esc exit`. Typing `!` at the start of an
  empty field in Normal mode removes the `!`, enters Shell mode and emits
  `ModeChange`. Tab completes from `history`: the newest entry that starts
  with the current value (but is not identical) replaces the draft and emits
  `Change`; with no match it emits `Complete`. Ctrl+B (without Cmd/Alt) emits
  `Background`. Esc exits to Normal and emits `ModeChange`. Return still
  submits.
- **Waiting**: shows a `[~] WAITING` badge and an accent left edge, the field
  hint is `Waiting for an answer`, a hint row shows `Enter submit ·
  Shift+Enter newline`, and Return emits `Answer` instead of `Submit`. The
  Send action stays disabled while waiting.
- **Invalid**: shows a `[!] INVALID` badge, marks the field invalid and uses
  the destructive frame. Setting the `invalid` prop has the same visual and
  accessibility result without changing the mode badge.

An automatic mode override from `!` entry or Esc exit layers over the `mode`
prop until the prop itself changes to a different mode.

## Accessibility

`Textarea` maps every text-input prop to `nsh/base`, including autofill,
autocorrection, submit behavior, paste, selection, keyboard events and focus.
The Composer is a group labelled `Message composer`; the field keeps its own
label, Send/Stop are named buttons, and running or invalid state is not
color-only. The field exposes mode-specific accessibility hints (`Shell mode`,
`Waiting for an answer`, `Invalid input`). Controls passed into `trailing`,
`header`, `queue`, `toolbar` or `footer` keep their own roles and names, so
the app must label them as it would standalone actions. Focusing through the
ref moves the native keyboard focus to the multiline field without changing
the group's state. `fieldTestID` adds a test identifier to the inner native
field without replacing its spoken label or the outer group's identity. The
group is busy while `running` or `cancelling`; the cancelling status is a
polite live region and Stop exposes its disabled state. The inner
`InputGroupTextarea` keeps the same roles and labels as a standalone field.

## TUI dialect

The terminal renders the native multiline input and its caret; selection,
paste, undo/redo, IME and shift-newline behavior stay on `nsh/base`. Mobile
keyboard hints (`keyboardType`, `returnKeyType`, `autoFill`) are inert in a
terminal, while `submitBehavior`, `autoCorrect` and every event keep their
meaning. The prompt, mode badges (`! SHELL`, `[~] WAITING`, `[!] INVALID`),
hint rows, slots, ghost suggestion row and disabled reason use Cells and
box-free ASCII chrome. `trailing` controls keep their native keyboard order
before Send/Stop; the `focus()` ref and the Return/Shift+Return key behavior
are identical to desktop. `cancelling` disables the terminal Stop action and
shows the same status line; `fieldTestID` names the native terminal input for
tests. Tab accepts a ghost suggestion and Up/Down navigate history in Cells as
on desktop.
