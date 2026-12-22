import type { JSX } from "nsh";
import { View } from "nsh";

import { Frame } from "../lib/frame";
import type { FrameInk } from "../theme";

/** Partition props. */
export interface PartitionProps {
  /** Title in the top rule. */
  title?: string;
  /** Trailing label in the top rule. */
  meta?: string;
  /** Stroke ink. @default "quiet" */
  ink?: FrameInk;
  /** Title ink class. */
  titleInk?: string;
  /** Meta ink class. */
  metaInk?: string;
  /** Gap between content rows, in points. */
  gap?: number;
  /** Horizontal padding inside the edges, in points. */
  pad?: number;
  /** Classes on the outer view. */
  class?: string;
  /** Content. */
  children?: JSX.Element;
}

/** Character-framed container (a `Frame` inside a `View`). */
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
