import type { JSX, StyleProp, ViewStyle } from "nsh";
import { Text, View } from "nsh";

import { frameInk, type FrameInk, repeat, strokes, type Strokes } from "../theme";
import { gap, ROW, type } from "./sizes";

/** A rule of strokes, long enough for any width; the row clips it. */
function ruleRun(current: Strokes): string {
  return repeat(current.horizontal, 320);
}

/** A column of strokes, long enough for any height; the box clips it. */
function sideRun(current: Strokes): string {
  return Array.from({ length: 512 }, () => current.vertical).join("\n");
}

/** One side of a frame: a column of strokes as tall as the rows beside it. */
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

/**
 * The top rule: a corner, the title, a run of strokes, the meta, a corner.
 * The run is one text that shrinks, so the box follows whatever width its
 * container gives it.
 */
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

/** The bottom rule: a corner, a run of strokes, a corner. */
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

/** The framed rows, with a stroke down each side. */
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

/** Everything a frame is drawn from. */
export interface FrameProps {
  /** The label in the top rule. */
  title?: string;
  /** A short trailing label in the top rule (a count, a state). */
  meta?: string;
  /** The ink of the strokes. */
  ink?: FrameInk;
  /** The ink of the title. */
  titleInk?: string;
  /** The ink of the meta. */
  metaInk?: string;
  /** The gap between the framed rows, in points. */
  gap?: number;
  /** The padding inside each side stroke, in points. */
  pad?: number;
  /** More style on the outer box. */
  style?: StyleProp<ViewStyle>;
  /** The framed content. */
  children?: JSX.Element;
}

/**
 * A box drawn from characters: a top rule carrying its title, a stroke down
 * each side, a bottom rule. The content sets the height and the sides follow
 * it, so the frame fits the rows it is given at any width.
 */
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

/** A text line of the interface: one row, monospace, in the given ink. */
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
