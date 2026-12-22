import type { JSX, StyleProp, ViewStyle } from "nsh";
import { Text, View } from "nsh";

import { frameInk, type FrameInk, repeat, strokes, type Strokes } from "../theme";
import { gap, ROW, type } from "./sizes";

/** Horizontal strokes; clipped by the row. */
function ruleRun(current: Strokes): string {
  return repeat(current.horizontal, 320);
}

/** Vertical strokes; clipped by the box. */
function sideRun(current: Strokes): string {
  return Array.from({ length: 512 }, () => current.vertical).join("\n");
}

/** One vertical edge of a frame. */
export function FrameEdge(props: { side: "start" | "end"; ink?: FrameInk; strokes: Strokes }) {
  return (
    <View
      style={{
        position: "absolute",
        top: 0,
        bottom: 0,
        width: 8,
        overflow: "hidden",
        ...(props.side === "start" ? { start: 0 } : { end: 0 }),
      }}
    >
      <Text
        class={`font-mono ${frameInk[props.ink ?? "quiet"]}`}
        style={{ fontSize: type.body, lineHeight: ROW, numberOfLines: 0, textOverflow: "clip" }}
      >
        {sideRun(props.strokes)}
      </Text>
    </View>
  );
}

/** Top rule: corner, optional title, horizontal run, optional meta, corner. */
export function FrameTop(props: {
  title?: string;
  meta?: string;
  ink?: FrameInk;
  titleInk?: string;
  metaInk?: string;
  strokes: Strokes;
}) {
  const current = () => props.strokes;
  return (
    <View style={{ flexDirection: "row", alignItems: "center" }}>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {`${current().topLeft}${current().horizontal} `}
      </Text>
      <If when={props.title}>
        <Text
          class={`font-mono ${props.titleInk ?? "text-foreground"}`}
          style={{ fontSize: type.small, lineHeight: ROW }}
        >
          {props.title ?? ""}
        </Text>
        <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
          {" "}
        </Text>
      </If>
      <Text
        class={`font-mono ${frameInk[props.ink ?? "quiet"]}`}
        style={{
          fontSize: type.body,
          lineHeight: ROW,
          flexGrow: 1,
          flexShrink: 1,
          minWidth: 0,
          numberOfLines: 1,
          textOverflow: "clip",
        }}
      >
        {ruleRun(current())}
      </Text>
      <If when={props.meta}>
        <Text class={`font-mono ${props.metaInk ?? "text-faint"}`} style={{ fontSize: type.micro, lineHeight: ROW }}>
          {` ${props.meta ?? ""} `}
        </Text>
        <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
          {current().horizontal}
        </Text>
      </If>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {current().topRight}
      </Text>
    </View>
  );
}

/** Bottom rule: corner, horizontal run, corner. */
export function FrameBottom(props: { ink?: FrameInk; strokes: Strokes }) {
  return (
    <View style={{ flexDirection: "row" }}>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {props.strokes.bottomLeft}
      </Text>
      <Text
        class={`font-mono ${frameInk[props.ink ?? "quiet"]}`}
        style={{
          fontSize: type.body,
          lineHeight: ROW,
          flexGrow: 1,
          flexShrink: 1,
          minWidth: 0,
          numberOfLines: 1,
          textOverflow: "clip",
        }}
      >
        {ruleRun(props.strokes)}
      </Text>
      <Text class={`font-mono ${frameInk[props.ink ?? "quiet"]}`} style={{ fontSize: type.body, lineHeight: ROW }}>
        {props.strokes.bottomRight}
      </Text>
    </View>
  );
}

/** Content area with a vertical edge on each side. */
export function FrameBody(props: {
  ink?: FrameInk;
  strokes: Strokes;
  gap?: number;
  pad?: number;
  children?: JSX.Element;
  style?: StyleProp<ViewStyle>;
}) {
  return (
    <View
      style={[
        {
          position: "relative",
          paddingStart: props.pad ?? 8,
          paddingEnd: props.pad ?? 8,
          paddingVertical: gap.hair,
          gap: props.gap ?? gap.hair,
        },
        props.style ?? null,
      ]}
    >
      <FrameEdge side="start" ink={props.ink} strokes={props.strokes} />
      <FrameEdge side="end" ink={props.ink} strokes={props.strokes} />
      {props.children}
    </View>
  );
}

/** Frame props. */
export interface FrameProps {
  /** Title in the top rule. */
  title?: string;
  /** Trailing label in the top rule. */
  meta?: string;
  /** Stroke ink. */
  ink?: FrameInk;
  /** Title ink class. */
  titleInk?: string;
  /** Meta ink class. */
  metaInk?: string;
  /** Gap between content rows, in points. */
  gap?: number;
  /** Horizontal padding inside the edges, in points. */
  pad?: number;
  /** Style on the outer view. */
  style?: StyleProp<ViewStyle>;
  /** Content. */
  children?: JSX.Element;
}

/** Character frame: top rule, side edges, bottom rule. */
export function Frame(props: FrameProps) {
  const current = () => strokes();
  return (
    <View style={props.style}>
      <FrameTop
        title={props.title}
        meta={props.meta}
        ink={props.ink}
        titleInk={props.titleInk}
        metaInk={props.metaInk}
        strokes={current()}
      />
      <FrameBody ink={props.ink} strokes={current()} gap={props.gap} pad={props.pad}>
        {props.children}
      </FrameBody>
      <FrameBottom ink={props.ink} strokes={current()} />
    </View>
  );
}

/** Single-line monospace text. */
export function Line(props: {
  children?: JSX.Element;
  ink?: string;
  size?: number;
  height?: number;
  grow?: boolean;
}) {
  return (
    <Text
      class={`font-mono ${props.ink ?? "text-foreground"}`}
      style={{
        fontSize: props.size ?? type.body,
        lineHeight: props.height ?? ROW,
        ...(props.grow
          ? { flexGrow: 1, flexShrink: 1, minWidth: 0, numberOfLines: 1, textOverflow: "clip" }
          : {}),
      }}
    >
      {props.children}
    </Text>
  );
}

export { frameInk };
