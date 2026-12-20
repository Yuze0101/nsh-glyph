import { signal } from "nsh";

import type { SnapshotComponent, Theme } from "./l1-matrix";

export const l1Component = signal<SnapshotComponent>("ref-chip");
export const l1State = signal("default");
export const l1Theme = signal<Theme>("light");

export function setL1Scenario(
  component: SnapshotComponent,
  state: string,
  theme: Theme,
) {
  l1Component.set(component);
  l1State.set(state);
  l1Theme.set(theme);
}
