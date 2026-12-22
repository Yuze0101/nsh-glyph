import type { JSX } from "nsh";
import { split, Text, View } from "nsh";
import { Input } from "nsh/base";

import { ink, type Tone } from "../theme";
import { ROW, type } from "../lib/sizes";

/** Field props: forwarded input props plus label, prompt, hint and tone. */
export interface FieldProps {
  /** Controlled input value. */
  value?: string;
  /** Initial input value. */
  defaultValue?: string;
  /** Label before the input. */
  label?: string;
  /** Mark before the label. */
  prompt?: string;
  /** Hint after the input. */
  hint?: string;
  /** Marks the field invalid and uses the danger ink. */
  invalid?: boolean;
  /** Read-only input. */
  readonly?: boolean;
  /** Disabled input. */
  disabled?: boolean;
  /** Input edit callback. */
  onChange?: (event: { value: string }) => void;
  /** Submit callback. */
  onSubmit?: (event: { text: string }) => void;
  /** Focus on mount. */
  autoFocus?: boolean;
  /** Keyboard type. */
  keyboardType?: "default" | "email-address" | "numeric" | "phone-pad" | "url";
  /** Return key label. */
  returnKeyType?: "done" | "go" | "next" | "search" | "send";
  /** Maximum length. */
  maxLength?: number;
  /** Text ink. */
  tone?: Tone;
  /** Classes on the outer row. */
  class?: string;
}

/** Wraps `nsh/base` `Input` with optional prompt, label and hint. */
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

/** Prompt mark before a `Field` on one row. */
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
