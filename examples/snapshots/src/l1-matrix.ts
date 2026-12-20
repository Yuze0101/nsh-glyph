import raw from "../l1/matrix.json";

export const components = Object.keys(raw.components) as SnapshotComponent[];

export type SnapshotComponent = keyof typeof raw.components;
export type Dialect = "tui" | "gui";
export type Theme = "light" | "dark" | "mono";

export const themes = raw.themes as Theme[];

type StateEntry = string | Partial<Record<Dialect, string>>;

export function statesFor(component: SnapshotComponent): string[] {
  return Object.keys(raw.components[component]);
}

export function notApplicable(
  component: SnapshotComponent,
  state: string,
  dialect: Dialect,
): string | null {
  const entry = (raw.components[component] as Record<string, StateEntry>)[state];
  if (entry === undefined) return "not in matrix";
  if (typeof entry === "string") return entry;
  return entry[dialect] ?? null;
}

export interface Capture {
  component: SnapshotComponent;
  state: string;
  dialect: Dialect;
  theme: Theme;
}

export function captures(dialect: Dialect): Capture[] {
  const result: Capture[] = [];
  for (const component of components) {
    for (const state of statesFor(component)) {
      if (notApplicable(component, state, dialect) !== null) continue;
      for (const theme of themes) {
        result.push({ component, state, dialect, theme });
      }
    }
  }
  return result;
}
