# Alert

Status: stable.

## Usage

```rust
ui::alert("Credential required")
    .tone(AlertTone::Warning)
    .child(ui::alert_description().description("Reconnect the provider."))
    .child(
        ui::alert_action()
            .accessibility_label("Credential actions")
            .child(ui::button("Reconnect")),
    );
```

```tsx
<Alert title="Credential required" tone="warning">
  <AlertDescription description="Reconnect the provider." />
  <AlertAction accessibilityLabel="Credential actions">
    <Button label="Reconnect" size="sm" />
  </AlertAction>
</Alert>
```

## Parts

`Alert`, `AlertTitle`, `AlertDescription`, `AlertAction`.

- `Alert` takes `title`, an optional `icon` slot drawn before the title,
  `tone` (`info` by default, `success`, `warning` or `danger`) and `children`.
- `AlertTitle` renders a plain title (`title`) plus optional `children`, with
  no tone prefix, for use beside other callout content.
- `AlertDescription` renders muted supporting text (`description`) plus
  optional `children`.
- `AlertAction` is the structured action strip inside the alert body: a
  top-hairline flex row that wraps controls, with an optional group label in
  `accessibilityLabel`.

## States and semantics

`tone` is `info` (default), `success`, `warning` or `danger`. Each tone sets
the left rule and title ink and prefixes the title line with an ASCII state
marker: `[i]` for info, `[OK]` for success, `[~]` for warning and `[!]` for
danger. Info uses foreground ink, success and warning use the accent ink, and
danger uses the destructive token. The state is carried by the title text and
prefix, not color alone. A tone change pulses the left rule through the
stepped ink ladder; reduced motion leaves it settled.

## TUI dialect

The alert renders the same bordered Cell panel with a leading rule, optional
`icon` slot, title prefix and description. `AlertAction` wraps buttons in the
same Cell row; activation comes from the platform's button behavior, so
credential prompts work without pointer input.

## Accessibility

The title, description and action strip are read in order. `AlertAction` is a
group named by its optional `accessibilityLabel`; its child buttons remain
named controls, and the label names their purpose. The ASCII tone marker is
visible text in the title row, while the title and description words carry
the meaning.
