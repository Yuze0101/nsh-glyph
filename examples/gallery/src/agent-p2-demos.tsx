import type { JSX } from "nsh";
import { platform, signal, Text, View } from "nsh";
import {
  AnnotatedScreenshot,
  BrowserBar,
  Button,
  ChecksList,
  DensitySwitch,
  HistorySearchPopover,
  Kbd,
  LayoutSwitcher,
  ShortcutRecorder,
  VoiceButton,
  type CheckItem,
  type DensityLevel,
  type HistoryEntry,
  type LayoutMode,
  type PreviewWidth,
  type ScreenshotAnnotation,
  type ShortcutPlatform,
  type VoiceActivation,
  type VoiceStatus,
} from "nsh-glyph";
import siteIcon from "../icon.png";
import { Mono } from "./ui";

function Section(props: { title: string; note: string; children: JSX.Element }) {
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-1" : "w-full gap-2.5"}>
      <View class="flex-row flex-wrap items-baseline justify-between gap-2">
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} font-semibold text-foreground`}>{props.title}</Text>
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} text-muted-foreground`}>{props.note}</Text>
      </View>
      <View class={terminal ? "w-full gap-2 border border-border bg-card p-2" : "w-full gap-3 border border-border bg-card p-4"}>{props.children}</View>
    </View>
  );
}

function Cell(props: { label: string; note?: string; children: JSX.Element }) {
  const terminal = platform.idiom === "terminal";
  return (
    <View
      class={
        terminal
          ? "min-w-0 w-full gap-1.5 border border-border bg-card p-2"
          : "min-w-0 flex-1 gap-2 border border-border bg-card p-4"
      }
    >
      <View class="flex-row items-baseline justify-between gap-2">
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} font-medium text-muted-foreground`}>{props.label}</Text>
        {props.note ? (
          <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} text-muted-foreground`}>{props.note}</Text>
        ) : null}
      </View>
      <View class={`w-full ${terminal ? "gap-1.5" : "gap-2"}`}>{props.children}</View>
    </View>
  );
}

const glyphHistory: HistoryEntry[] = [
  { id: "h1", text: "cargo test --all-targets", time: "14:02" },
  { id: "h2", text: "cargo fmt --check", time: "13:41" },
  { id: "h3", text: "git diff --stat origin/main", time: "12:58" },
  { id: "h4", text: "rg -n \"ToggleGroup\" src/ui", time: "11:20" },
  { id: "h5", text: "cargo clippy --all-targets -- -D warnings", time: "10:44" },
  { id: "h6", text: "nsh check examples/gallery", time: "09:32" },
  { id: "h7", text: "explain the Tabs overflow registry", time: "09:05" },
  { id: "h8", text: "add a unit test for budget formatting", time: "08:51" },
  { id: "h9", text: "why does cargo package fail on wasm", time: "Yesterday" },
  { id: "h10", text: "update the P2 component checklist", time: "Yesterday" },
];

const dotCodeHistory: HistoryEntry[] = [
  { id: "d1", text: "cargo test -p dot-code-ui", time: "13:12" },
  { id: "d2", text: "run the inspector screenshot smoke", time: "11:48" },
  { id: "d3", text: "wire the worktree badge popover", time: "09:26" },
];

// HistorySearchPopover
export function HistorySearchPopoverDemo() {
  const draft = signal("Refactor the tabs overflow menu");
  const original = signal(draft());
  const open = signal(true);
  const query = signal("");
  const project = signal<"nsh-glyph" | "dot-code">("nsh-glyph");
  const entries = signal<HistoryEntry[]>(glyphHistory);
  const anchor = signal<any>(null);
  const log = signal("HISTORY / open · nsh-glyph · 10 entries");
  const restoredNotice = signal(false);
  const entriesNow = () => (project() === "nsh-glyph" ? entries() : dotCodeHistory);
  const openHistory = (nextQuery: string) => {
    original.set(draft());
    query.set(nextQuery);
    open.set(true);
    log.set(`OPEN / ${project()} · query "${nextQuery || "all"}"`);
  };
  return (
    <View class="w-full gap-4">
      <Section title="Composer history search" note="Enter fills only · Esc restores original · per-project entries">
        <View class="w-full max-w-[680px] gap-2">
          <View class="w-full gap-2">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <Text class="font-mono text-[11px] font-bold tracking-wide text-muted-foreground">
                {`COMPOSER / ${project()}`}
              </Text>
              <View class="flex-row flex-wrap items-center gap-1">
                <Kbd label="Ctrl" />
                <Kbd label="R" />
                <Text class="font-mono text-[11px] text-muted-foreground">history</Text>
              </View>
            </View>
            <View
              ref={(node) => {
                anchor.set(node);
              }}
              class="min-h-[64px] w-full gap-1 border border-input bg-card px-3 py-2"
            >
              <Text class="font-mono text-xs text-foreground">{`> ${draft()}_`}</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                Enter sends · search history fills without sending
              </Text>
            </View>
          </View>
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Search history"
              size="xs"
              onPress={() => openHistory("")}
            />
            <Button
              label="Search 'cargo'"
              size="xs"
              variant="outline"
              onPress={() => openHistory("cargo")}
            />
            <Button
              label="No matches ('zzzz')"
              size="xs"
              variant="outline"
              onPress={() => openHistory("zzzz")}
            />
            <Button
              label={`Project: ${project()}`}
              size="xs"
              variant="ghost"
              onPress={() => {
                const next = project() === "nsh-glyph" ? "dot-code" : "nsh-glyph";
                project.set(next);
                entries.set(next === "nsh-glyph" ? glyphHistory : dotCodeHistory);
                query.set("");
                open.set(true);
                log.set(`PROJECT / ${next} · isolated entries`);
              }}
            />
            <Button
              label={entriesNow().length === 0 ? "Restore history" : "Clear history"}
              size="xs"
              variant="ghost"
              onPress={() => {
                if (entriesNow().length === 0) {
                  entries.set(project() === "nsh-glyph" ? glyphHistory : dotCodeHistory);
                  log.set("RESTORE / history entries returned");
                } else {
                  entries.set([]);
                  open.set(false);
                  log.set("CLEAR / no history → popover stays closed, no space");
                }
              }}
            />
          </View>
          <View class="min-h-[360px] w-full">
            <HistorySearchPopover
              open={open() && anchor() !== null}
              anchor={anchor()}
              entries={entriesNow()}
              original={original()}
              project={project()}
              query={query()}
              accessibilityLabel="History search query"
              onQueryChange={(event) => {
                query.set(event.query);
                log.set(`QUERY / "${event.query}"`);
              }}
              onSelect={(event) => {
                draft.set(event.text);
                open.set(false);
                log.set(`FILL / "${event.text}" · not sent`);
              }}
              onRestore={(event) => {
                restoredNotice.set(true);
                draft.set(event.original);
                open.set(false);
                log.set(`ESC / restored "${event.original}"`);
              }}
              onOpenChange={(event) => {
                if (!event.open) {
                  open.set(false);
                  if (restoredNotice()) {
                    restoredNotice.set(false);
                    return;
                  }
                  log.set(`CLOSE / dismissed · draft "${draft()}"`);
                }
              }}
            />
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="No history" note="Never opens, occupies no space">
          <View class="min-h-[52px] w-full items-center justify-center border border-dashed border-border bg-background px-2">
            <Text class="font-mono text-[11px] text-muted-foreground">
              0 entries → the popover does not mount
            </Text>
          </View>
          <HistorySearchPopover open entries={[]} query="" />
        </Cell>
        <Cell label="Selection" note="↑↓ moves · 1/N updates · highlights stay bold">
          <View class="w-full gap-1">
            <Text class="font-mono text-xs text-foreground">› cargo test --all-targets</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              Leading › marks the selected row; matched text is bold, underlined and inverted.
            </Text>
          </View>
        </Cell>
      </View>
    </View>
  );
}

// VoiceButton
export function VoiceButtonDemo() {
  const status = signal<VoiceStatus>("idle");
  const reason = signal<string | null>(null);
  const draft = signal("");
  const log = signal("VOICE / idle · no microphone attached");
  const start = () => {
    status.set("recording");
    reason.set(null);
    log.set("START / recording · host would open the microphone");
  };
  const stop = () => {
    status.set("transcribing");
    log.set("STOP / transcribing…");
    setTimeout(() => {
      status.set("complete");
      draft.set("Please update the tabs overflow menu.");
      log.set("TRANSCRIPT / filled into composer, not sent");
      setTimeout(() => {
        status.set("idle");
        log.set("READY / idle again");
      }, 1600);
    }, 1200);
  };
  const cancel = () => {
    status.set("idle");
    reason.set(null);
    log.set("CANCEL / no residue");
  };
  const retry = () => {
    status.set("idle");
    reason.set(null);
    log.set("RETRY / ready");
  };
  const holdStatus = signal<VoiceStatus>("idle");
  return (
    <View class="w-full gap-4">
      <Section title="Local voice state machine" note="Toggle · simulated transcription · no real recording">
        <View class="w-full max-w-[680px] gap-3">
          <View class="min-h-[56px] w-full gap-1 border border-border bg-background px-3 py-2">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">COMPOSER DRAFT</Text>
            <Text class="font-mono text-xs text-foreground">
              {draft() ? `> ${draft()}_` : "> (empty)"}
            </Text>
          </View>
          <VoiceButton
            status={status()}
            activation="toggle"
            reason={reason()}
            accessibilityLabel="Voice input state machine"
            onStart={start}
            onStop={stop}
            onCancel={cancel}
            onRetry={retry}
          />
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Idle / toggle" note="Click to speak">
          <VoiceButton status="idle" activation="toggle" />
        </Cell>
        <Cell label="Idle / hold" note="Muted hint">
          <VoiceButton
            status={holdStatus()}
            activation="hold"
            onStart={() => holdStatus.set("recording")}
            onStop={() => holdStatus.set("transcribing")}
            onCancel={() => holdStatus.set("idle")}
          />
        </Cell>
        <Cell label="Recording" note="Static levels + timer + one pulse">
          <VoiceButton
            status="recording"
            elapsedMs={7000}
            levels={[0.25, 0.62, 0.4, 0.88, 0.5, 1.0, 0.42, 0.72, 0.3, 0.55]}
          />
        </Cell>
        <Cell label="Recording / mock wave" note="No levels · static bars + one pulse">
          <VoiceButton status="recording" elapsedMs={7000} />
        </Cell>
        <Cell label="Transcribing" note="[~] + Cancel">
          <VoiceButton status="transcribing" />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Complete" note="[OK] text backfill">
          <VoiceButton status="complete" />
        </Cell>
        <Cell label="Error" note="Reason + retry">
          <VoiceButton status="error" reason="Transcription service timed out" />
        </Cell>
        <Cell label="Busy" note="Disabled host state">
          <VoiceButton status="busy" reason="Another recording is in progress" />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Unavailable" note="No fake microphone button">
          <VoiceButton status="unavailable" reason="No microphone detected" />
        </Cell>
        <Cell label="Permission denied" note="Grey + concrete reason">
          <VoiceButton status="unavailable" reason="Microphone permission not granted" />
        </Cell>
        <Cell label="Host disabled" note="Reason stays visible">
          <VoiceButton disabled disabledReason="Host does not provide voice input" />
        </Cell>
      </View>
    </View>
  );
}

// ChecksList
const failedLog = [
  "running 42 tests",
  "test ui::tabs::orders_children ... ok",
  "test ui::tabs::closes_selected ... ok",
  "test ui::tabs::overflow_menu ... ok",
  "test ui::tabs::reorders_on_alt_arrows ... ok",
  "test ui::tabs::keeps_view_memory ... FAILED",
  "test ui::tabs::limits_at_twelve ... FAILED",
  "thread 'ui::tabs::keeps_view_memory' panicked at src/ui/navigation/tabs.rs:412",
  "assertion `left == right` failed",
  "  left: Some(\"preview\")",
  " right: Some(\"source\")",
  "failures:",
  "    ui::tabs::keeps_view_memory",
  "    ui::tabs::limits_at_twelve",
];

const initialChecks = (): CheckItem[] => [
  { id: "fmt", name: "fmt", status: "passed", duration: "0.4s", log: ["cargo fmt --check", "Checked 42 files"] },
  { id: "clippy", name: "clippy", status: "passed", duration: "1.8s" },
  {
    id: "test",
    name: "test",
    status: "failed",
    duration: "7.1s",
    reason: "2 tests failed in ui::tabs",
    log: failedLog,
  },
  { id: "lint", name: "lint", status: "waiting" },
  { id: "e2e", name: "e2e", status: "skipped", reason: "Requires network access", duration: "0.0s" },
];

// ChecksList
export function ChecksListDemo() {
  const checks = signal<CheckItem[]>(initialChecks());
  const log = signal("CHECKS / 2 passed · 1 failed · 1 waiting · 1 skipped");
  const reset = () => {
    checks.set(initialChecks());
    log.set("RESET / initial matrix");
  };
  return (
    <View class="w-full gap-4">
      <Section title="Checks" note="Failures open the log tail · Rerun and Open log are host callbacks">
        <View class="w-full max-w-[720px] gap-3">
          <ChecksList
            title="Checks"
            checks={checks()}
            onRerun={(event) => {
              log.set(`RERUN / ${event.id} · waiting`);
              checks.set(
                checks().map((check) =>
                  check.id === event.id ? { ...check, status: "waiting", reason: null } : check,
                ),
              );
              setTimeout(() => {
                checks.set(
                  checks().map((check) =>
                    check.id === event.id
                      ? { ...check, status: "passed", duration: "1.4s", reason: null }
                      : check,
                  ),
                );
                log.set(`RERUN / ${event.id} passed in 1.4s`);
              }, 900);
            }}
            onOpenLog={(event) => log.set(`OPEN LOG / ${event.id} · host opens the full output`)}
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Run all"
              size="xs"
              variant="outline"
              onPress={() => {
                checks.set(checks().map((check) => ({ ...check, status: "waiting", reason: null })));
                log.set("RUN ALL / 5 waiting");
                setTimeout(() => {
                  checks.set(
                    checks().map((check, index) => ({
                      ...check,
                      status: "passed",
                      duration: `${(0.4 + index * 0.3).toFixed(1)}s`,
                      reason: null,
                    })),
                  );
                  log.set("RUN ALL / [OK] 5 checks passed");
                }, 1200);
              }}
            />
            <Button label="Reset matrix" size="xs" variant="ghost" onPress={reset} />
            <Button
              label="Make clippy fail"
              size="xs"
              variant="ghost"
              onPress={() => {
                checks.set(
                  checks().map((check) =>
                    check.id === "clippy"
                      ? {
                          ...check,
                          status: "failed",
                          reason: "unused import in layout_switcher.rs",
                          log: [
                            "warning: unused import",
                            " --> src/ui/agent/layout_switcher.rs:4:5",
                            "error: could not compile `nsh-glyph`",
                          ],
                        }
                      : check,
                  ),
                );
                log.set("CLIPPY / failed · auto-expanded tail");
              }}
            />
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Running" note="Top summary 2/5 passed">
          <ChecksList checks={initialChecks()} />
        </Cell>
        <Cell label="All passed" note="Single [OK] line">
          <ChecksList
            checks={[
              { id: "a", name: "fmt", status: "passed", duration: "0.4s" },
              { id: "b", name: "clippy", status: "passed", duration: "1.8s" },
              { id: "c", name: "test", status: "passed", duration: "7.1s" },
              { id: "d", name: "lint", status: "passed", duration: "0.9s" },
              { id: "e", name: "e2e", status: "passed", duration: "2.1s" },
            ]}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Failure tail" note="Last 5 lines + reason">
          <ChecksList
            checks={[
              {
                id: "test",
                name: "cargo test",
                status: "failed",
                duration: "7.1s",
                reason: "panicked at src/ui/navigation/tabs.rs:412",
                log: failedLog,
              },
            ]}
          />
        </Cell>
        <Cell label="Waiting + skipped" note="Skip reason stays visible">
          <ChecksList
            checks={[
              { id: "lint", name: "clippy", status: "waiting" },
              { id: "e2e", name: "e2e", status: "skipped", reason: "Requires network access" },
            ]}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Long log" note="Full log opens in an internal scroll">
          <ChecksList
            checks={[
              {
                id: "test",
                name: "cargo test --all-targets",
                status: "failed",
                duration: "7.1s",
                reason: "2 tests failed in ui::tabs",
                log: failedLog,
              },
            ]}
          />
        </Cell>
        <Cell label="Disabled actions" note="Grey + reason">
          <ChecksList
            checks={[
              { id: "fmt", name: "fmt", status: "passed", duration: "0.4s" },
              {
                id: "test",
                name: "test",
                status: "failed",
                duration: "7.1s",
                reason: "1 test failed",
                log: ["assertion failed", "  left: 2", " right: 3"],
              },
            ]}
            disabled
            disabledReason="Checks are read-only in review mode"
          />
        </Cell>
      </View>
      <Cell label="Empty" note="Hidden, no placeholder height">
        <View class="min-h-[34px] w-full items-center justify-center border border-dashed border-border bg-background px-2">
          <Text class="font-mono text-[11px] text-muted-foreground">
            0 checks → nothing rendered
          </Text>
        </View>
        <ChecksList checks={[]} />
      </Cell>
    </View>
  );
}

// LayoutSwitcher
export function LayoutSwitcherDemo() {
  const layout = signal<LayoutMode>("split");
  const bottomPanel = signal(true);
  const terminalOpen = signal(false);
  const log = signal("LAYOUT / split · panel on · terminal off");
  const tui = platform.idiom === "terminal";
  return (
    <View class="w-full gap-4">
      <Section title="Workspace layout bar" note="Host binds Ctrl+J and Ctrl+` · Kbd labels match">
        <View class="w-full max-w-[860px] gap-3">
          <LayoutSwitcher
            layout={layout()}
            bottomPanel={bottomPanel()}
            terminal={terminalOpen()}
            fullAvailable={!tui}
            fullUnavailableReason="Full layout is unavailable in the terminal"
            onLayoutChange={(event) => {
              layout.set(event.layout);
              log.set(`LAYOUT / ${event.layout}`);
            }}
            onBottomPanelChange={(event) => {
              bottomPanel.set(event.open);
              log.set(`PANEL / ${event.open ? "open" : "closed"} (host Ctrl+J)`);
            }}
            onTerminalChange={(event) => {
              terminalOpen.set(event.open);
              log.set(`TERMINAL / ${event.open ? "open" : "closed"} (host Ctrl+\`)`);
            }}
          />
          <View class="w-full gap-2 border border-border bg-card p-2">
            <View class="h-20 w-full flex-row gap-2">
              <View class="min-w-0 flex-1 items-center justify-center border border-border bg-background">
                <Text class="font-mono text-[11px] font-bold text-muted-foreground">EDIT</Text>
              </View>
              {layout() !== "edit" ? (
                <View
                  class={`min-w-0 items-center justify-center border border-border bg-background ${
                    layout() === "full" ? "flex-[3_1_0%]" : "flex-1"
                  }`}
                >
                  <Text class="font-mono text-[11px] font-bold text-muted-foreground">
                    {layout() === "full" ? "FULL PREVIEW" : "PREVIEW"}
                  </Text>
                </View>
              ) : null}
            </View>
            {bottomPanel() ? (
              <View class="w-full items-center justify-center border border-border bg-secondary py-1">
                <Text class="font-mono text-[11px] font-bold text-secondary-foreground">
                  BOTTOM PANEL
                </Text>
              </View>
            ) : null}
            {terminalOpen() ? (
              <View class="w-full items-center justify-center border border-border bg-background py-1">
                <Text class="font-mono text-[11px] font-bold text-muted-foreground">TERMINAL</Text>
              </View>
            ) : null}
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Edit" note="Current mode">
          <LayoutSwitcher layout="edit" />
        </Cell>
        <Cell label="Split" note="Current mode">
          <LayoutSwitcher layout="split" bottomPanel />
        </Cell>
        <Cell label="Full" note="Unavailable on TUI">
          <LayoutSwitcher
            layout={tui ? "split" : "full"}
            fullAvailable={!tui}
            fullUnavailableReason="Fullscreen is not supported in TUI"
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Panel + terminal" note="Both open">
          <LayoutSwitcher layout="split" bottomPanel terminal />
        </Cell>
        <Cell label="Narrow wrap" note="340px container">
          <View class="w-[340px] max-w-full">
            <LayoutSwitcher layout="edit" bottomPanel />
          </View>
        </Cell>
        <Cell label="Disabled" note="Grey + reason">
          <LayoutSwitcher disabled disabledReason="Layout is locked during a replay" />
        </Cell>
      </View>
    </View>
  );
}

// ShortcutRecorder
type ShortcutRow = {
  id: string;
  action: string;
  combo: string;
  defaultCombo: string;
};

const initialShortcuts = (): ShortcutRow[] => [
  { id: "palette", action: "Open command palette", combo: "Mod+K", defaultCombo: "Mod+K" },
  { id: "history", action: "Search history", combo: "Mod+R", defaultCombo: "Mod+R" },
  { id: "settings", action: "Open settings", combo: "Mod+Shift+P", defaultCombo: "Mod+Shift+P" },
  { id: "focus", action: "Focus prompt", combo: "Mod+L", defaultCombo: "Mod+L" },
];

// ShortcutRecorder
export function ShortcutRecorderDemo() {
  const shortcuts = signal<ShortcutRow[]>(initialShortcuts());
  const platformChoice = signal<ShortcutPlatform>("mac");
  const conflicts = signal<Record<string, string | null>>({});
  const pending = signal<{ id: string; combo: string; conflict: string } | null>(null);
  const log = signal("SHORTCUTS / mac · 4 bindings");
  const bindings = () =>
    shortcuts().map((row) => ({ id: row.id, action: row.action, combo: row.combo }));
  return (
    <View class="w-full gap-4">
      <Section title="Keybinding recorder" note="Platform-aware key caps · conflicts name the action · Esc cancels">
        <View class="w-full max-w-[720px] gap-3">
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">PLATFORM</Text>
            {(["mac", "linux", "windows"] as ShortcutPlatform[]).map((choice) => (
              <Button
                label={choice === "mac" ? "Mac" : choice === "linux" ? "Linux" : "Windows"}
                size="xs"
                variant={platformChoice() === choice ? "default" : "outline"}
                onPress={() => {
                  platformChoice.set(choice);
                  log.set(`PLATFORM / ${choice}`);
                }}
              />
            ))}
            <Button
              label="Reset bindings"
              size="xs"
              variant="ghost"
              onPress={() => {
                shortcuts.set(initialShortcuts());
                conflicts.set({});
                pending.set(null);
                log.set("RESET / defaults restored");
              }}
            />
          </View>
          <View class="w-full flex-col">
            {shortcuts().map((row) => (
              <ShortcutRecorder
                id={row.id}
                action={row.action}
                combo={row.combo}
                defaultCombo={row.defaultCombo}
                platform={platformChoice()}
                bindings={bindings()}
                conflict={conflicts()[row.id] ?? null}
                onCapture={(event) => {
                  if (event.conflict) {
                    conflicts.set({ ...conflicts(), [event.id]: event.conflict });
                    pending.set({ id: event.id, combo: event.combo, conflict: event.conflict });
                    log.set(
                      `CONFLICT / ${event.combo} is used by "${event.conflict}" · host decides`,
                    );
                    return;
                  }
                  shortcuts.set(
                    shortcuts().map((item) =>
                      item.id === event.id ? { ...item, combo: event.combo } : item,
                    ),
                  );
                  conflicts.set({ ...conflicts(), [event.id]: null });
                  pending.set(null);
                  log.set(`CAPTURE / ${event.id} → ${event.combo}`);
                }}
                onReset={(event) => {
                  shortcuts.set(
                    shortcuts().map((item) =>
                      item.id === event.id ? { ...item, combo: item.defaultCombo } : item,
                    ),
                  );
                  conflicts.set({ ...conflicts(), [event.id]: null });
                  log.set(`RESET / ${event.id} → default`);
                }}
                onCancel={(event) => log.set(`CANCEL / ${event.id} · no dirty value`)}
              />
            ))}
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">
            [!] A lone modifier waits for a main key · Esc cancels without changing the combo
          </Text>
          {pending() ? (
            <View class="w-full flex-row flex-wrap items-center gap-2 border-l-2 border-l-destructive bg-secondary px-2.5 py-2">
              <Text class="font-mono text-[11px] font-bold text-destructive">
                {`[!] ${pending()!.combo} conflicts with "${pending()!.conflict}"`}
              </Text>
              <Button
                label="Replace"
                size="xs"
                variant="destructive"
                onPress={() => {
                  const target = pending();
                  if (!target) return;
                  shortcuts.set(
                    shortcuts().map((item) => {
                      if (item.id === target.id) return { ...item, combo: target.combo };
                      if (item.combo === target.combo) return { ...item, combo: "" };
                      return item;
                    }),
                  );
                  conflicts.set({});
                  pending.set(null);
                  log.set(`REPLACE / ${target.combo} moved to ${target.id}`);
                }}
              />
              <Button
                label="Keep existing"
                size="xs"
                variant="ghost"
                onPress={() => {
                  conflicts.set({});
                  pending.set(null);
                  log.set("KEEP / conflict rejected by host");
                }}
              />
            </View>
          ) : null}
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="macOS" note="⌘ ⇧ K">
          <ShortcutRecorder
            id="mac"
            action="Open command palette"
            combo="Mod+Shift+K"
            platform="mac"
          />
        </Cell>
        <Cell label="Linux" note="Ctrl Shift K">
          <ShortcutRecorder
            id="linux"
            action="Open command palette"
            combo="Mod+Shift+K"
            platform="linux"
          />
        </Cell>
        <Cell label="Windows" note="Ctrl Alt N">
          <ShortcutRecorder
            id="windows"
            action="New worktree"
            combo="Mod+Alt+N"
            platform="windows"
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Conflict" note="Names the other action">
          <ShortcutRecorder
            id="focus"
            action="Focus prompt"
            combo="Mod+K"
            platform="linux"
            conflict="Open command palette"
          />
        </Cell>
        <Cell label="Unassigned" note="Reset restores Mod+R">
          <ShortcutRecorder
            id="history"
            action="Search history"
            combo=""
            defaultCombo="Mod+R"
            platform="mac"
          />
        </Cell>
        <Cell label="Disabled" note="Grey + reason">
          <ShortcutRecorder
            id="settings"
            action="Open settings"
            combo="Mod+,"
            disabled
            disabledReason="Shortcut is managed by the workspace"
          />
        </Cell>
      </View>
    </View>
  );
}

// DensitySwitch
export function DensitySwitchDemo() {
  const density = signal<DensityLevel>("cozy");
  const fontSize = signal(14);
  const log = signal("DENSITY / cozy · 14px");
  const tuiNote = platform.idiom === "terminal" ? "TUI cell 8×16 · compact 8×14 · spacious 8×18" : null;
  const rowClass = () =>
    density() === "compact"
      ? "py-0.5 text-[11px]"
      : density() === "spacious"
        ? "py-2 text-sm"
        : "py-1 text-xs";
  return (
    <View class="w-full gap-4">
      <Section title="Density and font size" note="Three exclusive tiers · bounded font stepper · host applies TUI cells">
        <View class="w-full max-w-[720px] gap-3">
          <DensitySwitch
            density={density()}
            fontSize={fontSize()}
            showReset
            tuiNote={tuiNote}
            onDensityChange={(event) => {
              density.set(event.density);
              log.set(`DENSITY / ${event.density}`);
            }}
            onFontSizeChange={(event) => {
              fontSize.set(event.fontSize);
              log.set(`FONT / ${event.fontSize}px`);
            }}
            onReset={() => {
              density.set("cozy");
              fontSize.set(14);
              log.set("RESET / cozy · 14px");
            }}
          />
          <View class="w-full gap-0 border border-border bg-card px-3 py-2">
            {[1, 2, 3, 4, 5].map((row) => (
              <View class={`w-full flex-row items-center justify-between border-b border-border last:border-b-0 ${rowClass()}`}>
                <Text class="font-mono text-foreground">{`row ${row}. workspace item`}</Text>
                <Text class="font-mono text-muted-foreground">{`${fontSize()}px`}</Text>
              </View>
            ))}
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Compact" note="More rows on screen">
          <DensitySwitch density="compact" />
        </Cell>
        <Cell label="Cozy" note="Default">
          <DensitySwitch density="cozy" />
        </Cell>
        <Cell label="Spacious" note="Larger hit targets">
          <DensitySwitch density="spacious" />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="At minimum" note="A− disabled + reason">
          <DensitySwitch density="cozy" fontSize={12} minFontSize={12} maxFontSize={18} />
        </Cell>
        <Cell label="At maximum" note="A+ disabled + reason">
          <DensitySwitch density="cozy" fontSize={18} minFontSize={12} maxFontSize={18} />
        </Cell>
        <Cell label="Changed" note="Reset appears">
          <DensitySwitch density="compact" fontSize={15} showReset />
        </Cell>
      </View>
      <Cell label="Disabled" note="TUI fixed density">
        <DensitySwitch disabled disabledReason="TUI cell density is fixed at 8×16" />
      </Cell>
    </View>
  );
}

// BrowserBar
export function BrowserBarDemo() {
  const url = signal("http://localhost:4173/");
  const loading = signal(false);
  const width = signal<PreviewWidth>("desktop");
  const annotating = signal(false);
  const log = signal("BROWSER / ready · Desktop 1280");
  const breakpoint = () => (width() === "desktop" ? "Desktop 1280" : "Mobile 390");
  return (
    <View class="w-full gap-4">
      <Section title="Preview browser bar" note="URL validation · width switch · host applies the preview viewport">
        <View class="w-full max-w-[860px] gap-3">
          <BrowserBar
            url={url()}
            loading={loading()}
            width={width()}
            annotationAvailable
            annotationActive={annotating()}
            canGoBack
            canGoForward
            onUrlChange={(event) => {
              url.set(event.url);
              log.set(`URL / ${event.url || "(empty)"}`);
            }}
            onSubmit={(event) => {
              log.set(`NAVIGATE / ${event.url}`);
            }}
            onRefresh={() => {
              loading.set(true);
              log.set("REFRESH / loading…");
              setTimeout(() => {
                loading.set(false);
                log.set(`REFRESH / ${url()} reloaded`);
              }, 800);
            }}
            onBack={() => log.set("BACK / preview history")}
            onForward={() => log.set("FORWARD / preview history")}
            onWidthChange={(event) => {
              width.set(event.width);
              log.set(`WIDTH / ${event.width === "desktop" ? "Desktop 1280" : "Mobile 390"}`);
            }}
            onExternalOpen={(event) => log.set(`EXTERNAL / ${event.url}`)}
            onAnnotationChange={(event) => {
              annotating.set(event.active);
              log.set(`ANNOTATE / ${event.active ? "on" : "off"}`);
            }}
          />
          <View class="w-full items-center justify-center border border-border bg-secondary p-3">
            <View
              class={`min-h-[150px] gap-2 border border-border bg-card p-3 ${
                width() === "desktop" ? "w-full max-w-[560px]" : "w-[190px] max-w-full"
              }`}
            >
              <View class="flex-row items-center justify-between gap-2">
                <Text class="font-mono text-[11px] font-bold text-foreground">PREVIEW</Text>
                <Text class="font-mono text-[10px] tabular-nums text-muted-foreground">
                  {breakpoint()}
                </Text>
              </View>
              <View class="h-3 w-[72%] bg-secondary" />
              <View class="h-3 w-[48%] bg-secondary" />
              <View class="h-8 w-full border border-border bg-background" />
              <Text class="font-mono text-[10px] text-muted-foreground">
                {url() || "(no address)"}
              </Text>
            </View>
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Ready" note="Desktop 1280">
          <BrowserBar defaultUrl="http://localhost:4173/" showNavigation={false} />
        </Cell>
        <Cell label="Loading" note="[~] + disabled refresh">
          <BrowserBar defaultUrl="http://localhost:4173/" loading showNavigation={false} />
        </Cell>
        <Cell label="Mobile" note="Mobile 390">
          <BrowserBar
            defaultUrl="http://localhost:4173/"
            width="mobile"
            showNavigation={false}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Invalid address" note="Inline [!] reason">
          <BrowserBar defaultUrl="not a url" showNavigation={false} />
        </Cell>
        <Cell label="Empty address" note="Inline [!] reason">
          <BrowserBar defaultUrl="" showNavigation={false} />
        </Cell>
        <Cell label="Annotation on" note="[✓] + primary left edge">
          <BrowserBar
            defaultUrl="http://localhost:4173/"
            annotationAvailable
            annotationActive
            showNavigation={false}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Annotation unavailable" note="Grey + reason">
          <BrowserBar
            defaultUrl="http://localhost:4173/"
            annotationAvailable={false}
            annotationUnavailableReason="Host does not provide element picking"
            showNavigation={false}
          />
        </Cell>
        <Cell label="Narrow wrap" note="360px container">
          <View class="w-[360px] max-w-full">
            <BrowserBar defaultUrl="http://localhost:4173/" annotationAvailable />
          </View>
        </Cell>
        <Cell label="Disabled" note="Grey + reason">
          <BrowserBar
            defaultUrl="http://localhost:4173/"
            disabled
            disabledReason="Preview is detached from this workspace"
            showNavigation={false}
          />
        </Cell>
      </View>
    </View>
  );
}

// AnnotatedScreenshot
const initialAnnotations = (): ScreenshotAnnotation[] => [
  { id: "a1", x: 0.5, y: 0.35, text: "Primary action sits on the signal edge" },
  { id: "a2", x: 0.72, y: 0.7, text: "Footer alignment drifts on narrow widths" },
];

// AnnotatedScreenshot
export function AnnotatedScreenshotDemo() {
  const annotations = signal<ScreenshotAnnotation[]>(initialAnnotations());
  const inserted = signal<string | null>(null);
  const log = signal("SCREENSHOT / 2 annotations");
  const summary = (image: string, items: ScreenshotAnnotation[]) =>
    `[IMG] ${image} · ${items.map((item, index) => `${index + 1}. ${item.text || "(untitled)"}`).join(" · ")}`;
  return (
    <View class="w-full gap-4">
      <Section title="Annotated screenshot" note="Click Add annotation, then click the image · Esc exits placement">
        <View class="w-full max-w-[760px] gap-3">
          <AnnotatedScreenshot
            src={siteIcon}
            name="gallery-icon.png"
            alt="Gallery icon"
            annotations={annotations()}
            onAnnotationsChange={(event) => {
              annotations.set(event.annotations);
              log.set(`ANNOTATIONS / ${event.annotations.length} items`);
            }}
            onInsert={(event) => {
              const text = summary("gallery-icon.png", event.annotations);
              inserted.set(text);
              log.set(`INSERT / ${event.annotations.length} annotations · image + list passed to composer`);
            }}
          />
          <View class="min-h-[52px] w-full gap-1 border border-border bg-background px-3 py-2">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              COMPOSER INPUT (HOST)
            </Text>
            <Text class="font-mono text-xs text-foreground">
              {inserted() ?? "> Insert the screenshot and annotations to preview the callback payload"}
            </Text>
          </View>
          <Mono>{log()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Image, no annotations" note="Insert still carries the image">
          <AnnotatedScreenshot
            src={siteIcon}
            name="gallery-icon.png"
            defaultAnnotations={[]}
          />
        </Cell>
        <Cell label="Read-only" note="No edit controls">
          <AnnotatedScreenshot
            src={siteIcon}
            name="gallery-icon.png"
            readonly
            annotations={initialAnnotations()}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Too large" note="Grey + reason">
          <AnnotatedScreenshot
            src={siteIcon}
            name="capture-4k.png"
            error="Image exceeds the 20 MB limit"
          />
        </Cell>
        <Cell label="Unsupported format" note="Grey + reason">
          <AnnotatedScreenshot
            src={siteIcon}
            name="capture.heic"
            error="Unsupported image format: HEIC"
          />
        </Cell>
        <Cell label="Empty" note="No screenshot → no space">
          <View class="min-h-[34px] w-full items-center justify-center border border-dashed border-border bg-background px-2">
            <Text class="font-mono text-[11px] text-muted-foreground">
              src=null → nothing rendered
            </Text>
          </View>
          <AnnotatedScreenshot src={null} />
        </Cell>
      </View>
    </View>
  );
}

export function AgentP2Demo(props: { name: string }) {
  const terminal = platform.idiom === "terminal";
  const wrap = (children: JSX.Element) => (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>{children}</View>
  );
  switch (props.name) {
    case "HistorySearchPopover":
      return wrap(<HistorySearchPopoverDemo />);
    case "VoiceButton":
      return wrap(<VoiceButtonDemo />);
    case "ChecksList":
      return wrap(<ChecksListDemo />);
    case "LayoutSwitcher":
      return wrap(<LayoutSwitcherDemo />);
    case "ShortcutRecorder":
      return wrap(<ShortcutRecorderDemo />);
    case "DensitySwitch":
      return wrap(<DensitySwitchDemo />);
    case "BrowserBar":
      return wrap(<BrowserBarDemo />);
    case "AnnotatedScreenshot":
      return wrap(<AnnotatedScreenshotDemo />);
    default:
      return null;
  }
}
