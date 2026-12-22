import type { JSX } from "nsh";
import { View } from "nsh";

import { Frame } from "../lib/frame";
import type { FrameInk } from "../theme";

/** A partition's props: the frame, plus whether it is drawn in the foreground ink. */
export interface PartitionProps {
  /** The label in the top rule. Without one the rule runs bare. */
  title?: string;
  /** A short trailing label in the top rule: a count, a state, a key. */
  meta?: string;
  /** Which ink the strokes take: `quiet` for a hairline (the default), `strong` for
   * an outer silhouette, `accent` for the one box on a page that matters. */
  ink?: FrameInk;
  /** The title's ink, over the frame's. */
  titleInk?: string;
  /** The meta's ink, over the frame's. */
  metaInk?: string;
  /** The gap between the framed rows, in points. */
  gap?: number;
  /** The padding inside each side stroke, in points. */
  pad?: number;
  /** Extra classes on the outer box. */
  class?: string;
  /** The framed content. */
  children?: JSX.Element;
}

/**
 * The library's container: a rectangle drawn from characters, its title set
 * into the top rule as a terminal draws a window. Everything that groups
 * related lines goes in one, and a partition inside a partition takes a
 * quieter ink, so nesting reads as one hierarchy at any width.
 *
 * In a terminal the frame is the only box there is; on the desktops and the
 * web the same characters are drawn in the same monospace grid.
 */
export function Partition(props: PartitionProps) {
  return (
    <View class={props.class}>
      <Frame
        title={props.title}
        meta={props.meta}
        ink={props.ink}
        titleInk={props.titleInk}
        metaInk={props.metaInk}
        gap={props.gap}
        pad={props.pad}
      >
        {props.children}
      </Frame>
    </View>
  );
}
