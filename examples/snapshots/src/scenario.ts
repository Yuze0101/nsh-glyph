import { signal } from "nsh";

import type { SnapshotComponent, SnapshotState } from "./matrix";

export const scenarioComponent = signal<SnapshotComponent>("button");
export const scenarioState = signal<SnapshotState>("default");

export function setScenario(
  component: SnapshotComponent,
  state: SnapshotState,
) {
  scenarioComponent.set(component);
  scenarioState.set(state);
}
