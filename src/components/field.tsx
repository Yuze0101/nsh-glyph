import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Input } from "nsh/base";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** A field's props: the input's own, plus the label and the prompt mark. */
export interface FieldProps {
  /** The `nsh/base` input's props pass straight through: `value`,
   * `placeholder`, `onChange`, `onSubmit`, the keyboard settings. */
  value?: string;
  /** The text at first, while `value` is not set. */
  defaultValue?: string;
  /** The word before the field, in the muted ink (`name`, `host`). */
  label?: string;
  /** A mark before the label: `>` for a prompt, `$` for a shell, `?` for a
   * question. */
  prompt?: string;
  /** The reading after the field, in the faint ink (`3 of 12`). */
  hint?: string;
  /** The field's state: a rejected field takes the danger ink and says so to
   * screen readers. */
  invalid?: boolean;
  /** No edits, and the input is dimmed by `nsh/base`. */
  readonly?: boolean;
  /** The input does not take the keyboard focus, and shows no caret. */
  disabled?: boolean;
  /** The text was edited. */
  onChange?: (event: { value: string }) => void;
  /** Return was pressed. */
  onSubmit?: (event: { text: string }) => void;
  /** Focused when it appears. */
  autoFocus?: boolean;
  /** The keyboard layout of the input. */
  keyboardType?: "default" | "email-address" | "numeric" | "phone-pad" | "url";
  /** The label of the return key. */
  returnKeyType?: "done" | "go" | "next" | "search" | "send";
  /** The most characters it takes. */
  maxLength?: number;
  /** The ink of the field's text; `default` is the foreground. */
  tone?: Tone;
  /** More classes on the row. */
  class?: string;
}

/**
 * A labelled text field on the character grid: a prompt mark, the field's
 * word, the input, and a hint at the end, `> name ▏▏▏ 3 of 12`. The editing,
 * the keyboard, autofill and the caret stay in `nsh/base`'s `Input`; this puts
 * the grid's marks around it and keeps the caret's cell in the field's ink.
 */
export function Field(props: FieldProps) {
  const [, rest] = split(props, [
    "label",
    "prompt",
    "hint",
    "invalid",
    "tone",
    "class",
    "value",
    "defaultValue",
    "onChange",
    "onSubmit",
    "autoFocus",
    "keyboardType",
    "returnKeyType",
    "maxLength",
    "readonly",
    "disabled",
  ]);
  const fieldInk = () => (props.invalid ? "text-destructive" : ink[props.tone ?? "default"]);
  return (
    <View class={props.class} style={{ flexDirection: "row", alignItems: "center" }}>
      <If when={props.prompt}>
        <Text class="font-mono text-brand" style={{ fontSize: type.body, lineHeight: ROW }}>
          {`${props.prompt ?? ""} `}
        </Text>
      </If>
      <If when={props.label}>
        <Text class="font-mono text-muted-foreground" style={{ fontSize: type.small, lineHeight: ROW }}>
          {`${props.label ?? ""} `}
        </Text>
      </If>
      <Input
        {...rest}
        value={props.value}
        defaultValue={props.defaultValue}
        onChange={props.onChange}
        onSubmit={props.onSubmit}
        autoFocus={props.autoFocus}
        keyboardType={props.keyboardType}
        returnKeyType={props.returnKeyType}
        maxLength={props.maxLength}
        readonly={props.readonly}
        disabled={props.disabled}
        autoCapitalize="none"
        autoCorrect={false}
        class={`font-mono ${fieldInk()} flex-1`}
        style={{
          fontSize: type.body,
          lineHeight: ROW,
          paddingHorizontal: 4,
          paddingVertical: 0,
          minHeight: ROW,
        }}
        accessibilityState={{ invalid: props.invalid }}
      />
      <If when={props.hint}>
        <Text class="font-mono text-faint" style={{ fontSize: type.micro, lineHeight: ROW }}>
          {` ${props.hint ?? ""}`}
        </Text>
      </If>
    </View>
  );
}

/** A prompt line: a caret and a field on one row, the shape a shell leaves. */
export function PromptLine(props: FieldProps & { children?: JSX.Element }) {
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <Text class="font-mono text-brand" style={{ fontSize: type.body, lineHeight: ROW }}>
        {`${props.prompt ?? ">"} `}
      </Text>
      <Field {...props} prompt={undefined} />
      {props.children}
    </View>
  );
}
