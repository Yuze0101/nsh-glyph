import { signal } from "nsh";

import type { SnapshotComponent, SnapshotState, Theme } from "./matrix";

export const scenarioComponent = signal<SnapshotComponent>("button");
export const scenarioState = signal<SnapshotState>("default");
export const scenarioTheme = signal<Theme>("light");

export function setScenario(
  component: SnapshotComponent,
  state: SnapshotState,
  theme: Theme,
) {
  scenarioComponent.set(component);
  scenarioState.set(state);
  scenarioTheme.set(theme);
}
