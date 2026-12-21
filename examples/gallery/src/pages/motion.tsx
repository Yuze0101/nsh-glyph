import { cleanup, platform, reduceMotion, signal, Text, View, windowSize } from "nsh";
import { Badge, Button, DotDigits } from "nsh-glyph";
import { Card, CodeLabel, Muted, Panel, Section } from "../ui";

// Dot-field motion.
//
// The atom of this library is the cell, so nothing here slides, scales or
// fades: state propagates through cells on one lattice clock. Every lab is
// the same function with a different origin, speed and ladder:
//
//   delay(cell) = distance(cell, origin) / speed
//   state(cell) = ladder(t - delay)
//
// Reduced motion settles every lab on its resting frame and starts no timer.

/** One lattice step. Cells change on this clock; nothing changes between ticks. */
const TICK = 45;
/** How long a receipt is held before it is cut away. */
const BLINK = 530;
/** Terminal cells are 8x16pt by default; motion labs draw one glyph per cell. */
const CELL_W = 8;
const CELL_H = 16;

/** Cell fills, from quiet to loud. */
const OFF = "bg-border";
const COOL = "bg-muted-foreground";
const LIT = "bg-foreground";
const HOT = "bg-primary";

const isTerminal = () => platform.idiom === "terminal";

/** Ink and glyph for one lattice state in the terminal dialect. */
const CELL_SHADE: Record<string, string> = {
  [HOT]: "█",
  [LIT]: "▓",
  [COOL]: "▒",
  [OFF]: "·",
};

function cellInk(fill: string): string {
  if (fill === HOT) return "text-primary";
  if (fill === LIT) return "text-foreground";
  if (fill === COOL) return "text-muted-foreground";
  return "text-muted-foreground";
}

function cellShade(fill: string): string {
  return CELL_SHADE[fill] ?? "·";
}

/** Renders a row of lattice cells as a single line of terminal glyphs. */
function shadeRow(fills: string[]) {
  const runs: { ink: string; glyph: string; length: number }[] = [];
  for (const fill of fills) {
    const ink = cellInk(fill);
    const glyph = cellShade(fill);
    const last = runs[runs.length - 1];
    if (last && last.ink === ink && last.glyph === glyph) last.length += 1;
    else runs.push({ ink, glyph, length: 1 });
  }
  return (
    <Text class="font-mono text-xs leading-none tracking-normal">
      {runs.map((run) => (
        <Text class={run.ink}>{run.glyph.repeat(run.length)}</Text>
      ))}
    </Text>
  );
}

function shadeBlock(
  fills: string[][],
  extraClass?: string,
) {
  return (
    <View class={`flex-col ${extraClass ?? ""}`} accessibilityElementsHidden>
      {fills.map((row) => shadeRow(row))}
    </View>
  );
}

type InkCell = { ch: string; ink: string };

function inkRow(cells: InkCell[]) {
  const runs: { ink: string; text: string }[] = [];
  for (const cell of cells) {
    const last = runs[runs.length - 1];
    if (last && last.ink === cell.ink) last.text += cell.ch;
    else runs.push({ ink: cell.ink, text: cell.ch });
  }
  return (
    <Text class="font-mono text-xs leading-none tracking-normal">
      {runs.map((run) => (
        <Text class={run.ink}>{run.text}</Text>
      ))}
    </Text>
  );
}

function borderGlyph(fill: string, horizontal: boolean, corner?: string): string {
  if (corner) return corner;
  if (fill === HOT) return horizontal ? "═" : "┃";
  if (fill === LIT) return horizontal ? "─" : "│";
  if (fill === COOL) return horizontal ? "╌" : "╎";
  if (fill === "bg-destructive") return horizontal ? "═" : "║";
  return horizontal ? "┄" : "┊";
}

function edgeInk(fill: string): string {
  if (fill === HOT) return "text-primary";
  if (fill === LIT) return "text-foreground";
  if (fill === COOL) return "text-muted-foreground";
  if (fill === "bg-destructive") return "text-destructive";
  return "text-muted-foreground";
}

/** A terminal border ring, one glyph per Cell, with an optional centered label. */
function edgeRows(classAt: (index: number) => string, center?: string, centerInk = "text-foreground") {
  const rows: InkCell[][] = [];
  const top: InkCell[] = [];
  for (let col = 0; col < EDGE_TOP; col += 1) {
    const fill = classAt(col);
    const corner = col === 0 ? "┌" : col === EDGE_TOP - 1 ? "┐" : undefined;
    top.push({ ch: borderGlyph(fill, true, corner), ink: edgeInk(fill) });
  }
  rows.push(top);
  const innerWidth = EDGE_TOP - 2;
  for (let row = 0; row < EDGE_SIDE; row += 1) {
    const leftFill = classAt(2 * EDGE_TOP + EDGE_SIDE + (EDGE_SIDE - 1 - row));
    const rightFill = classAt(EDGE_TOP + row);
    const cells: InkCell[] = [
      { ch: borderGlyph(leftFill, false), ink: edgeInk(leftFill) },
    ];
    const label = row === 1 && center ? center : "";
    const pad = Math.max(0, Math.floor((innerWidth - label.length) / 2));
    for (let col = 0; col < innerWidth; col += 1) {
      const at = col - pad;
      const ch = label && at >= 0 && at < label.length ? label[at] : " ";
      cells.push({ ch, ink: ch === " " ? "text-foreground" : centerInk });
    }
    cells.push({ ch: borderGlyph(rightFill, false), ink: edgeInk(rightFill) });
    rows.push(cells);
  }
  const bottom: InkCell[] = [];
  for (let col = 0; col < EDGE_TOP; col += 1) {
    const fill = classAt(2 * EDGE_TOP + EDGE_SIDE + (EDGE_TOP - 1 - col));
    const corner = col === 0 ? "└" : col === EDGE_TOP - 1 ? "┘" : undefined;
    bottom.push({ ch: borderGlyph(fill, true, corner), ink: edgeInk(fill) });
  }
  rows.push(bottom);
  return rows;
}

/** Two-column pair on wide terminals, stacked at 80 columns. */
function pairClass() {
  return isTerminal() ? "flex-col gap-3 xl:flex-row xl:gap-4" : "flex-row flex-wrap gap-4";
}

type Timer = ReturnType<typeof setInterval>;
type Wave = { x: number; y: number; t0: number; speed: number; life: number };

function stop(timer: Timer | null): null {
  if (timer) clearInterval(timer);
  return null;
}

/** Steps `advance` once per tick until it reports `true`, which stops the clock. */
function stepper(advance: () => boolean, interval = TICK): Timer {
  const timer = setInterval(() => {
    if (advance()) clearInterval(timer);
  }, interval);
  return timer;
}

function clamp(value: number, low: number, high: number): number {
  return Math.max(low, Math.min(high, value));
}

/** The release ladder of a cell that changed `age` ticks ago: front, ink, shade, rest. */
function afterglow(age: number): string {
  if (age < 0) return OFF;
  if (age === 0) return HOT;
  if (age <= 2) return LIT;
  if (age <= 4) return COOL;
  return OFF;
}

/** The age of the freshest wave that has reached a cell, or 99 when none has. */
function waveAge(waves: Wave[], tick: number, x: number, y: number): number {
  let age = 99;
  for (const wave of waves) {
    const distance = Math.max(Math.abs(x - wave.x), Math.abs(y - wave.y));
    const candidate = tick - wave.t0 - Math.floor(distance / wave.speed);
    if (candidate >= 0 && candidate < age) age = candidate;
  }
  return age;
}

// ── Manifesto ──────────────────────────────────────────────────────────────

const LAWS: [string, string, string][] = [
  [
    "01",
    "Boxes never move",
    "Only cells change state: no slides, no scales, no reflow. A thumb may step through two detents and a dragged surface follows the pointer; nothing else travels.",
  ],
  [
    "02",
    "Instant on, delayed off",
    "Every change lands on the tick it is asked for, then cools for five ticks: accent, ink, shade, rest. Fast attack and a short tail are what make a machine feel alive.",
  ],
  [
    "03",
    "The accent is the wavefront",
    "There is one accent, so it marks only what is happening now: the front of a wave, the column being written, the cell that just changed. A settled surface never wears it.",
  ],
  [
    "04",
    "Speed is measured in cells per tick",
    "Timing comes from geometry, not from a duration. Frequent feedback ends inside 200 ms, page-level change inside 400 ms; only boot and terminal surfaces take longer.",
  ],
  [
    "05",
    "No opacity, only density",
    "The web fades; this library dithers. Scrims, placeholders and reveals are dot patterns at a quarter, a half, three quarters or full.",
  ],
];

function Manifesto() {
  const terminal = isTerminal();
  return (
    <Card class={terminal ? "gap-2 p-2" : "gap-4"}>
      <View class="flex-row flex-wrap items-center justify-between gap-2">
        <CodeLabel>Dot-field motion / one function</CodeLabel>
        <View class="max-w-full min-w-0 flex-row flex-wrap items-center gap-2">
          <Badge label={`${TICK} ms / tick`} variant="accent" />
          <Badge label="0 ticks / attack" variant="outline" />
          <Badge label="5 ticks / release" variant="outline" />
          <Badge
            label={reduceMotion() ? "Reduced motion: on" : "Reduced motion: off"}
            variant="outline"
          />
        </View>
      </View>
      <View class="gap-1 border border-border bg-secondary px-3 py-2">
        <Text class="font-mono text-xs text-foreground">
          delay(cell) = distance(cell, origin) / speed
        </Text>
        <Text class="font-mono text-xs text-muted-foreground">
          state(cell) = ladder(t − delay)
        </Text>
      </View>
      <Muted>
        Every lab below is that one function with a different origin, speed and ladder. Press
        things: each lab answers within the tick and settles on its own.
      </Muted>
      {LAWS.map(([index, title, body]) => (
        <View class={`flex-row items-start border-t border-border ${terminal ? "gap-2 pt-2" : "gap-3 pt-3"}`}>
          <Text class="font-mono text-[11px] font-bold text-primary">{index}</Text>
          <View class="min-w-0 flex-1 gap-1">
            <Text class="font-mono text-xs font-bold text-foreground">{title}</Text>
            <Muted>{body}</Muted>
          </View>
        </View>
      ))}
    </Card>
  );
}

// ── 01 Pond ────────────────────────────────────────────────────────────────

const POND_COLS = 24;
const POND_WIDE = 40;
const POND_ROWS = 9;
const POND_PITCH = 12;
const POND_RAMP = 5;

function Pond() {
  const terminal = isTerminal();
  const tick = signal(0);
  const speed = signal(2);
  const waves = signal<Wave[]>([]);
  const mark = signal<{ x: number; y: number } | null>(
    terminal
      ? { x: Math.floor(POND_COLS / 2), y: Math.floor(POND_ROWS / 2) }
      : null,
  );
  const cols = () => (windowSize().width >= 900 ? POND_WIDE : POND_COLS);
  let timer: Timer | null = null;

  const drop = (x: number, y: number, delay = 0) => {
    if (reduceMotion()) {
      mark.set({ x, y });
      return;
    }
    const life = Math.ceil(Math.max(cols(), POND_ROWS) / speed()) + 1 + POND_RAMP;
    waves.set([...waves(), { x, y, t0: tick() + delay, speed: speed(), life }]);
    if (timer) return;
    timer = stepper(() => {
      tick.update((value) => value + 1);
      const now = tick();
      const alive = waves().filter((wave) => now - wave.t0 < wave.life);
      waves.set(alive);
      if (alive.length > 0) return false;
      timer = null;
      return true;
    });
  };

  const rain = () => {
    for (let index = 0; index < 3; index += 1) {
      drop(Math.floor(Math.random() * cols()), Math.floor(Math.random() * POND_ROWS), index * 6);
    }
  };

  const boot = reduceMotion() ? null : setTimeout(rain, 0);
  cleanup(() => {
    timer = stop(timer);
    if (boot) clearTimeout(boot);
  });

  const cellClass = (x: number, y: number) => {
    if (reduceMotion() || (terminal && waves().length === 0)) {
      const origin = mark();
      if (!origin) return OFF;
      const distance = Math.max(Math.abs(x - origin.x), Math.abs(y - origin.y));
      return distance === 0 ? HOT : distance === 1 ? LIT : OFF;
    }
    return afterglow(waveAge(waves(), tick(), x, y));
  };

  return (
    <Panel title="Pond">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-start justify-center border border-border bg-background p-2"
              : "items-center justify-center border border-border bg-background p-4"
          }
        >
          <View
            class={terminal ? "flex-col" : "flex-col gap-[2px]"}
            role="button"
            accessibilityLabel="Dot field: press a cell to drop a wave"
            onPress={(event) => {
              if (event.clickCount === 0) {
                drop(Math.floor(cols() / 2), Math.floor(POND_ROWS / 2));
                return;
              }
              if (terminal) {
                drop(
                  clamp(Math.floor(event.position.x / CELL_W), 0, cols() - 1),
                  clamp(Math.floor(event.position.y / CELL_H), 0, POND_ROWS - 1),
                );
              } else {
                drop(
                  clamp(Math.floor(event.position.x / POND_PITCH), 0, cols() - 1),
                  clamp(Math.floor(event.position.y / POND_PITCH), 0, POND_ROWS - 1),
                );
              }
            }}
          >
            {terminal
              ? shadeBlock(
                  Array.from({ length: POND_ROWS }, (_, y) =>
                    Array.from({ length: cols() }, (_, x) => cellClass(x, y)),
                  ),
                )
              : Array.from({ length: POND_ROWS }, (_, y) => (
                  <View class="flex-row gap-[2px]">
                    {Array.from({ length: cols() }, (_, x) => (
                      <View class={`size-[10px] ${cellClass(x, y)}`} />
                    ))}
                  </View>
                ))}
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Chebyshev distance · ${speed()} cell${speed() > 1 ? "s" : ""} per tick · front, ink, shade, rest`}
          </Text>
          <View class="max-w-full min-w-0 flex-row flex-wrap items-center gap-1">
            {[1, 2, 4].map((value) => (
              <Button
                label={`${value} cell/tick`}
                size={terminal ? "xs" : "sm"}
                variant={speed() === value ? "default" : "outline"}
                onPress={() => speed.set(value)}
              />
            ))}
            <Button label="Rain" size={terminal ? "xs" : "sm"} variant="outline" onPress={rain} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 02 Afterglow ───────────────────────────────────────────────────────────

const LEDGER_NAMES = ["plan", "search", "edit", "test", "ship"];
const LEDGER_COLUMNS = ["STATE", "TOKENS", "LATENCY"];
const LEDGER_SEED = [
  ["OK", "1,204", "0.8s"],
  ["OK", "3,912", "1.4s"],
  ["RUN", "2,480", "2.1s"],
  ["—", "0", "0.0s"],
  ["—", "0", "0.0s"],
];
const LEDGER_STATES = ["OK", "RUN", "ERR", "—"];
const LEDGER_RAMP = 6;

type LedgerCell = { v: string; t: number };

/** A value cell `age` ticks after it changed: hot, inverse, shaded, then plain again. */
function ledgerClass(age: number): string {
  if (age < 0 || age >= LEDGER_RAMP) return "bg-transparent text-foreground";
  if (age <= 1) return "bg-primary text-primary-foreground";
  if (age <= 3) return "bg-foreground text-background";
  return "bg-muted text-foreground";
}

function Afterglow() {
  const terminal = isTerminal();
  const tick = signal(0);
  const rows = signal<LedgerCell[][]>(
    LEDGER_SEED.map((row) => row.map((v) => ({ v, t: -99 }))),
  );
  const scan = signal(-1);
  const lastWrite = signal(-99);
  let timer: Timer | null = null;

  const write = (row: number, column: number, value: string) => {
    const stamp = reduceMotion() ? -99 : tick();
    lastWrite.set(stamp);
    rows.set(
      rows().map((cells, index) =>
        index === row
          ? cells.map((cell, position) => (position === column ? { v: value, t: stamp } : cell))
          : cells,
      ),
    );
  };

  const nextValue = (column: number) => {
    if (column === 0) return LEDGER_STATES[Math.floor(Math.random() * LEDGER_STATES.length)];
    if (column === 1) return Math.floor(200 + Math.random() * 9800).toLocaleString("en-US");
    return `${(0.2 + Math.random() * 9.7).toFixed(1)}s`;
  };

  const mutateRow = (row: number, count: number) => {
    const columns = [0, 1, 2].sort(() => Math.random() - 0.5).slice(0, count);
    for (const column of columns) write(row, column, nextValue(column));
  };

  const run = () => {
    if (timer) return;
    timer = stepper(() => {
      tick.update((value) => value + 1);
      const now = tick();
      if (scan() >= 0 && now % 2 === 0) {
        const row = scan();
        if (row < rows().length) mutateRow(row, Math.random() < 0.7 ? 1 : 2);
        scan.set(row + 1 >= rows().length ? -1 : row + 1);
      }
      if (scan() < 0 && now - lastWrite() > LEDGER_RAMP) {
        timer = null;
        return true;
      }
      return false;
    });
  };

  const mutate = () => {
    const picks = new Set<number>();
    while (picks.size < 4) picks.add(Math.floor(Math.random() * 15));
    for (const pick of picks) write(Math.floor(pick / 3), pick % 3, nextValue(pick % 3));
    if (!reduceMotion()) run();
  };

  const pass = () => {
    if (reduceMotion()) {
      for (let row = 0; row < rows().length; row += 1) mutateRow(row, 1);
      return;
    }
    scan.set(0);
    run();
  };

  const boot = reduceMotion() ? null : setTimeout(pass, 120);
  cleanup(() => {
    timer = stop(timer);
    if (boot) clearTimeout(boot);
  });

  return (
    <Panel title="Afterglow">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class="border border-border bg-background">
          <View class={`${terminal ? "h-6 px-2" : "h-7 px-3"} flex-row items-center border-b border-border`}>
            <Text class="w-20 font-mono text-[11px] font-bold text-muted-foreground">STEP</Text>
            {LEDGER_COLUMNS.map((column) => (
              <Text class="w-16 font-mono text-[11px] font-bold text-muted-foreground">
                {column}
              </Text>
            ))}
          </View>
          {rows().map((cells, row) => (
            <View
              class={`${terminal ? "h-6 px-2" : "h-8 px-3"} flex-row items-center border-b border-border ${
                scan() === row ? "bg-secondary" : ""
              }`}
            >
              <Text
                class={`w-20 font-mono text-xs ${
                  scan() === row ? "text-primary" : "text-foreground"
                }`}
              >
                {`${scan() === row ? "▸" : " "} ${LEDGER_NAMES[row]}`}
              </Text>
              {cells.map((cell) => (
                <View class="w-16">
                  <View
                    class={`${terminal ? "h-4 w-14" : "h-5 w-14"} items-center justify-center ${ledgerClass(tick() - cell.t)}`}
                  >
                    <Text class="font-mono text-xs tabular-nums">{cell.v}</Text>
                  </View>
                </View>
              ))}
            </View>
          ))}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <View class={terminal ? "flex-row flex-wrap items-center gap-2" : "min-w-[220px] flex-1 flex-row flex-wrap items-center gap-3"}>
            {(
              [
                ["bg-transparent", "rest"],
                ["bg-muted", "shade"],
                ["bg-foreground", "ink"],
                ["bg-primary", "hot"],
              ] as const
            ).map(([fill, label]) => (
              <View class="flex-row items-center gap-1.5">
                <View class={`h-4 w-6 border border-border ${fill}`} />
                <Text class="font-mono text-[11px] text-muted-foreground">{label}</Text>
              </View>
            ))}
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`0 → ${LEDGER_RAMP} ticks`}
            </Text>
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            <Button label="Mutate" size={terminal ? "xs" : "sm"} variant="outline" onPress={mutate} />
            <Button label="Agent pass" size={terminal ? "xs" : "sm"} onPress={pass} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 03 Bloom ───────────────────────────────────────────────────────────────

const NONE = [0, 0, 0, 0, 0, 0, 0, 0, 0];
const SEED = [0, 0, 0, 0, 1, 0, 0, 0, 0];
const CROSS = [0, 1, 0, 1, 1, 1, 0, 1, 0];
const FULL = [1, 1, 1, 1, 1, 1, 1, 1, 1];
const BLOOM_TABS = ["Signal", "Matrix", "Output"];
const TAB_CELLS = 6;

type Tone = "hot" | "ink";

/** Encodes a 3x3 dot mask into two Braille cells for the terminal. */
function braille3x3(pattern: number[]): string {
  let left = 0;
  let right = 0;
  for (let y = 0; y < 3; y += 1) {
    if (pattern[y * 3]) left |= 1 << y;
    if (pattern[y * 3 + 1]) left |= 1 << (y + 3);
    if (pattern[y * 3 + 2]) right |= 1 << y;
  }
  return `${String.fromCodePoint(0x2800 | left)}${String.fromCodePoint(0x2800 | right)}`;
}

/** A 3x3 pixel well. Plain function on purpose: the caller owns the reactive reads. */
function well(pattern: number[], tone: Tone, px: string, gap: string) {
  const on = tone === "hot" ? HOT : LIT;
  if (isTerminal()) {
    return (
      <Text
        class={`font-mono text-xs leading-none tracking-normal ${
          tone === "hot" ? "text-primary" : "text-foreground"
        }`}
        accessibilityElementsHidden
      >
        {braille3x3(pattern)}
      </Text>
    );
  }
  return (
    <View class={`flex-col ${gap}`}>
      {[0, 1, 2].map((y) => (
        <View class={`flex-row ${gap}`}>
          {[0, 1, 2].map((x) => (
            <View class={`${px} ${pattern[y * 3 + x] ? on : OFF}`} />
          ))}
        </View>
      ))}
    </View>
  );
}

/** The frames of a bloom, drawn small, as a static legend. */
function bloomStrip(frames: [number[], Tone, string][]) {
  const terminal = isTerminal();
  return (
    <View class={terminal ? "flex-row flex-wrap items-end gap-2" : "flex-row items-end gap-3"}>
      {frames.map(([pattern, tone, caption]) => (
        <View class="items-center gap-1">
          {well(pattern, tone, "size-[5px]", "gap-[2px]")}
          <Text class="font-mono text-[11px] text-muted-foreground">{caption}</Text>
        </View>
      ))}
    </View>
  );
}

/** The thumb of a switch at four positions, drawn small, as a static legend. */
function thumbStrip(frames: [number, Tone, string][]) {
  const terminal = isTerminal();
  return (
    <View class={terminal ? "flex-row flex-wrap items-end gap-2" : "flex-row flex-wrap items-end gap-3"}>
      {frames.map(([position, tone, caption]) => (
        <View class="items-center gap-1">
          {terminal ? (
            shadeRow(
              Array.from({ length: 7 }, (_, index) =>
                index >= position && index < position + 3
                  ? tone === "hot"
                    ? HOT
                    : LIT
                  : OFF,
              ),
            )
          ) : (
            <View class="flex-row gap-[1px]">
              {Array.from({ length: 7 }, (_, index) => (
                <View
                  class={`size-[3px] ${
                    index >= position && index < position + 3
                      ? tone === "hot"
                        ? HOT
                        : LIT
                      : OFF
                  }`}
                />
              ))}
            </View>
          )}
          <Text class="font-mono text-[11px] text-muted-foreground">{caption}</Text>
        </View>
      ))}
    </View>
  );
}

function Bloom() {
  const terminal = isTerminal();
  const checked = signal(false);
  const checkPhase = signal(99);
  const radio = signal(0);
  const radioPhase = signal(99);
  const on = signal(false);
  const switchPhase = signal(99);
  const tab = signal(0);
  const prevTab = signal(0);
  const tabPhase = signal(99);
  let checkTimer: Timer | null = null;
  let radioTimer: Timer | null = null;
  let switchTimer: Timer | null = null;
  let tabTimer: Timer | null = null;

  cleanup(() => {
    checkTimer = stop(checkTimer);
    radioTimer = stop(radioTimer);
    switchTimer = stop(switchTimer);
    tabTimer = stop(tabTimer);
  });

  const toggleCheck = () => {
    checked.set(!checked());
    checkTimer = stop(checkTimer);
    if (reduceMotion()) {
      checkPhase.set(99);
      return;
    }
    checkPhase.set(0);
    checkTimer = stepper(() => {
      checkPhase.update((value) => value + 1);
      return checkPhase() >= 2;
    });
  };

  const pickRadio = (index: number) => {
    if (index === radio()) return;
    radio.set(index);
    radioTimer = stop(radioTimer);
    if (reduceMotion()) {
      radioPhase.set(99);
      return;
    }
    radioPhase.set(0);
    radioTimer = stepper(() => {
      radioPhase.update((value) => value + 1);
      return radioPhase() >= 1;
    });
  };

  const toggleSwitch = () => {
    on.set(!on());
    switchTimer = stop(switchTimer);
    if (reduceMotion()) {
      switchPhase.set(99);
      return;
    }
    switchPhase.set(0);
    switchTimer = stepper(() => {
      switchPhase.update((value) => value + 1);
      return switchPhase() >= 2;
    });
  };

  const pickTab = (index: number) => {
    if (index === tab()) return;
    prevTab.set(tab());
    tab.set(index);
    tabTimer = stop(tabTimer);
    if (reduceMotion()) {
      prevTab.set(index);
      tabPhase.set(99);
      return;
    }
    tabPhase.set(0);
    tabTimer = stepper(() => {
      tabPhase.update((value) => value + 1);
      return tabPhase() >= 3;
    });
  };

  const checkPattern = () => {
    const phase = checkPhase();
    if (phase === 0) return checked() ? SEED : CROSS;
    if (phase === 1) return checked() ? CROSS : SEED;
    return checked() ? FULL : NONE;
  };

  const radioPattern = (index: number) => {
    if (index !== radio()) return NONE;
    return radioPhase() === 0 ? SEED : CROSS;
  };

  const switchPosition = () => {
    const phase = switchPhase();
    if (phase >= 2) return on() ? 4 : 0;
    if (on()) return phase === 0 ? 1 : 2;
    return phase === 0 ? 2 : phase === 1 ? 1 : 0;
  };

  const tabCell = (index: number, cell: number) => {
    const phase = tabPhase();
    if (index === tab()) {
      const drawn = phase >= 3 ? TAB_CELLS : (phase + 1) * 2;
      if (cell >= drawn) return OFF;
      return phase < 3 && cell >= drawn - 2 ? HOT : LIT;
    }
    if (index === prevTab() && phase < 2) return COOL;
    return OFF;
  };

  return (
    <Panel title="Bloom">
      <View class={terminal ? "grid grid-cols-1 gap-2 xl:grid-cols-2" : "flex-row flex-wrap gap-3"}>
        <View class={terminal ? "gap-2 border border-border bg-background p-2" : "min-w-[200px] flex-1 gap-3 border border-border bg-background p-3"}>
          <View
            class="flex-row items-center gap-2.5"
            role="checkbox"
            accessibilityLabel="Verify build"
            accessibilityState={{ checked: checked() }}
            onPress={toggleCheck}
          >
            <View class={terminal ? "items-center justify-center border border-border bg-card px-1" : "size-7 items-center justify-center border border-border bg-card"}>
              {well(checkPattern(), checkPhase() < 2 ? "hot" : "ink", "size-[5px]", "gap-[2px]")}
            </View>
            <Text class="font-mono text-xs text-foreground">Verify build</Text>
          </View>
          {bloomStrip([
            [NONE, "ink", "t0"],
            [SEED, "hot", "t1"],
            [CROSS, "hot", "t2"],
            [FULL, "ink", "t3"],
          ])}
        </View>

        <View class={terminal ? "gap-2 border border-border bg-background p-2" : "min-w-[200px] flex-1 gap-3 border border-border bg-background p-3"}>
          <View class="gap-2">
            {["Auto", "Manual"].map((label, index) => (
              <View
                class="flex-row items-center gap-2.5"
                role="radio"
                accessibilityLabel={`${label} mode`}
                accessibilityState={{ checked: radio() === index }}
                onPress={() => pickRadio(index)}
              >
                <View class={terminal ? "items-center justify-center border border-border bg-card px-1" : "size-7 items-center justify-center border border-border bg-card"}>
                  {well(
                    radioPattern(index),
                    radio() === index && radioPhase() === 0 ? "hot" : "ink",
                    "size-[5px]",
                    "gap-[2px]",
                  )}
                </View>
                <Text class="font-mono text-xs text-foreground">{label}</Text>
              </View>
            ))}
          </View>
          {bloomStrip([
            [NONE, "ink", "t0"],
            [SEED, "hot", "t1"],
            [CROSS, "ink", "t2"],
          ])}
        </View>

        <View class={terminal ? "gap-2 border border-border bg-background p-2" : "min-w-[200px] flex-1 gap-3 border border-border bg-background p-3"}>
          <View
            class="flex-row items-center gap-2.5"
            role="switch"
            accessibilityLabel="Live telemetry"
            accessibilityState={{ checked: on() }}
            onPress={toggleSwitch}
          >
            {terminal ? (
              <View class="flex-row items-center border border-border bg-card px-1">
                {shadeRow(
                  Array.from({ length: 7 }, (_, index) => {
                    const position = switchPosition();
                    const thumb = index >= position && index < position + 3;
                    return thumb ? (switchPhase() < 2 ? HOT : LIT) : OFF;
                  }),
                )}
              </View>
            ) : (
              <View class="h-7 flex-row items-center gap-[2px] border border-border bg-card px-1.5">
                {Array.from({ length: 7 }, (_, index) => {
                  const position = switchPosition();
                  const thumb = index >= position && index < position + 3;
                  return (
                    <View
                      class={`size-[5px] ${thumb ? (switchPhase() < 2 ? HOT : LIT) : OFF}`}
                    />
                  );
                })}
              </View>
            )}
            <Text class="font-mono text-xs text-foreground">Live telemetry</Text>
          </View>
          {thumbStrip([
            [0, "ink", "t0"],
            [1, "hot", "t1"],
            [2, "hot", "t2"],
            [4, "ink", "t3"],
          ])}
          <Text class="font-mono text-[11px] text-muted-foreground">
            A thumb is three lit cells: it steps through two detents.
          </Text>
        </View>

        <View class={terminal ? "gap-2 border border-border bg-background p-2" : "min-w-[200px] flex-1 gap-3 border border-border bg-background p-3"}>
          <View class="flex-row gap-2">
            {BLOOM_TABS.map((label, index) => (
              <View
                class="flex-1 gap-1.5"
                role="tab"
                accessibilityLabel={`${label} tab`}
                accessibilityState={{ selected: tab() === index }}
                onPress={() => pickTab(index)}
              >
                <Text
                  class={`font-mono text-[11px] font-bold ${
                    tab() === index ? "text-foreground" : "text-muted-foreground"
                  }`}
                >
                  {`${tab() === index ? "▸" : " "} ${label}`}
                </Text>
                <View class="flex-row gap-[2px]">
                  {Array.from({ length: TAB_CELLS }, (_, cell) => (
                    <View class={`${terminal ? "h-1" : "h-[5px]"} flex-1 ${tabCell(index, cell)}`} />
                  ))}
                </View>
              </View>
            ))}
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">
            The new rule inks left to right, two cells per tick; the old one lingers as shade.
          </Text>
        </View>
      </View>
    </Panel>
  );
}

// ── 04 Ripple ──────────────────────────────────────────────────────────────

const KEY_COLS = 25;
const KEY_ROWS = 9;
const KEY_PITCH = 12;
const KEY_SPEED = 3;
const KEY_GLYPHS: Record<string, number[]> = {
  R: [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
  U: [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
  N: [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
  D: [0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100],
  O: [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
  E: [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
};

function wordCells(word: string): Set<string> {
  const offset = Math.floor((KEY_COLS - (word.length * 6 - 1)) / 2);
  const cells = new Set<string>();
  Array.from(word).forEach((char, index) => {
    (KEY_GLYPHS[char] ?? []).forEach((bits, y) => {
      for (let x = 0; x < 5; x += 1) {
        if ((bits >> (4 - x)) & 1) cells.add(`${offset + index * 6 + x},${y + 1}`);
      }
    });
  });
  return cells;
}

const KEY_WORDS: Record<string, Set<string>> = { RUN: wordCells("RUN"), DONE: wordCells("DONE") };

function RippleKey() {
  const terminal = isTerminal();
  const tick = signal(0);
  const waves = signal<Wave[]>([]);
  const word = signal("RUN");
  let timer: Timer | null = null;
  let revert: ReturnType<typeof setTimeout> | null = null;

  const press = (x: number, y: number) => {
    if (reduceMotion()) return;
    if (revert) clearTimeout(revert);
    revert = null;
    word.set("RUN");
    const life = Math.ceil(Math.max(KEY_COLS, KEY_ROWS) / KEY_SPEED) + 1 + 5;
    waves.set([...waves(), { x, y, t0: tick(), speed: KEY_SPEED, life }]);
    if (timer) return;
    timer = stepper(() => {
      tick.update((value) => value + 1);
      const now = tick();
      const alive = waves().filter((wave) => now - wave.t0 < wave.life);
      waves.set(alive);
      if (alive.length === 0) {
        timer = null;
        revert = setTimeout(() => {
          word.set("RUN");
          revert = null;
        }, BLINK);
        return true;
      }
      if (now - waves()[waves().length - 1].t0 === 4) word.set("DONE");
      return false;
    });
  };

  cleanup(() => {
    timer = stop(timer);
    if (revert) clearTimeout(revert);
  });

  const cellClass = (x: number, y: number) => {
    const inWord = KEY_WORDS[word()].has(`${x},${y}`);
    if (reduceMotion()) return inWord ? LIT : OFF;
    const age = waveAge(waves(), tick(), x, y);
    if (age <= 4) return afterglow(age);
    if (!inWord) return OFF;
    return word() === "DONE" ? HOT : LIT;
  };

  return (
    <Panel title="Ripple key" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-start justify-center border border-border bg-background p-2"
              : "items-center justify-center border border-border bg-background p-4"
          }
        >
          <View
            class={terminal ? "flex-col" : "flex-col gap-[2px]"}
            role="button"
            accessibilityLabel="Run key: press to ripple from the press point"
            onPress={(event) => {
              if (event.clickCount === 0) {
                press(Math.floor(KEY_COLS / 2), Math.floor(KEY_ROWS / 2));
                return;
              }
              if (terminal) {
                press(
                  clamp(Math.floor(event.position.x / CELL_W), 0, KEY_COLS - 1),
                  clamp(Math.floor(event.position.y / CELL_H), 0, KEY_ROWS - 1),
                );
              } else {
                press(
                  clamp(Math.floor(event.position.x / KEY_PITCH), 0, KEY_COLS - 1),
                  clamp(Math.floor(event.position.y / KEY_PITCH), 0, KEY_ROWS - 1),
                );
              }
            }}
          >
            {terminal
              ? shadeBlock(
                  Array.from({ length: KEY_ROWS }, (_, y) =>
                    Array.from({ length: KEY_COLS }, (_, x) => cellClass(x, y)),
                  ),
                )
              : Array.from({ length: KEY_ROWS }, (_, y) => (
                  <View class="flex-row gap-[2px]">
                    {Array.from({ length: KEY_COLS }, (_, x) => (
                      <View class={`size-[10px] ${cellClass(x, y)}`} />
                    ))}
                  </View>
                ))}
          </View>
        </View>
        <Text class="font-mono text-[11px] text-muted-foreground">
          {`The key lights from the cell you pressed, ${KEY_SPEED} cells per tick, then reads DONE for one blink. The press point is the origin.`}
        </Text>
      </View>
    </Panel>
  );
}

const EDGE_TOP = 22;
const EDGE_SIDE = 4;
const EDGE_TOTAL = 2 * EDGE_TOP + 2 * EDGE_SIDE;
const EDGE_STEP = EDGE_TOTAL / 3;

/** A border of cells in perimeter order: top, right, bottom, left. */
function edgeRing(classAt: (index: number) => string) {
  const terminal = isTerminal();
  const cellSize = terminal ? "h-4 w-2" : "";
  const cell = (index: number, horizontal: boolean) => (
    <View
      class={`${
        terminal
          ? cellSize
          : horizontal
            ? "h-[2px] w-[6px]"
            : "h-[6px] w-[2px]"
      } ${classAt(index)}`}
    />
  );
  const gap = terminal ? "gap-0" : "gap-[2px]";
  return (
    <View class="pointer-events-none absolute left-0 top-0 h-full w-full">
      <View class={`absolute left-0 top-0 flex-row ${gap}`}>
        {Array.from({ length: EDGE_TOP }, (_, index) => cell(index, true))}
      </View>
      <View class={`absolute right-0 ${terminal ? "top-4" : "top-[6px]"} flex-col ${gap}`}>
        {Array.from({ length: EDGE_SIDE }, (_, index) => cell(EDGE_TOP + index, false))}
      </View>
      <View class={`absolute bottom-0 left-0 flex-row ${gap}`}>
        {Array.from({ length: EDGE_TOP }, (_, index) =>
          cell(EDGE_TOP + EDGE_SIDE + (EDGE_TOP - 1 - index), true),
        )}
      </View>
      <View class={`absolute left-0 ${terminal ? "top-4" : "top-[6px]"} flex-col ${gap}`}>
        {Array.from({ length: EDGE_SIDE }, (_, index) =>
          cell(2 * EDGE_TOP + EDGE_SIDE + (EDGE_SIDE - 1 - index), false),
        )}
      </View>
    </View>
  );
}

function EdgeTrace() {
  const terminal = isTerminal();
  const phase = signal(99);
  let timer: Timer | null = null;

  const press = () => {
    if (reduceMotion()) return;
    timer = stop(timer);
    phase.set(0);
    timer = stepper(() => {
      phase.update((value) => value + 1);
      return phase() >= 6;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const cellClass = (index: number) => {
    const step = phase();
    if (step >= 6) return "bg-border";
    if (step === 5) return COOL;
    if (step >= 3) return LIT;
    const drawn = Math.ceil(EDGE_STEP * (step + 1));
    if (index >= drawn) return "bg-border";
    return index >= drawn - EDGE_STEP ? HOT : LIT;
  };

  return (
    <Panel title="Edge trace" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-3" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-center justify-center border border-border bg-background p-2"
              : "items-center justify-center border border-border bg-background p-4"
          }
        >
          <View
            class={
              terminal
                ? "relative h-[96px] w-[176px] items-center justify-center"
                : "relative h-[42px] w-[174px] items-center justify-center"
            }
            role="button"
            accessibilityLabel="Edge key: press to ink the border"
            onPress={press}
          >
            {terminal ? (
              <View class="flex-col" accessibilityElementsHidden>
                {edgeRows(cellClass, "RUN").map((row) => inkRow(row))}
              </View>
            ) : (
              <>
                {edgeRing(cellClass)}
                <Text class="font-mono text-xs font-bold text-foreground">RUN</Text>
              </>
            )}
          </View>
        </View>
        <Text class="font-mono text-[11px] text-muted-foreground">
          {`The cheap version: the label stays still and the border inks clockwise in three ticks, holds for two, then cools in one. ${EDGE_TOTAL} cells, one third per tick.`}
        </Text>
      </View>
    </Panel>
  );
}

// ── 05 Scramble lock ───────────────────────────────────────────────────────

const FONT: Record<string, number[]> = {
  "0": [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
  "1": [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
  "2": [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
  "3": [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
  "4": [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
  "5": [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
  "6": [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
  "7": [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
  "8": [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
  "9": [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
  ".": [0, 0, 0, 0, 0, 0b01100, 0b01100],
  " ": [0, 0, 0, 0, 0, 0, 0],
};
const METER_CELLS = 24;

function ScrambleLock() {
  const terminal = isTerminal();
  const value = signal("042.7");
  const previous = signal("042.7");
  const head = signal(99);
  const streaming = signal(false);
  let timer: Timer | null = null;

  const write = (next: string) => {
    if (next === value()) return;
    previous.set(value());
    value.set(next);
    timer = stop(timer);
    if (reduceMotion()) {
      head.set(99);
      return;
    }
    head.set(0);
    timer = stepper(() => {
      head.update((position) => position + 1);
      return head() >= next.length + 2;
    });
  };

  const pulse = () => write((Math.random() * 100).toFixed(1).padStart(5, "0"));

  const stream = reduceMotion()
    ? null
    : setInterval(() => {
        if (streaming()) pulse();
      }, 1000);
  const boot = reduceMotion() ? null : setTimeout(() => write("071.3"), 240);
  cleanup(() => {
    timer = stop(timer);
    if (stream) clearInterval(stream);
    if (boot) clearTimeout(boot);
  });

  const idle = () => head() > value().length + 1;
  const digits = () => (idle() ? Number(value()) : Number(previous()));

  const column = (index: number) => {
    const now = value();
    const position = head();
    if (idle() || index < position - 2) return { char: now[index] ?? " ", tone: LIT };
    if (index > position) return { char: previous()[index] ?? " ", tone: LIT };
    if (index === position) return { char: String((position * 7 + index * 3) % 10), tone: HOT };
    return { char: now[index] ?? " ", tone: HOT };
  };

  const readout = () =>
    Array.from({ length: value().length }, (_, index) => column(index));

  const glyph = (char: string, tone: string) => (
    <View class="flex-col gap-[2px]">
      {(FONT[char] ?? FONT[" "]).map((bits) => (
        <View class="flex-row gap-[2px]">
          {[4, 3, 2, 1, 0].map((bit) => (
            <View class={`size-[5px] ${(bits >> bit) & 1 ? tone : OFF}`} />
          ))}
        </View>
      ))}
    </View>
  );

  const meterCell = (index: number) => {
    const lit = clamp(Math.round((digits() / 100) * METER_CELLS), 1, METER_CELLS);
    if (index < lit) return index === lit - 1 && !idle() ? HOT : LIT;
    const was = clamp(Math.round((Number(previous()) / 100) * METER_CELLS), 1, METER_CELLS);
    if (!idle() && index < was) return COOL;
    return OFF;
  };

  const delta = () => Number(value()) - Number(previous());

  return (
    <Panel title="Scramble lock">
      <View class={terminal ? "gap-2" : "gap-5"}>
        <View
          class={
            terminal
              ? "flex-row flex-wrap items-end justify-between gap-2 border border-border bg-background p-2"
              : "flex-row flex-wrap items-end justify-between gap-4 border border-border bg-background p-4"
          }
        >
          <View class="gap-2">
            <Text class="font-mono text-[11px] font-bold tracking-[0.22em] text-muted-foreground">
              THROUGHPUT
            </Text>
            <View class="flex-row items-end gap-3">
              {terminal ? (
                <Text class="font-mono text-sm font-bold leading-none tabular-nums" accessibilityElementsHidden>
                  {readout().map((cell) => (
                    <Text class={cell.tone === HOT ? "text-primary" : "text-foreground"}>
                      {cell.char}
                    </Text>
                  ))}
                </Text>
              ) : (
                <View class="flex-row items-end gap-3" accessibilityElementsHidden>
                  {Array.from(value()).map((_, index) => {
                    const cell = column(index);
                    return glyph(cell.char, cell.tone);
                  })}
                </View>
              )}
              <View
                class={`h-5 items-center justify-center px-1.5 ${
                  idle() ? "bg-transparent" : "bg-primary"
                }`}
              >
                <Text
                  class={`font-mono text-[11px] font-bold tabular-nums ${
                    idle() ? "text-muted-foreground" : "text-primary-foreground"
                  }`}
                >
                  {`${delta() >= 0 ? "▲" : "▼"} ${Math.abs(delta()).toFixed(1)}`}
                </Text>
              </View>
            </View>
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">
            {`head ${idle() ? "settled" : `${Math.min(head() + 1, value().length)} / ${value().length}`}`}
          </Text>
        </View>
        {terminal ? (
          shadeRow(Array.from({ length: METER_CELLS }, (_, index) => meterCell(index)))
        ) : (
        <View class="flex-row items-stretch gap-[2px]">
          {Array.from({ length: METER_CELLS }, (_, index) => (
            <View class={`h-3 flex-1 ${meterCell(index)}`} />
          ))}
        </View>
        )}
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`A three-column write head crosses at one column per tick; the meter keeps the old level as shade until the head is through.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-1">
            <Button label="Pulse" size={terminal ? "xs" : "sm"} variant="outline" onPress={pulse} />
            <Button
              label={streaming() ? "Stop stream" : "Stream"}
              size={terminal ? "xs" : "sm"}
              variant={streaming() ? "default" : "outline"}
              onPress={() => streaming.update((value) => !value)}
            />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 06 Print ───────────────────────────────────────────────────────────────

const FRAME_W = 44;
const FRAME_ROWS = [":: DEPLOY", "Build 0412 → production", "3 migrations applied", "", "", "[ CANCEL ]   [ SHIP ]"];
const FRAME_H = FRAME_ROWS.length + 2;
const PERIMETER = 2 * FRAME_W + 2 * (FRAME_H - 2);
const FRAME_DONE = 3 + FRAME_ROWS.length - 1;

function perimeterIndex(row: number, col: number): number {
  if (row === 0) return col;
  if (col === FRAME_W - 1) return FRAME_W + (row - 1);
  if (row === FRAME_H - 1) return FRAME_W + (FRAME_H - 2) + (FRAME_W - 1 - col);
  return FRAME_W + (FRAME_H - 2) + (FRAME_W - 1) + (FRAME_H - 1 - row);
}

/** The top or bottom edge: corners are always there, the runs are inked up to `revealed`. */
function frameEdge(bottom: boolean, revealed: number): string {
  let line = "";
  for (let col = 0; col < FRAME_W; col += 1) {
    const row = bottom ? FRAME_H - 1 : 0;
    if (col === 0) line += bottom ? "└" : "┌";
    else if (col === FRAME_W - 1) line += bottom ? "┘" : "┐";
    else line += perimeterIndex(row, col) < revealed ? "─" : "┄";
  }
  return line;
}

function frameSide(row: number, left: boolean, revealed: number): string {
  const col = left ? 0 : FRAME_W - 1;
  return perimeterIndex(row, col) < revealed ? "│" : "┊";
}

function PrintFrame() {
  const terminal = isTerminal();
  const phase = signal(-1);
  const untrace = signal(-1);
  let timer: Timer | null = null;

  const open = () => {
    timer = stop(timer);
    untrace.set(-1);
    if (reduceMotion()) {
      phase.set(FRAME_DONE);
      return;
    }
    phase.set(0);
    timer = stepper(() => {
      phase.update((value) => value + 1);
      return phase() >= FRAME_DONE;
    });
  };

  const close = () => {
    timer = stop(timer);
    if (reduceMotion()) {
      phase.set(-1);
      untrace.set(-1);
      return;
    }
    phase.set(-1);
    untrace.set(0);
    timer = stepper(() => {
      untrace.update((value) => value + 1);
      if (untrace() < 2) return false;
      untrace.set(-1);
      return true;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const revealed = () => {
    if (untrace() >= 0) return untrace() === 0 ? PERIMETER / 2 : 0;
    const step = phase();
    if (step < 0) return 0;
    return step >= 3 ? PERIMETER : Math.ceil((PERIMETER * (step + 1)) / 3);
  };

  const printed = () => (untrace() >= 0 || phase() < 0 ? 0 : Math.min(FRAME_ROWS.length, phase() - 2));

  const rowText = (index: number) => {
    const count = printed();
    if (index < count - 1 || phase() >= FRAME_DONE) return FRAME_ROWS[index];
    return index === count - 1 ? null : "";
  };

  return (
    <Panel title="Print" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "h-[176px] items-center justify-center border border-border bg-background p-2"
              : "h-[190px] items-center justify-center border border-border bg-background p-3"
          }
        >
          {phase() < 0 && untrace() < 0 ? (
            <Button label="Open dialog" size={terminal ? "xs" : "sm"} onPress={open} />
          ) : (
            <View class="flex-col self-start">
              <Text class="h-4 font-mono text-[11px] leading-4 text-foreground">
                {frameEdge(false, revealed())}
              </Text>
              {FRAME_ROWS.map((_, index) => {
                const content = rowText(index);
                return (
                  <View class="h-4 flex-row">
                    <Text class="font-mono text-[11px] leading-4 text-foreground">
                      {frameSide(index + 1, true, revealed())}
                    </Text>
                    <View class="flex-1 px-2">
                      {content === null ? (
                        <View class="h-2 flex-1 bg-primary" />
                      ) : (
                        <Text
                          class={`font-mono text-[11px] leading-4 ${
                            index === 0 ? "font-bold text-foreground" : "text-muted-foreground"
                          }`}
                        >
                          {content}
                        </Text>
                      )}
                    </View>
                    <Text class="font-mono text-[11px] leading-4 text-foreground">
                      {frameSide(index + 1, false, revealed())}
                    </Text>
                  </View>
                );
              })}
              <Text class="h-4 font-mono text-[11px] leading-4 text-foreground">
                {frameEdge(true, revealed())}
              </Text>
            </View>
          )}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Perimeter in three ticks, then one row per tick; closing is two ticks.`}
          </Text>
          <View class="flex-row items-center gap-1">
            <Button
              label="Close dialog"
              size={terminal ? "xs" : "sm"}
              variant="outline"
              disabled={phase() < 0}
              onPress={close}
            />
          </View>
        </View>
      </View>
    </Panel>
  );
}

const ACCORDION = [
  ["Motion foundation", ["Clocks: tick, blink", "Ladder: hot, ink, shade, rest", "Guard: reduced motion"]],
  ["Dot matrix", ["Braille 2x4 cells", "LED and flip-dot grids", "5x7 numerals"]],
] as const;

function PrintRows() {
  const terminal = isTerminal();
  const open = signal(0);
  const shown = signal(99);
  let timer: Timer | null = null;

  const toggle = (index: number) => {
    timer = stop(timer);
    if (open() === index) {
      open.set(-1);
      return;
    }
    open.set(index);
    if (reduceMotion()) {
      shown.set(99);
      return;
    }
    shown.set(0);
    timer = stepper(() => {
      shown.update((value) => value + 1);
      return shown() >= 3;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  return (
    <Panel title="Print rows" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-3"}>
        <View class="border border-border bg-background">
          {ACCORDION.map(([title, rows], index) => (
            <View class="border-b border-border">
              <View
                class={`${terminal ? "h-6 px-2" : "h-9 px-3"} flex-row items-center gap-2`}
                role="button"
                accessibilityLabel={`${title} section`}
                accessibilityState={{ expanded: open() === index }}
                onPress={() => toggle(index)}
              >
                <Text class="font-mono text-xs text-foreground">{open() === index ? "▾" : "▸"}</Text>
                <Text class="font-mono text-xs font-bold text-foreground">{title}</Text>
              </View>
              {open() === index
                ? rows.map((row, position) => (
                    <View class={`${terminal ? "h-5 px-2" : "h-7 px-3"} flex-row items-center gap-2`}>
                      <Text class="font-mono text-xs text-muted-foreground">
                        {position < shown() ? row : position === shown() ? "▓▓▓▓▓▓▓▓" : ""}
                      </Text>
                    </View>
                  ))
                : null}
            </View>
          ))}
        </View>
        <Text class="font-mono text-[11px] text-muted-foreground">
          Disclosure does not grow a box: the rows print one per tick and the box is its final size
          from the first frame.
        </Text>
      </View>
    </Panel>
  );
}

// ── 07 Plot ────────────────────────────────────────────────────────────────

const BARS = 12;
const LEVELS = 8;
const BAR_SEED = [3, 5, 2, 6, 4, 7, 5, 3, 6, 4, 2, 5];
const LINE_COLS = 28;
const LINE_ROWS = 8;
const LINE_SPEED = 4;
const LINE_TOTAL = Math.ceil(LINE_COLS / LINE_SPEED);
const PLOT_RAMP = 5;

type Bar = { from: number; h: number; t: number };

function lineFor(phase: number): number[] {
  return Array.from({ length: LINE_COLS }, (_, col) =>
    clamp(
      Math.round(3.5 + 2.6 * Math.sin(col / 3.3 + phase) + 0.9 * Math.sin(col / 1.7 + phase * 2)),
      0,
      LINE_ROWS - 1,
    ),
  );
}

function PlotLab() {
  const terminal = isTerminal();
  const tick = signal(0);
  const bars = signal<Bar[]>(BAR_SEED.map((h) => ({ from: 0, h, t: 0 })));
  const line = signal<number[]>(lineFor(0.6));
  const lineFrom = signal<number[]>([]);
  const lineT = signal(0);
  let timer: Timer | null = null;

  const run = () => {
    if (timer) return;
    timer = stepper(() => {
      tick.update((value) => value + 1);
      const done =
        tick() - lineT() > LINE_TOTAL + PLOT_RAMP &&
        bars().every((bar) => tick() - bar.t >= Math.abs(bar.h - bar.from));
      if (done) timer = null;
      return done;
    });
  };

  const resample = () => {
    const now = tick();
    bars.set(
      bars().map((bar) => ({
        from: bar.h,
        h: 1 + Math.floor(Math.random() * LEVELS),
        t: now,
      })),
    );
    lineFrom.set(line());
    line.set(lineFor(Math.random() * 6.28));
    lineT.set(now);
    if (!reduceMotion()) run();
  };

  const replay = () => {
    const now = tick();
    bars.set(bars().map((bar) => ({ from: 0, h: bar.h, t: now })));
    lineFrom.set([]);
    lineT.set(now);
    if (!reduceMotion()) run();
  };

  if (!reduceMotion()) run();
  cleanup(() => {
    timer = stop(timer);
  });

  const shown = (bar: Bar) => {
    if (reduceMotion()) return bar.h;
    const span = Math.abs(bar.h - bar.from);
    return bar.from + Math.sign(bar.h - bar.from) * Math.min(span, tick() - bar.t);
  };

  const barCell = (bar: Bar, level: number) => {
    const height = shown(bar);
    if (level < height) return height < bar.h && level === height - 1 ? HOT : LIT;
    const span = Math.abs(bar.h - bar.from);
    if (bar.from > bar.h && level < bar.from && tick() - bar.t - span < PLOT_RAMP) return COOL;
    return OFF;
  };

  const lineCell = (col: number, row: number) => {
    if (reduceMotion()) return line()[col] === row ? LIT : OFF;
    const age = tick() - lineT();
    const head = Math.min(LINE_COLS, age * LINE_SPEED);
    if (col < head) {
      if (line()[col] !== row) return OFF;
      return head < LINE_COLS && col >= head - LINE_SPEED ? HOT : LIT;
    }
    if (lineFrom()[col] === row && age <= LINE_TOTAL + PLOT_RAMP) return COOL;
    return OFF;
  };

  return (
    <Panel title="Plot">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "flex-row flex-wrap items-end justify-around gap-4 border border-border bg-background p-2"
              : "flex-row flex-wrap items-end justify-around gap-6 border border-border bg-background p-4"
          }
        >
          <View class="gap-2">
            {terminal ? (
              shadeBlock(
                Array.from({ length: LEVELS }, (_, level) =>
                  bars().map((bar) => barCell(bar, LEVELS - 1 - level)),
                ),
              )
            ) : (
              <View class="flex-row items-end gap-[3px]" accessibilityElementsHidden>
                {bars().map((bar) => (
                  <View class="flex-col-reverse gap-[2px]">
                    {Array.from({ length: LEVELS }, (_, level) => (
                      <View class={`size-[10px] ${barCell(bar, level)}`} />
                    ))}
                  </View>
                ))}
              </View>
            )}
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`bars · one cell per tick${reduceMotion() ? "" : " · front in accent"}`}
            </Text>
          </View>
          <View class="gap-2">
            {terminal ? (
              shadeBlock(
                Array.from({ length: LINE_ROWS }, (_, row) =>
                  Array.from({ length: LINE_COLS }, (_, col) => lineCell(col, row)),
                ),
              )
            ) : (
              <View class="flex-col gap-[1px]" accessibilityElementsHidden>
                {Array.from({ length: LINE_ROWS }, (_, row) => (
                  <View class="flex-row gap-[1px]">
                    {Array.from({ length: LINE_COLS }, (_, col) => (
                      <View class={`size-[6px] ${lineCell(col, row)}`} />
                    ))}
                  </View>
                ))}
              </View>
            )}
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`line · ${LINE_SPEED} columns per tick`}
            </Text>
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            A falling bar leaves its old level as shade for five ticks: the previous value is
            readable while the new one arrives.
          </Text>
          <View class="flex-row flex-wrap items-center gap-1">
            <Button label="Replay" size={terminal ? "xs" : "sm"} variant="outline" onPress={replay} />
            <Button label="Resample" size={terminal ? "xs" : "sm"} onPress={resample} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 08 Density ─────────────────────────────────────────────────────────────

const BAYER = [
  [0, 8, 2, 10],
  [12, 4, 14, 6],
  [3, 11, 1, 9],
  [15, 7, 13, 5],
];
const COVER_COLS = 40;
const COVER_ROWS = 12;
const COVER_TERM_COLS = 20;
const COVER_TERM_ROWS = 8;
const DISSOLVE_AT = 12;
const DISSOLVE_LEVELS = [16, 12, 8, 4];

function Dissolve() {
  const terminal = isTerminal();
  const phase = signal(99);
  let timer: Timer | null = null;

  const reload = () => {
    timer = stop(timer);
    if (reduceMotion()) {
      phase.set(99);
      return;
    }
    phase.set(0);
    timer = stepper(() => {
      phase.update((value) => value + 1);
      return phase() >= DISSOLVE_AT + DISSOLVE_LEVELS.length;
    });
  };

  const boot = reduceMotion() ? null : setTimeout(reload, 360);
  cleanup(() => {
    timer = stop(timer);
    if (boot) clearTimeout(boot);
  });

  const coverCell = (x: number, y: number) => {
    const threshold = BAYER[y % 4][x % 4];
    const step = phase();
    if (step < DISSOLVE_AT) {
      if (y === step) return threshold < 8 ? COOL : "bg-card";
      return threshold < 4 ? OFF : "bg-card";
    }
    const level = DISSOLVE_LEVELS[step - DISSOLVE_AT] ?? 0;
    return threshold < level ? "bg-card" : "bg-transparent";
  };

  const status = () => {
    const step = phase();
    if (step >= DISSOLVE_AT + DISSOLVE_LEVELS.length) return "content";
    if (step >= DISSOLVE_AT) return "dissolving";
    return "loading";
  };

  return (
    <Panel title="Dissolve" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-center justify-center border border-border bg-card p-2"
              : "items-center justify-center border border-border bg-card p-4"
          }
        >
          <View
            class={
              terminal
                ? "relative h-[112px] w-[160px] overflow-hidden bg-card"
                : "relative h-[72px] w-[240px] overflow-hidden bg-card"
            }
          >
            <View class="absolute left-0 top-0 h-full w-full justify-center gap-1 px-2">
              <Text class="font-mono text-xs font-bold text-foreground">:: RELEASE 0412</Text>
              <Text class="font-mono text-xs text-muted-foreground">12 files · 3 migrations</Text>
              <Text class="font-mono text-xs text-muted-foreground">Signed by CI</Text>
            </View>
            {phase() < DISSOLVE_AT + DISSOLVE_LEVELS.length ? (
              terminal ? (
                shadeBlock(
                  Array.from({ length: COVER_TERM_ROWS }, (_, y) =>
                    Array.from({ length: COVER_TERM_COLS }, (_, x) => coverCell(x, y)),
                  ),
                  "absolute left-0 top-0",
                )
              ) : (
                <View class="absolute left-0 top-0 flex-col" accessibilityElementsHidden>
                  {Array.from({ length: COVER_ROWS }, (_, y) => (
                    <View class="flex-row">
                      {Array.from({ length: COVER_COLS }, (_, x) => (
                        <View class={`size-[6px] ${coverCell(x, y)}`} />
                      ))}
                    </View>
                  ))}
                </View>
              )
            ) : null}
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`${status()} · a scanline looks for content, then the cover thins: full, ¾, ½, ¼`}
          </Text>
          <Button label="Reload" size={terminal ? "xs" : "sm"} variant="outline" onPress={reload} />
        </View>
      </View>
    </Panel>
  );
}

const SCRIM_COLS = 40;
const SCRIM_ROWS = 16;
const SCRIM_STEPS = [
  ["Off", 0],
  ["░ 25%", 1],
  ["▒ 50%", 2],
  ["▓ 75%", 3],
] as const;

function Scrim() {
  const terminal = isTerminal();
  const level = signal(2);
  const target = signal(2);
  let timer: Timer | null = null;

  const aim = (value: number) => {
    target.set(value);
    timer = stop(timer);
    if (reduceMotion()) {
      level.set(value);
      return;
    }
    timer = stepper(() => {
      if (level() === target()) return true;
      level.update((current) => current + (target() > current ? 1 : -1));
      return level() === target();
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const dot = (x: number, y: number) => (
    <View class="size-[6px]">
      {BAYER[y % 4][x % 4] < level() * 4 ? <View class="size-[3px] bg-muted-foreground" /> : null}
    </View>
  );

  return (
    <Panel title="Scrim" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-center justify-center border border-border bg-background p-2"
              : "items-center justify-center border border-border bg-background p-4"
          }
        >
          <View
            class={
              terminal
                ? "relative h-[112px] w-[160px] overflow-hidden"
                : "relative h-[96px] w-[240px] overflow-hidden"
            }
          >
            <View class="absolute left-0 top-0 h-full w-full justify-center gap-1 px-2">
              <Text class="font-mono text-xs text-foreground">Page content</Text>
              <Text class="font-mono text-xs text-muted-foreground">Runs 0410, 0411, 0412</Text>
              <Text class="font-mono text-xs text-muted-foreground">3 environments</Text>
            </View>
            {level() > 0 ? (
              terminal ? (
                shadeBlock(
                  Array.from({ length: COVER_TERM_ROWS }, (_, y) =>
                    Array.from({ length: COVER_TERM_COLS }, (_, x) =>
                      BAYER[y % 4][x % 4] < level() * 4 ? COOL : "bg-transparent",
                    ),
                  ),
                  "absolute left-0 top-0",
                )
              ) : (
                <View class="absolute left-0 top-0 flex-col" accessibilityElementsHidden>
                  {Array.from({ length: SCRIM_ROWS }, (_, y) => (
                    <View class="flex-row">
                      {Array.from({ length: SCRIM_COLS }, (_, x) => dot(x, y))}
                    </View>
                  ))}
                </View>
              )
            ) : null}
            <View
              class={
                terminal
                  ? "absolute left-4 top-2 w-[144px] gap-1 border border-border bg-card p-1"
                  : "absolute left-10 top-5 w-[160px] gap-1 border border-border bg-card p-2"
              }
            >
              <Text class="font-mono text-[11px] font-bold text-foreground">:: DIALOG</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                The scrim is dots, not alpha.
              </Text>
            </View>
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            Density steps one level per tick.
          </Text>
          <View class="flex-row flex-wrap items-center gap-1">
            {SCRIM_STEPS.map(([label, value]) => (
              <Button
                label={label}
                size={terminal ? "xs" : "sm"}
                variant={target() === value ? "default" : "outline"}
                onPress={() => aim(value)}
              />
            ))}
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 09 Detent ──────────────────────────────────────────────────────────────

const DETENT_CELLS = 24;
const DETENT_STEP = 4;

function DetentSlider() {
  const terminal = isTerminal();
  const value = signal(12);
  const changed = signal(-99);
  const tick = signal(0);
  let timer: Timer | null = null;
  let trackWidth = 0;

  const set = (next: number) => {
    const snapped = clamp(Math.round(next / DETENT_STEP) * DETENT_STEP, 0, DETENT_CELLS);
    if (snapped === value()) return;
    value.set(snapped);
    changed.set(reduceMotion() ? -99 : tick());
    timer = stop(timer);
    if (reduceMotion()) return;
    timer = stepper(() => {
      tick.update((current) => current + 1);
      return tick() - changed() >= 4;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const cellClass = (index: number) => {
    const thumb = Math.max(0, value() - 1);
    if (index === thumb) return tick() - changed() < 3 ? HOT : LIT;
    return index < value() ? LIT : OFF;
  };

  return (
    <Panel title="Detent" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class={`gap-2 border border-border bg-background ${terminal ? "p-2" : "p-4"}`}>
          <View class="flex-row items-center justify-between">
            <Text class="font-mono text-[11px] font-bold tracking-[0.22em] text-muted-foreground">
              GAIN
            </Text>
            <Text class="font-mono text-xs tabular-nums text-foreground">
              {`${String(value()).padStart(2, "0")} / ${DETENT_CELLS}`}
            </Text>
          </View>
          <View
            class="flex-row items-stretch gap-[2px]"
            role="adjustable"
            accessibilityLabel="Gain"
            accessibilityValue={{ min: 0, max: DETENT_CELLS, now: value() }}
            onLayout={(event) => {
              trackWidth = event.bounds.size.width;
            }}
            onPress={(event) => {
              const cell = event.clickCount === 0
                ? Math.floor(DETENT_CELLS / 2)
                : clamp(
                    Math.floor(
                      event.position.x / ((trackWidth - (DETENT_CELLS - 1) * 2) / DETENT_CELLS + 2),
                    ),
                    0,
                    DETENT_CELLS - 1,
                  ) + 1;
              set(cell);
            }}
          >
            {terminal ? (
              <Text class="font-mono text-xs leading-none tracking-normal">
                {Array.from({ length: DETENT_CELLS }, (_, index) => {
                  const fill = cellClass(index);
                  return (
                    <Text class={cellInk(fill)}>{cellShade(fill)}</Text>
                  );
                })}
              </Text>
            ) : (
              Array.from({ length: DETENT_CELLS }, (_, index) => (
                <View class={`h-4 flex-1 ${cellClass(index)}`} />
              ))
            )}
          </View>
          {terminal ? (
            <Text class="font-mono text-[11px] leading-none text-muted-foreground" accessibilityElementsHidden>
              {Array.from({ length: DETENT_CELLS }, (_, index) =>
                index % DETENT_STEP === 0 ? "|" : " ",
              ).join("")}|{" "}
            </Text>
          ) : (
            <View class="flex-row items-start gap-[2px]" accessibilityElementsHidden>
              {Array.from({ length: DETENT_CELLS }, (_, index) => (
                <View class="h-1 flex-1 items-center">
                  {index % DETENT_STEP === 0 ? <View class="h-1 w-[2px] bg-muted-foreground" /> : null}
                </View>
              ))}
              <View class="h-1 w-[2px] bg-muted-foreground" />
            </View>
          )}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Seven detents, ${DETENT_STEP} cells apart. A press anywhere snaps to the nearest one; the thumb stays hot for three ticks.`}
          </Text>
          <View class="flex-row items-center gap-1">
            <Button
              label="−"
              size={terminal ? "xs" : "sm"}
              variant="outline"
              disabled={value() <= 0}
              onPress={() => set(value() - DETENT_STEP)}
            />
            <Button
              label="+"
              size={terminal ? "xs" : "sm"}
              variant="outline"
              disabled={value() >= DETENT_CELLS}
              onPress={() => set(value() + DETENT_STEP)}
            />
          </View>
        </View>
      </View>
    </Panel>
  );
}

function Shake() {
  const terminal = isTerminal();
  const phase = signal(99);
  const offset = signal(0);
  const state = signal<"idle" | "error" | "ok">("idle");
  let timer: Timer | null = null;

  const submit = (valid: boolean) => {
    state.set(valid ? "ok" : "error");
    timer = stop(timer);
    if (reduceMotion()) {
      phase.set(99);
      offset.set(0);
      return;
    }
    phase.set(0);
    offset.set(valid ? 0 : -1);
    timer = stepper(() => {
      phase.update((value) => value + 1);
      const step = phase();
      offset.set(valid || step >= 2 ? 0 : 1);
      return step >= 2;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const rest = () =>
    state() === "error" ? "bg-destructive" : state() === "ok" ? LIT : "bg-border";

  const cellClass = (index: number) => {
    const step = phase();
    const drawn = Math.ceil((EDGE_TOTAL * (step + 1)) / 2);
    if (step >= 2 || index >= drawn) return rest();
    return index >= drawn - EDGE_TOTAL / 2 ? HOT : rest();
  };

  return (
    <Panel title="Shake" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "h-[160px] justify-center gap-2 border border-border bg-background p-2"
              : "h-[104px] justify-center gap-2 border border-border bg-background p-4"
          }
        >
          <View class={offset() < 0 ? "-ml-2" : offset() > 0 ? "ml-2" : "ml-0"}>
            <View
              class={
                terminal
                  ? "relative h-[96px] w-[176px] flex-row items-center px-3"
                  : "relative h-[42px] w-[174px] flex-row items-center px-3"
              }
            >
              {terminal ? (
                <View class="flex-col" accessibilityElementsHidden>
                  {edgeRows(cellClass, "deploy@prod", "text-muted-foreground").map((row) => inkRow(row))}
                </View>
              ) : (
                <>
                  {edgeRing(cellClass)}
                  <Text class="font-mono text-xs text-muted-foreground">deploy@prod</Text>
                </>
              )}
            </View>
          </View>
          <Text
            class={`font-mono text-[11px] ${
              state() === "error"
                ? "text-destructive"
                : state() === "ok"
                  ? "text-foreground"
                  : "text-muted-foreground"
            }`}
          >
            {state() === "error"
              ? "!! host is required"
              : state() === "ok"
                ? "✓ accepted"
                : "// press submit"}
          </Text>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            An invalid submit inks the border in two ticks and steps the field one cell left, one
            right, home.
          </Text>
          <View class="flex-row flex-wrap items-center gap-1">
            <Button label="Submit empty" size={terminal ? "xs" : "sm"} variant="outline" onPress={() => submit(false)} />
            <Button label="Submit valid" size={terminal ? "xs" : "sm"} onPress={() => submit(true)} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 10 Sweep ───────────────────────────────────────────────────────────────

const DAY_COLS = 7;
const DAY_COUNT = 31;
const DAY_LEAD = 2;
const WEEKDAYS = ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"];
const SWEEP_SPEED = 2;

function Sweep() {
  const terminal = isTerminal();
  const first = signal(9);
  const last = signal(18);
  const anchor = signal<number | null>(null);
  const tick = signal(0);
  const t0 = signal(reduceMotion() ? -99 : 0);
  let timer: Timer | null = null;

  const run = () => {
    if (reduceMotion() || timer) return;
    timer = stepper(() => {
      tick.update((value) => value + 1);
      const done = tick() - t0() > Math.ceil(DAY_COUNT / SWEEP_SPEED) + 3;
      if (done) timer = null;
      return done;
    });
  };

  const press = (day: number) => {
    t0.set(reduceMotion() ? -99 : tick());
    if (anchor() === null) {
      first.set(day);
      last.set(day);
      anchor.set(day);
    } else {
      const from = anchor() ?? day;
      anchor.set(null);
      if (day >= from) {
        last.set(day);
      } else {
        first.set(day);
        last.set(from);
      }
    }
    run();
  };

  if (!reduceMotion()) run();
  cleanup(() => {
    timer = stop(timer);
  });

  const dayClass = (day: number) => {
    const from = first();
    const to = last();
    if (day < from || day > to) return "bg-transparent text-foreground";
    const age = tick() - t0() - Math.floor((day - from) / SWEEP_SPEED);
    if (age < 0) return "bg-transparent text-foreground";
    if (age === 0) return "bg-primary text-primary-foreground";
    if (age <= 2) return "bg-foreground text-background";
    return day === from || day === to
      ? "bg-foreground text-background"
      : "bg-muted text-foreground";
  };

  return (
    <Panel title="Sweep">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "items-center justify-center border border-border bg-background p-2"
              : "items-center justify-center border border-border bg-background p-4"
          }
        >
          <View class="gap-1">
            <View class="flex-row gap-1">
              {WEEKDAYS.map((day) => (
                <View class={`${terminal ? "w-7" : "h-6 w-9"} items-center justify-center`}>
                  <Text class="font-mono text-[11px] font-bold text-muted-foreground">{day}</Text>
                </View>
              ))}
            </View>
            {Array.from({ length: Math.ceil((DAY_LEAD + DAY_COUNT) / DAY_COLS) }, (_, row) => (
              <View class="flex-row gap-1">
                {Array.from({ length: DAY_COLS }, (_, col) => {
                  const day = row * DAY_COLS + col - DAY_LEAD + 1;
                  if (day < 1 || day > DAY_COUNT) return <View class={terminal ? "h-6 w-7" : "h-8 w-9"} />;
                  return (
                    <View
                      class={`${terminal ? "h-6 w-7" : "h-8 w-9"} items-center justify-center ${dayClass(day)}`}
                      role="button"
                      accessibilityLabel={`Day ${day}`}
                      accessibilityState={{ selected: day >= first() && day <= last() }}
                      onPress={() => press(day)}
                    >
                      <Text class="font-mono text-xs tabular-nums">{String(day).padStart(2, "0")}</Text>
                    </View>
                  );
                })}
              </View>
            ))}
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Press a day, then another: the range fills from the first to the last at ${SWEEP_SPEED} days per tick, in reading order, like a carriage.`}
          </Text>
          <Text class="font-mono text-[11px] text-muted-foreground">
            {anchor() === null ? `${first()} → ${last()}` : `${anchor()} → …`}
          </Text>
        </View>
      </View>
    </Panel>
  );
}

// ── 11 Receipt ─────────────────────────────────────────────────────────────

const RECEIPT_CELLS = 16;
const RECEIPT_HOLD = 5;

function Receipt() {
  const terminal = isTerminal();
  const shown = signal(false);
  const left = signal(RECEIPT_CELLS);
  const count = signal(0);
  let timer: Timer | null = null;

  const send = () => {
    timer = stop(timer);
    count.update((value) => value + 1);
    shown.set(true);
    left.set(RECEIPT_CELLS);
    if (reduceMotion()) return;
    timer = stepper(() => {
      if (left() <= 0) {
        shown.set(false);
        return true;
      }
      left.update((value) => value - 1);
      return false;
    }, TICK * RECEIPT_HOLD);
  };

  const boot = reduceMotion() ? null : setTimeout(send, 480);
  cleanup(() => {
    timer = stop(timer);
    if (boot) clearTimeout(boot);
  });

  return (
    <Panel title="Receipt">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class={`${terminal ? "h-[104px] p-2" : "h-[124px] p-3"} justify-end border border-border bg-background`}>
          {shown() ? (
            <View class={`${terminal ? "w-[280px] p-2" : "w-[300px] p-3"} gap-2 border border-border bg-card`}>
              <View class="flex-row items-center justify-between">
                <Text class="font-mono text-xs font-bold text-foreground">[OK] DEPLOYED</Text>
                <Text class="font-mono text-[11px] tabular-nums text-muted-foreground">
                  {`#${String(count()).padStart(4, "0")}`}
                </Text>
              </View>
              <Text class="font-mono text-xs text-muted-foreground">
                3 migrations · 0 warnings
              </Text>
              {terminal ? (
                shadeRow(Array.from({ length: RECEIPT_CELLS }, (_, index) => (index < left() ? LIT : OFF)))
              ) : (
                <View class="flex-row gap-[2px]" accessibilityElementsHidden>
                  {Array.from({ length: RECEIPT_CELLS }, (_, index) => (
                    <View class={`h-1 flex-1 ${index < left() ? LIT : OFF}`} />
                  ))}
                </View>
              )}
            </View>
          ) : (
            <Text class="font-mono text-[11px] text-muted-foreground">// no active receipt</Text>
          )}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`A toast is a printed receipt that counts its own lifetime down in cells, one every ${RECEIPT_HOLD} ticks, and is cut away when the bar runs out.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-[11px] tabular-nums text-muted-foreground">
              {count() === 0
                ? "no receipt yet"
                : `receipt #${String(count()).padStart(4, "0")} · ${(RECEIPT_CELLS * RECEIPT_HOLD * TICK) / 1000} s`}
            </Text>
            <Button label="Send toast" size={terminal ? "xs" : "sm"} onPress={send} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 12 Stream ──────────────────────────────────────────────────────────────

const STREAM_TEXT =
  "Refactored the motion lab around one wave function: cells never move, only change state. No opacity, only density.";
const STREAM_TRACE = ["plan · done", "search · 3 results", "edit · pending"];

function Stream() {
  const terminal = isTerminal();
  const chars = signal(STREAM_TEXT.length);
  const streaming = signal(false);
  const cursor = signal(true);
  const trace = signal(2);
  let timer: Timer | null = null;

  const play = () => {
    timer = stop(timer);
    if (reduceMotion()) {
      chars.set(STREAM_TEXT.length);
      streaming.set(false);
      trace.set(2);
      return;
    }
    chars.set(0);
    streaming.set(true);
    trace.set(0);
    timer = stepper(() => {
      const next = Math.min(STREAM_TEXT.length, chars() + 3);
      chars.set(next);
      if (next / STREAM_TEXT.length > 0.45) trace.set(1);
      if (next >= STREAM_TEXT.length) {
        streaming.set(false);
        trace.set(2);
        return true;
      }
      return false;
    });
  };

  const blink = reduceMotion()
    ? null
    : setInterval(() => cursor.update((value) => !value), BLINK);
  const boot = reduceMotion() ? null : setTimeout(play, 600);
  cleanup(() => {
    timer = stop(timer);
    if (blink) clearInterval(blink);
    if (boot) clearTimeout(boot);
  });

  const cursorOn = () => !reduceMotion() && (streaming() || cursor());

  return (
    <Panel title="Stream">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class={`gap-3 border border-border bg-background ${terminal ? "p-2" : "p-4"}`}>
          <View class="gap-1">
            {STREAM_TRACE.map((label, index) => {
              const done = index < trace();
              const running = index === trace();
              return (
                <View class="flex-row items-center gap-2">
                  <Text
                    class={`font-mono text-xs ${
                      running ? "text-primary" : done ? "text-foreground" : "text-muted-foreground"
                    }`}
                  >
                    {running ? (cursorOn() ? "▸" : " ") : done ? "✓" : "·"}
                  </Text>
                  <Text
                    class={`font-mono text-xs ${
                      running || done ? "text-foreground" : "text-muted-foreground"
                    }`}
                  >
                    {label}
                  </Text>
                </View>
              );
            })}
          </View>
          <View class="border-t border-border pt-3">
            <Text class="font-mono text-xs leading-relaxed text-foreground">
              {STREAM_TEXT.slice(0, chars())}
              {cursorOn() ? <Text class="text-primary">█</Text> : null}
            </Text>
          </View>
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Three characters per tick behind a hard-cut cursor; the running step blinks on the slow clock.`}
          </Text>
          <Button label="Stream again" size={terminal ? "xs" : "sm"} variant="outline" onPress={play} />
        </View>
      </View>
    </Panel>
  );
}

// ── 13 Drag ────────────────────────────────────────────────────────────────

const DRAG_SEED = ["draft", "review", "build", "ship"];
const DRAG_RAMP = 5;

/** Row fill `age` ticks after it was dropped. */
function glowRow(age: number): string {
  if (age < 0 || age >= DRAG_RAMP) return "";
  if (age === 0) return "bg-primary text-primary-foreground";
  if (age <= 2) return "bg-foreground text-background";
  return "bg-muted text-foreground";
}

function DragLab() {
  const terminal = isTerminal();
  const items = signal<string[]>([...DRAG_SEED]);
  const marker = signal<{ index: number; before: boolean } | null>(null);
  const landed = signal<{ id: string; index: number } | null>(null);
  const age = signal(99);
  const beat = signal(true);
  let dropTimer: Timer | null = null;
  let blinkTimer: Timer | null = null;

  const clearMarker = () => {
    marker.set(null);
    blinkTimer = stop(blinkTimer);
    beat.set(true);
  };

  const aim = (index: number, before: boolean) => {
    marker.set({ index, before });
    if (reduceMotion() || blinkTimer) return;
    beat.set(true);
    blinkTimer = stepper(() => {
      if (marker() === null) {
        blinkTimer = null;
        return true;
      }
      beat.update((value) => !value);
      return false;
    }, BLINK);
  };

  const dropAt = (index: number, before: boolean, value: unknown) => {
    clearMarker();
    if (typeof value !== "string") return;
    const current = items();
    const from = current.indexOf(value);
    if (from < 0) return;
    let slot = before ? index : index + 1;
    if (slot > from) slot -= 1;
    slot = clamp(slot, 0, current.length - 1);
    if (slot === from) return;
    const next = [...current];
    next.splice(from, 1);
    next.splice(slot, 0, value);
    items.set(next);
    landed.set({ id: value, index: slot });
    dropTimer = stop(dropTimer);
    if (reduceMotion()) {
      age.set(99);
      return;
    }
    age.set(0);
    dropTimer = stepper(() => {
      age.update((value) => value + 1);
      if (age() >= DRAG_RAMP) {
        age.set(99);
        dropTimer = null;
        return true;
      }
      return false;
    });
  };

  const nudge = (index: number, delta: number) => {
    const target = index + delta;
    if (target < 0 || target >= items().length) return;
    dropAt(target, delta < 0, items()[index]);
  };

  const reset = () => {
    dropTimer = stop(dropTimer);
    clearMarker();
    items.set([...DRAG_SEED]);
    landed.set(null);
    age.set(99);
  };

  cleanup(() => {
    dropTimer = stop(dropTimer);
    blinkTimer = stop(blinkTimer);
  });

  const status = () => {
    const aimAt = marker();
    if (aimAt) {
      return `drop ${aimAt.before ? "before" : "after"} slot ${String(aimAt.index + 1).padStart(2, "0")}`;
    }
    const hit = landed();
    if (hit) return `dropped ${hit.id} → slot ${String(hit.index + 1).padStart(2, "0")}`;
    return "drag a row to reorder";
  };

  return (
    <Panel title="Drag">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class="border border-border bg-background">
          {items().map((label, index) => (
            <View
              class={`relative ${terminal ? "h-7 px-2 gap-2" : "h-9 px-3 gap-3"} flex-row items-center data-dragging:border-dashed data-dragging:border-primary data-dragging:bg-secondary data-dragging:text-muted-foreground ${
                landed()?.index === index && glowRow(age())
                  ? `border-b border-border ${glowRow(age())}`
                  : "border-b border-border bg-card text-foreground"
              }`}
              accessibilityLabel={`Row ${label}`}
              accessibilityHint="Drag to reorder"
              dragValue={label}
              dragPreview={
                <View class="flex-row items-center gap-2 border border-primary bg-background px-2 py-1 text-foreground">
                  <Text class="font-mono text-xs text-muted-foreground">⠿</Text>
                  <Text class="font-mono text-[11px] font-bold text-muted-foreground">
                    {String(index + 1).padStart(2, "0")}
                  </Text>
                  <Text class="font-mono text-xs font-bold">{label}</Text>
                </View>
              }
              canDrop={(value) => value !== label && typeof value === "string" && items().includes(value)}
              onDragEnter={() => aim(index, true)}
              onDragOver={(event) => aim(index, event.y < event.height / 2)}
              onDragLeave={() => {
                if (marker()?.index === index) clearMarker();
              }}
              onDrop={(event) => dropAt(index, event.y < event.height / 2, event.value)}
            >
              <Text
                class={`font-mono text-xs ${
                  landed()?.index === index && age() === 0
                    ? "text-primary-foreground"
                    : landed()?.index === index && age() <= 2
                      ? "text-background"
                      : "text-muted-foreground"
                }`}
              >
                ⠿
              </Text>
              <Text
                class={`w-6 font-mono text-[11px] tabular-nums ${
                  landed()?.index === index && age() === 0
                    ? "text-primary-foreground"
                    : landed()?.index === index && age() <= 2
                      ? "text-background"
                      : "text-muted-foreground"
                }`}
              >
                {String(index + 1).padStart(2, "0")}
              </Text>
              <Text class="flex-1 font-mono text-xs">{label}</Text>
              <View
                class={`${terminal ? "flex h-6 w-4" : "flex size-5"} items-center justify-center ${
                  index === 0
                    ? "text-muted-foreground opacity-30"
                    : "cursor-pointer border border-transparent text-muted-foreground hover:border-border hover:bg-card hover:text-foreground"
                }`}
                role="button"
                accessibilityLabel={`Move ${label} up`}
                onPress={() => nudge(index, -1)}
              >
                <Text class="font-mono text-[11px]">▲</Text>
              </View>
              <View
                class={`${terminal ? "flex h-6 w-4" : "flex size-5"} items-center justify-center ${
                  index === items().length - 1
                    ? "text-muted-foreground opacity-30"
                    : "cursor-pointer border border-transparent text-muted-foreground hover:border-border hover:bg-card hover:text-foreground"
                }`}
                role="button"
                accessibilityLabel={`Move ${label} down`}
                onPress={() => nudge(index, 1)}
              >
                <Text class="font-mono text-[11px]">▼</Text>
              </View>
              {marker()?.index === index && marker()?.before ? (
                <View
                  class={`pointer-events-none absolute left-0 right-0 top-0 ${terminal ? "h-1" : "h-[2px]"} ${
                    beat() || reduceMotion() ? "bg-primary" : "bg-transparent"
                  }`}
                />
              ) : null}
              {marker()?.index === index && marker()?.before === false ? (
                <View
                  class={`pointer-events-none absolute left-0 right-0 bottom-0 ${terminal ? "h-1" : "h-[2px]"} ${
                    beat() || reduceMotion() ? "bg-primary" : "bg-transparent"
                  }`}
                />
              ) : null}
            </View>
          ))}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Drag a row onto another: a line blinks at the drop slot on the slow clock, the order cuts at once, and the moved row keeps a ${DRAG_RAMP}-tick afterglow. The arrows are the same move without a pointer.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-[11px] text-muted-foreground">{status()}</Text>
            <Button label="Reset order" size={terminal ? "xs" : "sm"} variant="outline" onPress={reset} />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 14 Patch ───────────────────────────────────────────────────────────────

const PATCH_OLD = [
  "const tick = 45;",
  "const ramp = [hot, ink];",
  "const rows = data.map(r => r);",
  "return { ramp, rows };",
];
const PATCH_NEW = [
  "const tick = 45;",
  "const ramp = [hot, ink, rest];",
  "const rows = data.map((r, i) => i);",
  "return { ramp, rows, tick };",
];
const PATCH_CHANGED = [1, 2, 3];
const PATCH_RAMP = 5;
const PATCH_END = PATCH_CHANGED.length + PATCH_RAMP;

function PatchLab() {
  const terminal = isTerminal();
  const applied = signal(false);
  const wave = signal(99);
  const copied = signal(false);
  let waveTimer: Timer | null = null;
  let copyTimer: Timer | null = null;

  const flip = (next: boolean) => {
    applied.set(next);
    waveTimer = stop(waveTimer);
    if (reduceMotion()) {
      wave.set(99);
      return;
    }
    wave.set(0);
    waveTimer = stepper(() => {
      wave.update((value) => value + 1);
      if (wave() >= PATCH_END) {
        wave.set(99);
        waveTimer = null;
        return true;
      }
      return false;
    });
  };

  const copy = () => {
    copied.set(true);
    copyTimer = stop(copyTimer);
    if (reduceMotion()) return;
    copyTimer = stepper(() => {
      copied.set(false);
      copyTimer = null;
      return true;
    }, BLINK);
  };

  cleanup(() => {
    waveTimer = stop(waveTimer);
    copyTimer = stop(copyTimer);
  });

  const orderOf = (index: number) => PATCH_CHANGED.indexOf(index);
  const ageOf = (index: number) => {
    const order = orderOf(index);
    if (order < 0 || wave() > PATCH_END) return 99;
    return wave() - order;
  };
  const updated = (index: number) => {
    if (orderOf(index) < 0 || wave() > PATCH_END) return true;
    return wave() - orderOf(index) >= 0;
  };

  const rowClass = (index: number) => {
    const age = ageOf(index);
    if (age < 0 || age >= PATCH_RAMP) return "bg-background text-foreground";
    if (age === 0) return "bg-primary text-primary-foreground";
    if (age <= 2) return "bg-foreground text-background";
    return "bg-muted text-foreground";
  };

  const lineTone = (index: number) => {
    const age = ageOf(index);
    if (age === 0) return "text-primary-foreground";
    if (age > 0 && age <= 2) return "text-background";
    return "text-muted-foreground";
  };

  const lineText = (index: number) => {
    const target = applied() ? PATCH_NEW : PATCH_OLD;
    const source = applied() ? PATCH_OLD : PATCH_NEW;
    return updated(index) ? target[index] : source[index];
  };

  return (
    <Panel title="Patch">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class="border border-border bg-background">
          <View class={`${terminal ? "h-6 px-2" : "h-8 px-3"} flex-row items-center justify-between border-b border-border`}>
            <Text class="font-mono text-[11px] text-muted-foreground">motion.ts</Text>
            <View
              class={`h-6 cursor-pointer flex-row items-center px-2 ${
                copied()
                  ? "bg-primary text-primary-foreground"
                  : "border border-border bg-card text-foreground"
              }`}
              role="button"
              accessibilityLabel="Copy patch"
              onPress={copy}
            >
              <Text class="font-mono text-[11px] font-bold">{copied() ? "✓ COPIED" : "COPY"}</Text>
            </View>
          </View>
          {PATCH_OLD.map((_, index) => (
            <View class={`${terminal ? "h-6 px-2" : "h-7 px-3"} flex-row items-center gap-2 ${rowClass(index)}`}>
              <Text class={`w-4 font-mono text-[11px] ${lineTone(index)}`}>
                {orderOf(index) < 0 ? " " : applied() ? "+" : "~"}
              </Text>
              <Text class={`w-4 font-mono text-[11px] tabular-nums ${lineTone(index)}`}>
                {index + 1}
              </Text>
              <Text class="font-mono text-[11px]">{lineText(index)}</Text>
            </View>
          ))}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`A patch flips its changed lines as the wave reaches them, one line per tick, and leaves the same ${PATCH_RAMP}-tick afterglow. Copy answers with a glyph receipt for one blink.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-[11px] text-muted-foreground">
              {applied() ? "patched · 3 lines changed" : "original · 0 lines changed"}
            </Text>
            <Button
              label={applied() ? "Revert" : "Apply patch"}
              size={terminal ? "xs" : "sm"}
              onPress={() => flip(!applied())}
            />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── 15 Sort ────────────────────────────────────────────────────────────────

type SortKey = "name" | "tokens";
type SortRow = { name: string; state: string; tokens: number };

const SORT_ROWS: SortRow[] = [
  { name: "plan", state: "OK", tokens: 1204 },
  { name: "search", state: "OK", tokens: 3912 },
  { name: "edit", state: "ERR", tokens: 2480 },
  { name: "test", state: "—", tokens: 0 },
  { name: "ship", state: "OK", tokens: 8766 },
];
const SORT_RAMP = 5;

function SortLab() {
  const terminal = isTerminal();
  const key = signal<SortKey>("name");
  const dir = signal<"asc" | "desc">("asc");
  const onlyErrors = signal(false);
  const wave = signal(99);
  let timer: Timer | null = null;

  const run = () => {
    timer = stop(timer);
    if (reduceMotion()) {
      wave.set(99);
      return;
    }
    wave.set(0);
    timer = stepper(() => {
      wave.update((value) => value + 1);
      if (wave() >= SORT_ROWS.length + SORT_RAMP) {
        wave.set(99);
        timer = null;
        return true;
      }
      return false;
    });
  };

  cleanup(() => {
    timer = stop(timer);
  });

  const rows = () => {
    const list = SORT_ROWS.filter((row) => !onlyErrors() || row.state === "ERR");
    return [...list].sort((a, b) => {
      const order = key() === "name" ? a.name.localeCompare(b.name) : a.tokens - b.tokens;
      return dir() === "asc" ? order : -order;
    });
  };

  const sortBy = (next: SortKey) => {
    if (key() === next) {
      dir.update((value) => (value === "asc" ? "desc" : "asc"));
    } else {
      key.set(next);
      dir.set("asc");
    }
    run();
  };

  const toggleFilter = () => {
    onlyErrors.update((value) => !value);
    run();
  };

  const ageOf = (index: number) => {
    const step = wave();
    return step > 50 ? 99 : step - index;
  };

  const rowClass = (index: number) => {
    const age = ageOf(index);
    if (age < 0 || age >= SORT_RAMP) return "bg-card text-foreground";
    if (age === 0) return "bg-primary text-primary-foreground";
    if (age <= 2) return "bg-foreground text-background";
    return "bg-muted text-foreground";
  };

  const mutedOnRow = (index: number) => {
    const age = ageOf(index);
    if (age >= 0 && age <= 2) return age === 0 ? "text-primary-foreground" : "text-background";
    return "text-muted-foreground";
  };

  const headerClass = (active: boolean) =>
    `cursor-pointer px-2 py-1 font-mono text-[11px] font-bold ${
      active ? "text-foreground" : "text-muted-foreground"
    }`;

  const indicator = (name: SortKey) =>
    key() === name ? (dir() === "asc" ? " ▲" : " ▼") : "";
  const count = () => rows().length;

  return (
    <Panel title="Sort">
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View class="border border-border bg-background">
          <View class={`${terminal ? "h-6 px-2" : "h-8 px-3"} flex-row items-center border-b border-border`}>
            <View
              class="flex-1"
              role="button"
              accessibilityLabel="Sort by name"
              onPress={() => sortBy("name")}
            >
              <Text class={headerClass(key() === "name")}>{`AGENT${indicator("name")}`}</Text>
            </View>
            <Text class="w-16 px-2 font-mono text-[11px] font-bold text-muted-foreground">STATE</Text>
            <View
              class="w-20 items-end"
              role="button"
              accessibilityLabel="Sort by tokens"
              onPress={() => sortBy("tokens")}
            >
              <Text class={headerClass(key() === "tokens")}>{`TOKENS${indicator("tokens")}`}</Text>
            </View>
          </View>
          {rows().map((row, index) => (
            <View class={`${terminal ? "h-6 px-2" : "h-8 px-3"} flex-row items-center border-b border-border ${rowClass(index)}`}>
              <Text class="flex-1 font-mono text-xs">{row.name}</Text>
              <Text class={`w-16 px-2 font-mono text-xs ${mutedOnRow(index)}`}>{row.state}</Text>
              <Text class={`w-20 text-right font-mono text-xs tabular-nums ${mutedOnRow(index)}`}>
                {row.tokens.toLocaleString("en-US")}
              </Text>
            </View>
          ))}
        </View>
        <View class={terminal ? "flex-col gap-2" : "flex-row flex-wrap items-center justify-between gap-3"}>
          <Text class={terminal ? "font-mono text-[11px] text-muted-foreground" : "min-w-[220px] flex-1 font-mono text-[11px] text-muted-foreground"}>
            {`Sorting or filtering never slides rows: the table cuts to its new order, then a scan confirms it from the top down, one row per tick. The old order is gone in one frame.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`sorted by ${key()} ${dir()} · ${count()} ${count() === 1 ? "row" : "rows"}`}
            </Text>
            <Button
              label={onlyErrors() ? "Show all" : "Errors only"}
              size={terminal ? "xs" : "sm"}
              variant={onlyErrors() ? "default" : "outline"}
              onPress={toggleFilter}
            />
          </View>
        </View>
      </View>
    </Panel>
  );
}

// ── Directions ─────────────────────────────────────────────────────────────

const DIR_ROWS = ["Plan", "Search", "Edit"];

function LabButton(props: { label: string; onPress: () => void; class?: string }) {
  return (
    <View
      class={`inline-flex h-7 cursor-pointer items-center justify-center border border-border bg-card px-2 font-mono text-[11px] font-bold text-foreground hover:border-foreground hover:bg-secondary active:translate-y-px ${props.class ?? ""}`}
      role="button"
      accessibilityLabel={props.label}
      onPress={props.onPress}
    >
      <Text>{props.label}</Text>
    </View>
  );
}

function MenuRows() {
  return (
    <View class="flex-col p-1">
      {DIR_ROWS.map((label) => (
        <View class="px-2 py-1.5 font-mono text-xs font-bold text-foreground">
          <Text>{label}</Text>
        </View>
      ))}
    </View>
  );
}

function NaturalDirection() {
  const terminal = isTerminal();
  const menu = signal(false);
  const menuT = signal(0);
  const dialog = signal(false);
  const dialogT = signal(0);
  const reading = signal("042.7");
  let menuTimer: Timer | null = null;
  let dialogTimer: Timer | null = null;
  cleanup(() => {
    menuTimer = stop(menuTimer);
    dialogTimer = stop(dialogTimer);
  });
  const easeOut = (t: number) => 1 - Math.pow(1 - t, 3);
  const tween = (
    current: () => number,
    set: (value: number) => void,
    target: number,
    duration: number,
    keep: (timer: Timer | null) => void,
  ) => {
    if (reduceMotion()) {
      set(target);
      keep(null);
      return;
    }
    const from = current();
    let elapsed = 0;
    const timer = setInterval(() => {
      elapsed += 16;
      const t = Math.min(1, elapsed / duration);
      set(from + (target - from) * easeOut(t));
      if (t >= 1) {
        clearInterval(timer);
        keep(null);
      }
    }, 16);
    keep(timer);
  };
  const toggleMenu = () => {
    const next = !menu();
    menu.set(next);
    menuTimer = stop(menuTimer);
    tween(menuT, menuT.set, next ? 1 : 0, 140, (timer) => {
      menuTimer = timer;
    });
  };
  const toggleDialog = () => {
    const next = !dialog();
    dialog.set(next);
    dialogTimer = stop(dialogTimer);
    tween(dialogT, dialogT.set, next ? 1 : 0, 160, (timer) => {
      dialogTimer = timer;
    });
  };
  const menuStyle = () => {
    const t = menuT();
    return {
      opacity: t,
      transform: `translateY(${-4 * (1 - t)}px) scale(${0.97 + 0.03 * t})`,
      transformOrigin: "top left",
    };
  };
  const backdropStyle = () => ({
    opacity: dialogT(),
  });
  const panelStyle = () => {
    const t = dialogT();
    return {
      opacity: t,
      transform: `translateY(${8 * (1 - t)}px) scale(${0.96 + 0.04 * t})`,
    };
  };
  return (
    <Panel title="Natural" class={terminal ? "flex-1" : "min-w-[280px] flex-1"}>
      <View class={terminal ? "gap-2" : "gap-4"}>
        <View
          class={
            terminal
              ? "relative h-[192px] overflow-hidden border border-border bg-background p-2"
              : "relative h-[230px] overflow-hidden border border-border bg-background p-4"
          }
        >
          <View class="flex-row flex-wrap items-center gap-2">
            <LabButton label="Menu ▾" onPress={toggleMenu} />
            <LabButton label="Dialog" onPress={toggleDialog} />
            <LabButton
              label="Value"
              onPress={() => reading.set(reading() === "042.7" ? "071.3" : "042.7")}
            />
          </View>
          <View class={`${terminal ? "mt-2" : "mt-4"} flex-row items-center gap-2`}>
            <Text class="font-mono text-[11px] text-muted-foreground">reading</Text>
            <Text class="font-mono text-sm font-bold tabular-nums text-foreground">
              {reading()}
            </Text>
          </View>
          <View
            class={`absolute ${terminal ? "left-2 top-10 w-[112px]" : "left-4 top-12 w-36"} border border-border bg-popover focus:bg-muted focus:text-foreground ${
              menu() ? "" : "pointer-events-none"
            }`}
            style={menuStyle()}
          >
            <MenuRows />
          </View>
          <View class={`absolute inset-0 ${dialog() ? "" : "pointer-events-none"}`}>
            <View
              class="absolute inset-0 bg-muted-foreground/50"
              style={backdropStyle()}
              onPress={() => {
                if (dialog()) toggleDialog();
              }}
            />
            <View class="absolute inset-0 flex items-center justify-center">
              <View
                class={`${terminal ? "w-[160px] p-2" : "w-[200px] p-3"} gap-3 border border-border bg-card ${
                  dialog() ? "" : "pointer-events-none"
                }`}
                style={panelStyle()}
              >
                <Text class="font-mono text-xs font-bold text-foreground">
                  Deploy release?
                </Text>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  It comes from its button, with a quiet backdrop.
                </Text>
                <LabButton label="Close" onPress={() => { if (dialog()) toggleDialog(); }} />
              </View>
            </View>
          </View>
        </View>
        <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
          Menus ease out from their button, windows settle in, the backdrop just dims. Closest to common apps.
        </Text>
      </View>
    </Panel>
  );
}

function Directions() {
  return (
    <View class={pairClass()}>
      <NaturalDirection />
    </View>
  );
}

// ── Page ───────────────────────────────────────────────────────────────────

export function Motion() {
  return (
    <View class={isTerminal() ? "gap-6" : "gap-10"}>
      <Manifesto />

      <Section
        index="00"
        title="Directions"
        description="The baseline direction: fast eased openings and a quiet backdrop, closest to common apps."
      >
        <Directions />
      </Section>

      <Section
        index="01"
        title="Propagation"
        description="A wave leaves the cell you touched and crosses the field on the lattice clock."
      >
        <Pond />
      </Section>

      <Section
        index="02"
        title="Afterglow"
        description="A changed value is hot for two ticks, inverse for two, shaded for two. You can see what just changed."
      >
        <Afterglow />
      </Section>

      <Section
        index="03"
        title="Bloom"
        description="A commit grows out of the centre of its well instead of appearing."
      >
        <Bloom />
      </Section>

      <Section
        index="04"
        title="Ripple"
        description="A key lights from the press point. Where there is no room for cells, the border inks around the edge."
      >
        <View class={pairClass()}>
          <RippleKey />
          <EdgeTrace />
        </View>
      </Section>

      <Section
        index="05"
        title="Scramble lock"
        description="A write head rewrites a readout column by column and leaves a receipt."
      >
        <ScrambleLock />
      </Section>

      <Section
        index="06"
        title="Print"
        description="Surfaces do not fade in. A frame is inked along its perimeter, then its rows print."
      >
        <View class={pairClass()}>
          <PrintFrame />
          <PrintRows />
        </View>
      </Section>

      <Section
        index="07"
        title="Plot"
        description="Bars climb one cell per tick and the line is drawn across; the previous value lingers as shade."
      >
        <PlotLab />
      </Section>

      <Section
        index="08"
        title="Density"
        description="There is no opacity here. A placeholder is a dot pattern, a reveal thins it, a scrim is made of it."
      >
        <View class={pairClass()}>
          <Dissolve />
          <Scrim />
        </View>
      </Section>

      <Section
        index="09"
        title="Detent"
        description="Controls have positions, not transitions: the thumb snaps, an invalid field steps aside."
      >
        <View class={pairClass()}>
          <DetentSlider />
          <Shake />
        </View>
      </Section>

      <Section
        index="10"
        title="Sweep"
        description="A range fills from its first day to its last, in reading order."
      >
        <Sweep />
      </Section>

      <Section
        index="11"
        title="Receipt"
        description="A toast shows its own remaining life as cells."
      >
        <Receipt />
      </Section>

      <Section
        index="12"
        title="Stream"
        description="Text arrives on the tick behind a hard-cut cursor."
      >
        <Stream />
      </Section>

      <Section
        index="13"
        title="Drag"
        description="A dragged row is the one thing that may follow the pointer: the drop slot blinks, the order cuts at once and the landing keeps a short afterglow."
      >
        <DragLab />
      </Section>

      <Section
        index="14"
        title="Patch"
        description="A changed line flips as the wave reaches it; a copy action answers with a glyph receipt."
      >
        <PatchLab />
      </Section>

      <Section
        index="15"
        title="Sort"
        description="A reordered table snaps, then confirms itself with a top-down scan."
      >
        <SortLab />
      </Section>
    </View>
  );
}
