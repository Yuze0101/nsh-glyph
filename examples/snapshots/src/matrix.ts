import raw from "../l0/matrix.json";

export const components = Object.keys(raw.components) as SnapshotComponent[];

export const states = [
  "default",
  "hover",
  "focus",
  "disabled",
  "selected",
  "invalid",
] as const;

export type SnapshotComponent =
  | "button"
  | "input"
  | "checkbox"
  | "select"
  | "dialog"
  | "tabs"
  | "table"
  | "toast";
export type SnapshotState = (typeof states)[number];
export type Dialect = "tui" | "gui";
export type Theme = "light" | "dark" | "mono";

export const themes = raw.themes as Theme[];

type StateEntry = string | Partial<Record<Dialect, string>>;

function dialectReason(entry: StateEntry, dialect: Dialect): string | null {
  if (typeof entry === "string") return entry;
  return entry[dialect] ?? null;
}

export function notApplicable(
  component: SnapshotComponent,
  state: SnapshotState,
  dialect: Dialect,
): string | null {
  const entry = raw.components[component][state] as StateEntry;
  return dialectReason(entry, dialect);
}

export interface Capture {
  component: SnapshotComponent;
  state: SnapshotState;
  dialect: Dialect;
  theme: Theme;
}

export function captures(dialect: Dialect): Capture[] {
  const result: Capture[] = [];
  for (const component of components) {
    for (const state of states) {
      if (notApplicable(component, state, dialect) !== null) continue;
      for (const theme of themes) {
        result.push({ component, state, dialect, theme });
      }
    }
  }
  return result;
}
