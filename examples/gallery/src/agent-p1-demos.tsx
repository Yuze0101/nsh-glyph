import type { JSX } from "nsh";
import { colorScheme, platform, setColorScheme, signal, Text, View } from "nsh";
import {
  AnchorRail,
  Button,
  ChangeSummary,
  CommandMeta,
  CommentThread,
  DraftChip,
  FilterBar,
  FindBar,
  HintNote,
  ImageAttachmentCard,
  KeyValueList,
  PasteChip,
  PermissionCard,
  SettingsList,
  StepGroup,
  Theme,
  ThemeSwatches,
  ViewToolbar,
  type AnchorItem,
  type CommandMetaStatus,
  type CommentItem,
  type KeyValueGroup,
  type PermissionEvent,
  type PermissionStatus,
  type SettingsGroup,
  type StepItem,
  type ThemeOption,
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

// HintNote
const hintRead = signal(false);
const hintVisible = signal(true);
const hintLog = signal("HINT / expanded");

export function HintNoteDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Non-blocking hint" note="1–9 choose · Enter activates · Esc dismisses">
        {hintVisible() ? (
          <View class="w-full max-w-[620px]">
            <HintNote
              title="Rate limit approaching"
              body="Retries slow down after ten calls in a minute. The current run keeps going at reduced speed without blocking the composer."
              read={hintRead()}
              options={[
                { id: "understood", label: "Understood", kind: "primary" },
                {
                  id: "details",
                  label: "Details",
                  kind: "details",
                  details: "Limits reset every 60 seconds. Queued requests wait instead of failing.",
                },
                { id: "learned", label: "Mark learned", kind: "read" },
                { id: "chat", label: "Chat about this", kind: "ghost" },
              ]}
              onChoose={(event) => {
                if (event.id === "understood" || event.id === "learned") {
                  hintRead.set(true);
                }
                hintLog.set(`CHOOSE / ${event.id}`);
              }}
              onDismiss={() => {
                hintVisible.set(false);
                hintLog.set("DISMISSED / hidden, not blocking");
              }}
            />
          </View>
        ) : (
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-xs text-muted-foreground">Hint dismissed.</Text>
            <Button
              label="Restore hint"
              size="xs"
              variant="outline"
              onPress={() => {
                hintVisible.set(true);
                hintRead.set(false);
                hintLog.set("HINT / restored");
              }}
            />
          </View>
        )}
        <Mono>{hintLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Read" note="Collapses to [OK], can be reopened">
          <HintNote
            title="Read hint"
            body="This note was marked read and stays available on demand."
            read
            options={[
              { id: "got-it", label: "Got it", kind: "read" },
              { id: "details", label: "Details", kind: "details", details: "Reopen shows the full note again." },
            ]}
          />
        </Cell>
        <Cell label="No options" note="Title and body only">
          <HintNote title="Heads up" body="No choices are attached, so no key row is drawn." />
        </Cell>
        <Cell label="Long body" note="Truncates with Show more">
          <HintNote
            title="Context is filling up"
            body="The transcript is above seventy percent of the configured window. Older tool output will be summarized on the next turn so the conversation keeps room for the current task and its tests."
          />
        </Cell>
      </View>
    </View>
  );
}

// PasteChip
const pasteText =
  "fn handle_paste(input: &str) {\n    let lines = input.lines().count();\n    stash(input); // trailing spaces preserved  \n    println!(\"{lines}\");\n}";
const pasteRemoved = signal(false);
const pasteLog = signal("PASTE / collapsed · #2 · 5 lines");

export function PasteChipDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Pasted block" note="Enter expands · Backspace removes · raw text never truncated">
        {pasteRemoved() ? (
          <View class="flex-row flex-wrap items-center gap-2">
            <Text class="font-mono text-xs text-muted-foreground">
              Returned to plain text; the rest of the input is untouched.
            </Text>
            <Button
              label="Restore paste"
              size="xs"
              variant="outline"
              onPress={() => {
                pasteRemoved.set(false);
                pasteLog.set("PASTE / restored");
              }}
            />
          </View>
        ) : (
          <View class="w-full max-w-[620px]">
            <PasteChip
              id="2"
              label="Pasted text"
              preview="fn handle_paste(input: &str)"
              text={pasteText}
              onExpand={(event) =>
                pasteLog.set(`PASTE / ${event.expanded ? "expanded" : "collapsed"} · #2 · 5 lines`)
              }
              onRemove={() => {
                pasteRemoved.set(true);
                pasteLog.set("REMOVED / #2 → plain text, rest of input kept");
              }}
            />
          </View>
        )}
        <Mono>{pasteLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Long block" note="M lines summary">
          <PasteChip id="7" lines={412} text="raw paste stays intact in props" preview="412-line log" />
        </Cell>
        <Cell label="Empty preview" note="Derived line count">
          <PasteChip id="8" text={"alpha\nbeta"} />
        </Cell>
        <Cell label="Focusable" note="Tab reaches the chip; Enter toggles">
          <PasteChip id="9" text={"one line"} />
        </Cell>
      </View>
    </View>
  );
}

// ImageAttachmentCard
const imageLog = signal("ATTACHMENT / ready");

export function ImageAttachmentCardDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Optimized image" note="Preview / remove / dimensions always visible">
        <View class="w-full max-w-[520px]">
          <ImageAttachmentCard
            name="screenshot.png"
            dimensions="1280×800"
            bytes={1_800_000}
            optimizedBytes={420_000}
            thumbnail={siteIcon}
            status="optimized"
            onPreview={() => imageLog.set("PREVIEW / screenshot.png")}
            onRemove={() => imageLog.set("REMOVE / screenshot.png")}
            onRetry={() => imageLog.set("RETRY / screenshot.png")}
          />
        </View>
        <Mono>{imageLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Uploading" note="Square skeleton">
          <ImageAttachmentCard name="capture.png" dimensions="1280×800" bytes={1_200_000} status="uploading" />
        </Cell>
        <Cell label="Ready" note="[IMG] thumbnail">
          <ImageAttachmentCard name="diagram.png" dimensions="960×540" bytes={284_000} thumbnail={siteIcon} />
        </Cell>
        <Cell label="Failed" note="[ERR] + Retry">
          <ImageAttachmentCard
            name="broken.png"
            dimensions="800×600"
            bytes={640_000}
            status="failed"
            onRetry={() => imageLog.set("RETRY / broken.png")}
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Oversized" note="[~] Over budget">
          <ImageAttachmentCard name="huge.png" dimensions="6000×4000" bytes={24_000_000} status="oversized" />
        </Cell>
        <Cell label="Text" note="[TXT] placeholder">
          <ImageAttachmentCard name="notes.txt" bytes={18_400} status="text" />
        </Cell>
        <Cell label="PDF" note="[PDF] placeholder">
          <ImageAttachmentCard name="manual.pdf" bytes={2_400_000} status="pdf" />
        </Cell>
      </View>
    </View>
  );
}

// DraftChip
const draftSavedAt = signal("14:02");
const draftLog = signal("DRAFT / saved at 14:02");

export function DraftChipDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Saved draft" note="Restore asks the host to confirm before overwriting">
        <View class="flex-row flex-wrap items-center gap-2">
          {draftSavedAt() ? (
            <DraftChip
              savedAt={draftSavedAt()}
              onRestore={() => draftLog.set("RESTORE / host confirms once before overwriting")}
              onDismiss={() => {
                draftSavedAt.set("");
                draftLog.set("DISMISSED / current input untouched");
              }}
            />
          ) : (
            <Text class="font-mono text-xs text-muted-foreground">No draft saved.</Text>
          )}
          <Button
            label="Save draft"
            size="xs"
            variant="outline"
            onPress={() => {
              draftSavedAt.set("14:09");
              draftLog.set("DRAFT / saved at 14:09");
            }}
          />
        </View>
        <Mono>{draftLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Cross-restart" note="Same shape from host storage">
          <DraftChip savedAt="13:48" />
        </Cell>
        <Cell label="Empty draft" note="Height 0, no placeholder">
          <DraftChip savedAt="" />
          <Text class="font-mono text-[11px] text-muted-foreground">No chip rendered.</Text>
        </Cell>
        <Cell label="Custom labels" note="Copy from the host">
          <DraftChip savedAt="09:15" label="Draft stashed" restoreLabel="Bring back" dismissLabel="Throw away" />
        </Cell>
      </View>
    </View>
  );
}

// StepGroup
const stepLog = signal("STEPS / ready");
const failedSteps: StepItem[] = [
  { id: "f1", title: "Read Cargo.toml", result: "42 lines", duration: "0.2s", status: "done", icon: "file" },
  { id: "f2", title: "Run cargo test", result: "exit 1 · fixture missing", duration: "2.8s", status: "failed", icon: "terminal" },
  { id: "f3", title: "Summarize failure", result: "waiting on run", duration: "1.0s", status: "pending", icon: "list" },
];
const longSteps: StepItem[] = [
  { id: "l1", title: "Search workspace", result: "12 hits", duration: "0.3s", status: "done" },
  { id: "l2", title: "Read trace.rs", result: "310 lines", duration: "0.5s", status: "done" },
  { id: "l3", title: "Read composer.rs", result: "740 lines", duration: "0.8s", status: "done" },
  { id: "l4", title: "Run cargo check", result: "ok", duration: "3.2s", status: "done" },
  { id: "l5", title: "Run cargo test", result: "294 passed", duration: "7.1s", status: "done" },
  { id: "l6", title: "Run gallery check", result: "ok", duration: "2.0s", status: "done" },
];

export function StepGroupDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Running group" note="Running dot pulses once · Enter toggles · ↓ enters steps">
        <View class="w-full max-w-[680px]">
          <StepGroup
            summary="Explored 4 files · 3 searches"
            steps={[
              { id: "r1", title: "Read composer.rs", result: "740 lines", duration: "0.4s", status: "done", icon: "file" },
              { id: "r2", title: "Search Waiting", result: "6 matches", duration: "1.1s", status: "done", icon: "search" },
              { id: "r3", title: "cargo test", result: "running 294 tests", duration: "2.0s", status: "running", icon: "terminal" },
            ]}
            onToggle={(event) => stepLog.set(`TOGGLE / ${event.open ? "open" : "closed"}`)}
            onStepPress={(event) => stepLog.set(`STEP / ${event.id}`)}
          />
        </View>
        <Mono>{stepLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Completed / collapsed" note="Summary hides detail">
          <StepGroup
            summary="Ran 3 commands · all passed"
            defaultOpen={false}
            steps={[
              { id: "c1", title: "cargo fmt --check", result: "ok", duration: "0.4s", status: "done" },
              { id: "c2", title: "cargo clippy", result: "ok", duration: "4.2s", status: "done" },
              { id: "c3", title: "cargo test", result: "294 passed", duration: "9.1s", status: "done" },
            ]}
          />
        </Cell>
        <Cell label="Failed" note="Forced open + [ERR] reason">
          <StepGroup summary="Ran 3 steps · 1 failed" steps={failedSteps} />
        </Cell>
        <Cell label="Show all" note="6 steps, 3 visible">
          <StepGroup summary="Verified 6 checks" steps={longSteps} maxVisible={3} />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Expanded" note="defaultOpen">
          <StepGroup
            summary="Applied 2 edits"
            defaultOpen
            steps={[
              { id: "e1", title: "Edit composer.rs", result: "+18 −3", duration: "0.1s", status: "done" },
              { id: "e2", title: "Edit tabs.rs", result: "+42 −8", duration: "0.1s", status: "done" },
            ]}
          />
        </Cell>
        <Cell label="Cancelled" note="Slash mark, quiet tone">
          <StepGroup
            summary="Cancelled after 2 steps"
            defaultOpen
            steps={[
              { id: "k1", title: "Read diff", result: "ok", duration: "0.2s", status: "done" },
              { id: "k2", title: "Run tests", result: "cancelled by user", duration: "0.9s", status: "cancelled" },
            ]}
          />
        </Cell>
        <Cell label="Empty" note="Height 0">
          <StepGroup steps={[]} />
          <Text class="font-mono text-[11px] text-muted-foreground">No group rendered.</Text>
        </Cell>
      </View>
    </View>
  );
}

// KeyValueList
const kvLog = signal("KEY VALUE / ready");
const usageGroups: KeyValueGroup[] = [
  {
    title: "Usage",
    rows: [
      { label: "Input tokens", value: "12.4k" },
      { label: "Output tokens", value: "1.8k" },
      { label: "Cached input", value: "72", unit: "%" },
    ],
  },
  {
    title: "Cost",
    rows: [
      { label: "Session total", value: "$0.41", interactive: true },
      { label: "Unit price", value: "", unknown: true, note: "Provider did not return a rate" },
    ],
  },
];

export function KeyValueListDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Usage breakdown" note="Right-aligned tabular values · unknown is never 0">
        <View class="w-full max-w-[520px]">
          <KeyValueList
            groups={usageGroups}
            footer="Unknown unit price items: 1"
            onRowPress={(event) => kvLog.set(`ROW / ${event.label}`)}
          />
        </View>
        <Mono>{kvLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Empty" note="One muted line">
          <KeyValueList groups={[]} rows={[]} />
        </Cell>
        <Cell label="Dense" note="Compact rows">
          <KeyValueList
            dense
            rows={[
              { label: "Files changed", value: "3" },
              { label: "Lines added", value: "+66" },
              { label: "Lines removed", value: "−12" },
            ]}
          />
        </Cell>
        <Cell label="Long label" note="Middle truncation, value intact">
          <KeyValueList
            rows={[
              {
                label: "crates/ui/src/components/settings_window/theme_picker.rs",
                value: "selected",
                unit: "rows",
              },
              { label: "Duration", value: "1m 04s" },
            ]}
          />
        </Cell>
      </View>
    </View>
  );
}

// CommentThread
const commentItems = signal<CommentItem[]>([
  {
    id: "c1",
    author: "reviewer",
    time: "2m",
    body: "This guard should also keep the draft when Waiting is active.",
    anchor: "src/ui/agent/composer.rs:118",
  },
  {
    id: "c2",
    author: "author",
    time: "1m",
    body: "Updated the guard; drafts survive Waiting and Normal.",
    resolved: true,
  },
  {
    id: "c3",
    author: "reviewer",
    time: "just now",
    body: "Line moved after the last patch; confirm it still anchors to the guard.",
    drifted: true,
  },
]);
const commentDraft = signal("");
const commentLog = signal("COMMENTS / 2 open · 1 resolved");

export function CommentThreadDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Review thread" note="Resolve collapses · Reopen restores · Quote returns file:line + excerpt">
        <View class="w-full max-w-[620px]">
          <CommentThread
            anchor="src/ui/agent/composer.rs:118"
            excerpt="if mode == Waiting { can_submit = false }"
            comments={commentItems()}
            draftValue={commentDraft()}
            accessibilityLabel="Composer review thread"
            onDraftChange={(event) => commentDraft.set(event.value)}
            onSubmit={(event) => {
              const next: CommentItem = {
                id: `c${commentItems().length + 1}`,
                author: "you",
                time: "now",
                body: event.value,
              };
              commentItems.set([...commentItems(), next]);
              commentDraft.set("");
              commentLog.set(`SUBMIT / ${event.value}`);
            }}
            onResolve={(event) => {
              commentItems.set(
                commentItems().map((item) =>
                  item.id === event.id ? { ...item, resolved: true } : item,
                ),
              );
              commentLog.set(`RESOLVE / ${event.id}`);
            }}
            onReopen={(event) => {
              commentItems.set(
                commentItems().map((item) =>
                  item.id === event.id ? { ...item, resolved: false } : item,
                ),
              );
              commentLog.set(`REOPEN / ${event.id}`);
            }}
            onQuote={(event) => commentLog.set(`QUOTE / ${event.anchor} · ${event.excerpt}`)}
          />
        </View>
        <Mono>{commentLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Empty" note="Only the add-comment row">
          <CommentThread
            anchor="src/lib.rs:42"
            excerpt="pub use ui::agent::*;"
            comments={[]}
            onSubmit={(event) => commentLog.set(`SUBMIT / ${event.value}`)}
          />
        </Cell>
        <Cell label="Draft filled" note="Host keeps the unsent draft">
          <CommentThread
            anchor="src/lib.rs:42"
            comments={[]}
            draftValue="Keep this note as a draft"
            onDraftChange={() => {}}
          />
        </Cell>
        <Cell label="Read-only" note="PR comment without input">
          <CommentThread
            anchor="docs/TUI.md:18"
            comments={[
              {
                id: "ro1",
                author: "maintainer",
                time: "1d",
                body: "Please keep the terminal mapping table in sync with exports.",
              },
            ]}
            readonly
          />
        </Cell>
      </View>
    </View>
  );
}

// ChangeSummary
const changeFiles = signal(3);
const changeAdded = signal(66);
const changeRemoved = signal(12);
const changeLog = signal("CHANGES / 3 files · +66 −12");

export function ChangeSummaryDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Changed files" note="Undo only calls back; zero counts hide the strip">
        <View class="w-full max-w-[620px]">
          <ChangeSummary
            files={changeFiles()}
            added={changeAdded()}
            removed={changeRemoved()}
            undoLabel={changeFiles() > 0 ? "Undo these" : null}
            actions={
              <Button
                label="Review"
                size="xs"
                variant="outline"
                onPress={() => changeLog.set("REVIEW / open inspection")}
              />
            }
            onUndo={() => {
              changeFiles.set(0);
              changeAdded.set(0);
              changeRemoved.set(0);
              changeLog.set("[OK] UNDONE / counts cleared, data restored by host");
            }}
          />
          {changeFiles() === 0 ? (
            <Text class="font-mono text-[11px] text-muted-foreground">
              No changes — strip height is zero.
            </Text>
          ) : null}
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Restore changes"
            size="xs"
            variant="outline"
            onPress={() => {
              changeFiles.set(3);
              changeAdded.set(66);
              changeRemoved.set(12);
              changeLog.set("RESTORED / 3 files · +66 −12");
            }}
          />
          <Button
            label="Single file"
            size="xs"
            variant="ghost"
            onPress={() => {
              changeFiles.set(1);
              changeAdded.set(18);
              changeRemoved.set(3);
              changeLog.set("CHANGES / 1 file · +18 −3");
            }}
          />
        </View>
        <Mono>{changeLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Read-only" note="No undo label">
          <ChangeSummary files={2} added={14} removed={3} />
        </Cell>
        <Cell label="Dense" note="Compact count row">
          <ChangeSummary files={1} added={6} removed={1} dense />
        </Cell>
        <Cell label="No changes" note="Hidden">
          <ChangeSummary files={0} added={0} removed={0} undoLabel="Undo these" />
          <Text class="font-mono text-[11px] text-muted-foreground">Height 0.</Text>
        </Cell>
      </View>
    </View>
  );
}

// FilterBar
const filterScope = signal("current");
const filterStatus = signal<string[]>([]);
const filterQuery = signal("");
const filterEmpty = signal(false);
const filterLog = signal("FILTER / unfiltered");

export function FilterBarDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Session filters" note="/ focuses search · Esc clears · state is controlled by the host">
        <View class="w-full max-w-[820px]">
          <FilterBar
            scope={filterScope()}
            status={filterStatus()}
            query={filterQuery()}
            empty={filterEmpty()}
            onClear={() => {
              filterScope.set("current");
              filterStatus.set([]);
              filterQuery.set("");
              filterEmpty.set(false);
              filterLog.set("CLEAR / all filters reset");
            }}
            onChange={(event) => {
              filterScope.set(event.scope);
              filterStatus.set(event.status);
              filterQuery.set(event.query);
              filterEmpty.set(false);
              filterLog.set(
                `CHANGE / ${event.scope} · ${event.status.join(",") || "no status"} · ${
                  event.query || "no query"
                }`,
              );
            }}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Simulate no results"
            size="xs"
            variant="outline"
            onPress={() => {
              filterEmpty.set(true);
              filterLog.set("EMPTY / no matching sessions");
            }}
          />
          <Button
            label="Archived empty"
            size="xs"
            variant="ghost"
            onPress={() => {
              filterScope.set("archived");
              filterStatus.set([]);
              filterQuery.set("");
              filterEmpty.set(true);
              filterLog.set("EMPTY / archived view");
            }}
          />
        </View>
        <Mono>{filterLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Unfiltered" note="No count, no clear">
          <FilterBar />
        </Cell>
        <Cell label="Narrow" note="Wraps to two rows">
          <View class="w-full max-w-[320px]">
            <FilterBar
              scope="all"
              status={["unread"]}
              query="tests"
              empty
              labels={{
                placeholder: "Filter: title, content, model...",
                clear: "Clear all",
                empty: "No sessions match these filters",
              }}
            />
          </View>
        </Cell>
        <Cell label="Archived empty" note="Empty copy + one-click clear">
          <FilterBar
            scope="archived"
            status={[]}
            query=""
            empty
            labels={{ empty: "No archived sessions yet" }}
          />
        </Cell>
      </View>
    </View>
  );
}

// ViewToolbar
const viewQuery = signal("");
const viewFilter = signal<string | null>(null);
const viewShowAll = signal(false);
const viewCount = signal<number | null>(null);
const viewLog = signal("VIEW / default");
const viewRows = [
  { id: "v1", kind: "user", text: "Please fix the scroll anchor on the transcript." },
  { id: "v2", kind: "tools", text: "Read src/ui/chat/thread/message_scroller.rs" },
  { id: "v3", kind: "tools", text: "Read src/ui/navigation/tabs.rs" },
  { id: "v4", kind: "errors", text: "cargo test: one failing gallery assertion" },
  { id: "v5", kind: "user", text: "Keep the toolbar state when switching tabs." },
];

export function ViewToolbarDemo() {
  const visibleRows = () =>
    viewRows.filter((row) => {
      if (viewFilter() && row.kind !== viewFilter()) return false;
      if (viewQuery().trim() && !row.text.toLowerCase().includes(viewQuery().trim().toLowerCase())) {
        return false;
      }
      return true;
    });
  return (
    <View class="w-full gap-4">
      <Section title="Transcript toolbar" note="Search AND filter · Show all changes only expansion">
        <View class="w-full max-w-[820px] gap-2">
          <ViewToolbar
            query={viewQuery()}
            filters={[
              { id: "user", label: "User prompts" },
              { id: "tools", label: "Tool calls" },
              { id: "errors", label: "Errors" },
            ]}
            activeFilter={viewFilter()}
            showAll={viewShowAll()}
            matchCount={viewQuery().trim() ? viewCount() : null}
            currentIndex={viewQuery().trim() && viewCount() ? 1 : null}
            actions={
              <Button
                label="Top"
                size="xs"
                variant="ghost"
                onPress={() => viewLog.set("ACTION / jump to top")}
              />
            }
            onQueryChange={(event) => {
              viewQuery.set(event.query);
              viewCount.set(event.query.trim() ? 3 : null);
              viewLog.set(`QUERY / ${event.query || "closed"}`);
            }}
            onFilterChange={(event) => {
              viewFilter.set(event.filter);
              viewLog.set(`FILTER / ${event.filter ?? "all"}`);
            }}
            onShowAllChange={(event) => {
              viewShowAll.set(event.showAll);
              viewLog.set(`SHOW ALL / ${event.showAll ? "on" : "off"}`);
            }}
            onExport={() => viewLog.set("EXPORT / requested once")}
          />
          <View class="w-full flex-col border border-border bg-card">
            {visibleRows().map((row) => (
              <View class="flex-row items-center gap-2 border-b border-border px-3 py-1.5 last:border-b-0">
                <Text class="w-14 shrink-0 font-mono text-[11px] font-bold text-muted-foreground">
                  {row.kind.toUpperCase()}
                </Text>
                <Text class="min-w-0 flex-1 font-mono text-xs text-foreground">{row.text}</Text>
              </View>
            ))}
            <View class="px-3 py-1.5">
              <Text class="font-mono text-[11px] text-muted-foreground">
                {viewShowAll() ? "▾ 3 collapsed blocks expanded" : "▸ 3 collapsed blocks hidden"}
              </Text>
            </View>
          </View>
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="No results"
            size="xs"
            variant="outline"
            onPress={() => {
              viewQuery.set("zzzz");
              viewCount.set(0);
              viewLog.set("NO RESULTS / 0/0");
            }}
          />
          <Button
            label="Reset toolbar"
            size="xs"
            variant="ghost"
            onPress={() => {
              viewQuery.set("");
              viewFilter.set(null);
              viewShowAll.set(false);
              viewCount.set(null);
              viewLog.set("VIEW / reset");
            }}
          />
        </View>
        <Mono>{viewLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Default" note="Simple single row">
          <ViewToolbar filters={[{ id: "tools", label: "Tool calls" }]} />
        </Cell>
        <Cell label="Show all on" note="Expansion, never data">
          <ViewToolbar showAll filters={[{ id: "tools", label: "Tool calls" }]} matchCount={2} currentIndex={1} />
        </Cell>
        <Cell label="No results" note="0/0 destructive">
          <ViewToolbar query="zzzz" matchCount={0} currentIndex={0} />
        </Cell>
      </View>
    </View>
  );
}

// FindBar
const findOpen = signal(true);
const findQuery = signal("pytest");
const findCurrent = signal(2);
const findCase = signal(false);
const findRegex = signal(false);
const findCount = signal<number | null>(7);
const findError = signal<string | null>(null);
const findLog = signal("FIND / 2 of 7");
const findLines = [
  { n: 1, text: "cargo test --all-features", match: 0 },
  { n: 2, text: "running 12 tests", match: 0 },
  { n: 3, text: "test pytest_bridge ... ok", match: 1 },
  { n: 4, text: "test pytest_regex ... ok", match: 2 },
  { n: 5, text: "test pytest_timeout ... ok", match: 3 },
  { n: 6, text: "test pytest_resume ... ok", match: 4 },
  { n: 7, text: "test pytest_cancel ... ok", match: 5 },
  { n: 8, text: "test pytest_summary ... ok", match: 6 },
  { n: 9, text: "test result: ok. 12 passed", match: 0 },
];

export function FindBarDemo() {
  const moveMatch = (delta: number) => {
    const total = findCount() ?? 0;
    if (total <= 0) return;
    const next = ((findCurrent() - 1 + delta + total) % total) + 1;
    findCurrent.set(next);
    findLog.set(`FIND / ${next} of ${total}`);
  };
  return (
    <View class="w-full gap-4">
      <Section title="Find in transcript" note="n next · p previous · Esc closes and restores scroll">
        <View class="w-full max-w-[820px] gap-2">
          {findOpen() ? (
            <FindBar
              query={findQuery()}
              matchCount={findCount()}
              currentIndex={findCurrent()}
              caseSensitive={findCase()}
              regex={findRegex()}
              error={findError()}
              suggestion={findCount() === 0 ? "pytest" : null}
              onQueryChange={(event) => {
                findQuery.set(event.query);
                findError.set(null);
                if (!event.query.trim()) {
                  findCount.set(null);
                  findLog.set("FIND / query cleared");
                } else {
                  const matches = findLines.filter((line) =>
                    line.text.includes(event.query),
                  ).length;
                  findCount.set(matches);
                  findCurrent.set(matches > 0 ? 1 : 0);
                  findLog.set(`FIND / ${matches > 0 ? 1 : 0} of ${matches}`);
                }
              }}
              onNext={() => moveMatch(1)}
              onPrev={() => moveMatch(-1)}
              onOptionsChange={(event) => {
                findCase.set(event.caseSensitive);
                findRegex.set(event.regex);
                findLog.set(
                  `OPTIONS / case ${event.caseSensitive ? "on" : "off"} · regex ${
                    event.regex ? "on" : "off"
                  }`,
                );
              }}
              onClose={() => {
                findOpen.set(false);
                findLog.set("CLOSE / scroll restored to line 2");
              }}
            />
          ) : (
            <View class="flex-row items-center gap-2 border-b border-border py-2">
              <Text class="font-mono text-xs text-muted-foreground">
                Find closed — transcript scroll restored.
              </Text>
              <Button
                label="Reopen find"
                size="xs"
                variant="outline"
                onPress={() => {
                  findOpen.set(true);
                  findLog.set("FIND / reopened");
                }}
              />
            </View>
          )}
          <View class="w-full flex-col border border-border bg-card">
            {findLines.map((line) => {
              const matched =
                findCount() !== null &&
                findCount()! > 0 &&
                line.match > 0 &&
                line.text.includes(findQuery());
              const current = matched && line.match === findCurrent();
              return (
                <View
                  class={`flex-row items-center gap-3 px-3 py-1 ${
                    current
                      ? "border-l-2 border-l-primary bg-accent"
                      : matched
                        ? "bg-accent"
                        : ""
                  }`}
                >
                  <Text class="w-6 shrink-0 text-right font-mono text-[11px] tabular-nums text-muted-foreground">
                    {line.n}
                  </Text>
                  <Text
                    class={`font-mono text-xs ${
                      current ? "font-bold text-accent-foreground" : "text-foreground"
                    }`}
                  >
                    {line.text}
                  </Text>
                  {current ? (
                    <Text class="ml-auto shrink-0 font-mono text-[10px] font-bold text-primary">
                      CURRENT
                    </Text>
                  ) : matched ? (
                    <Text class="ml-auto shrink-0 font-mono text-[10px] text-muted-foreground">
                      MATCH
                    </Text>
                  ) : null}
                </View>
              );
            })}
          </View>
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="No matches"
            size="xs"
            variant="outline"
            onPress={() => {
              findQuery.set("pytst");
              findCount.set(0);
              findCurrent.set(0);
              findError.set(null);
              findLog.set("NO MATCH / 0/0 · closest pytest");
            }}
          />
          <Button
            label="Regex error"
            size="xs"
            variant="outline"
            onPress={() => {
              findQuery.set("(pytest");
              findCount.set(null);
              findCurrent.set(0);
              findRegex.set(true);
              findError.set("Unclosed group at column 1 · missing )");
              findLog.set("REGEX / invalid pattern");
            }}
          />
          <Button
            label="Reset find"
            size="xs"
            variant="ghost"
            onPress={() => {
              findQuery.set("pytest");
              findCount.set(7);
              findCurrent.set(2);
              findCase.set(false);
              findRegex.set(false);
              findError.set(null);
              findLog.set("FIND / 2 of 7");
            }}
          />
        </View>
        <Mono>{findLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="No matches" note="0/0 + closest suggestion">
          <FindBar query="pytst" matchCount={0} currentIndex={0} suggestion="pytest" />
        </Cell>
        <Cell label="Invalid regex" note="Reason + Reset">
          <FindBar
            query="(pytest"
            matchCount={null}
            regex
            error="Unclosed group at column 1 · missing )"
          />
        </Cell>
        <Cell label="Options on" note="Case + regex pressed">
          <FindBar query="Pytest" matchCount={2} currentIndex={1} caseSensitive regex />
        </Cell>
      </View>
    </View>
  );
}

// AnchorRail
const anchorItems = signal<AnchorItem[]>([
  { id: "a1", label: "Fix the stream scroll jump", status: "completed" },
  { id: "a2", label: "Add a regression test", status: "failed" },
  { id: "a3", label: "Retry broken fixture", status: "cancelled" },
  { id: "a4", label: "Run the gallery suite", status: "completed", current: true },
  { id: "a5", label: "Summarize the diff", status: "completed" },
  { id: "a6", label: "Open a draft PR", status: "completed" },
]);
const anchorActive = signal("a4");
const anchorLog = signal("ANCHOR / a4 current");

function longAnchorItems(): AnchorItem[] {
  return Array.from({ length: 12 }, (_, index) => ({
    id: `l${index + 1}`,
    label: `Turn ${index + 1}: update the transcript controls`,
    status: (index === 7 ? "failed" : index === 9 ? "cancelled" : "completed") as AnchorItem["status"],
    current: index === 3,
  }));
}

export function AnchorRailDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Transcript anchor rail" note="[ / ] or ↑ / ↓ jumps · fewer than 3 hides the rail">
        <View class="relative h-[300px] w-full max-w-[720px] overflow-hidden border border-border bg-card">
          <View class="h-full w-full gap-2 overflow-hidden p-3 pr-8">
            <View class="flex-col gap-1 pb-2">
              <Text class="font-mono text-xs font-bold text-foreground">Conversation</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                {`${anchorItems().length} user turns · active ${anchorActive()}`}
              </Text>
            </View>
            {anchorItems().map((item) => (
              <View
                class={`w-full flex-col gap-0.5 border-l-2 px-2 py-1 ${
                  item.id === anchorActive()
                    ? "border-l-primary bg-secondary"
                    : "border-l-transparent"
                }`}
              >
                <Text class="font-mono text-xs font-bold text-foreground">{item.label}</Text>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  {`${item.status}${
                    item.status === "failed"
                      ? " · [!] fixture missing"
                      : item.status === "cancelled"
                        ? " · / cancelled by user"
                        : item.current
                          ? " · current"
                          : ""
                  }`}
                </Text>
              </View>
            ))}
          </View>
          <AnchorRail
            items={anchorItems()}
            minItems={3}
            position="right"
            onJump={(event) => {
              anchorActive.set(event.id);
              anchorLog.set(`JUMP / ${event.id}`);
            }}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Short (2)"
            size="xs"
            variant="outline"
            onPress={() => {
              anchorItems.set(anchorItems().slice(0, 2));
              anchorLog.set("HIDDEN / fewer than 3 anchors");
            }}
          />
          <Button
            label="Default (6)"
            size="xs"
            variant="ghost"
            onPress={() => {
              anchorItems.set([
                { id: "a1", label: "Fix the stream scroll jump", status: "completed" },
                { id: "a2", label: "Add a regression test", status: "failed" },
                { id: "a3", label: "Retry broken fixture", status: "cancelled" },
                { id: "a4", label: "Run the gallery suite", status: "completed", current: true },
                { id: "a5", label: "Summarize the diff", status: "completed" },
                { id: "a6", label: "Open a draft PR", status: "completed" },
              ]);
              anchorLog.set("ANCHOR / 6 turns");
            }}
          />
          <Button
            label="Long (12)"
            size="xs"
            variant="ghost"
            onPress={() => {
              anchorItems.set(longAnchorItems());
              anchorLog.set("ANCHOR / 12 turns compressed");
            }}
          />
        </View>
        <Mono>{anchorLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Status glyphs" note="Shape + color">
          <Text class="font-mono text-xs text-foreground">{"● current   ○ completed   ! failed   / cancelled"}</Text>
          <Text class="font-mono text-[11px] text-muted-foreground">
            The rail is absolute, 8 points wide, and never covers transcript text.
          </Text>
        </Cell>
        <Cell label="Position left" note="Mirrors the tooltip">
          <View class="w-full gap-2">
            <AnchorRail
              items={[
                { id: "p1", label: "First turn", status: "completed" },
                { id: "p2", label: "Second turn", status: "failed" },
                { id: "p3", label: "Third turn", status: "completed", current: true },
              ]}
              position="left"
            />
            <Text class="pl-4 font-mono text-[11px] text-muted-foreground">
              Focus the rail and press ] to jump.
            </Text>
          </View>
        </Cell>
      </View>
    </View>
  );
}

// SettingsList
const settingsSearch = signal("");
const settingsTheme = signal("system");
const settingsDensity = signal("comfortable");
const settingsNotifications = signal(true);
const settingsAutoCompact = signal(true);
const settingsSaving = signal<string | null>(null);
const settingsError = signal<string | null>(null);
const settingsLog = signal("SETTINGS / ready");

function settingsGroups(): SettingsGroup[] {
  return [
    {
      title: "GENERAL",
      rows: [
        {
          id: "theme",
          label: "Appearance",
          description: "Palette used across the workbench.",
          keywords: ["theme", "color", "dark", "light"],
          control: {
            kind: "segmented",
            value: settingsTheme(),
            options: [
              { value: "system", label: "System" },
              { value: "light", label: "Light" },
              { value: "dark", label: "Dark" },
            ],
          },
        },
        {
          id: "density",
          label: "Density",
          description: "Row height in lists and inspection panels.",
          keywords: ["compact", "spacious", "rows"],
          control: {
            kind: "segmented",
            value: settingsDensity(),
            options: [
              { value: "compact", label: "Compact" },
              { value: "comfortable", label: "Comfortable" },
            ],
          },
        },
        {
          id: "notifications",
          label: "Notifications",
          description: "Notify when a turn finishes, needs you, or fails.",
          keywords: ["alerts", "desktop", "permission"],
          control: { kind: "switch", checked: settingsNotifications() },
          saving: settingsSaving() === "notifications",
          error:
            settingsError() === "notifications"
              ? "Could not save · permission denied"
              : null,
        },
      ],
    },
    {
      title: "AGENT",
      rows: [
        {
          id: "autocompact",
          label: "Auto-compact",
          description: "Summarize long turns before context fills up.",
          keywords: ["context", "summary", "compact"],
          control: { kind: "switch", checked: settingsAutoCompact() },
        },
        {
          id: "manual-compact",
          label: "Manual compaction",
          description: "Run /compact on demand.",
          keywords: ["context", "compact"],
          disabled: true,
          disabledReason: "This host cannot compact manually.",
          control: { kind: "button", label: "Compact" },
        },
        {
          id: "model",
          label: "Default model",
          description: "Model used for new sessions.",
          keywords: ["gpt", "model", "effort"],
          control: { kind: "value", value: "gpt-6.2-sol · medium" },
        },
        {
          id: "docs",
          label: "Keybindings reference",
          description: "Open the shortcut list in a new pane.",
          keywords: ["shortcuts", "keys"],
          control: { kind: "link", label: "Open" },
        },
      ],
    },
  ];
}

export function SettingsListDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Settings page" note="Search by name, description or keywords · changes save immediately">
        <View class="w-full max-w-[760px]">
          <SettingsList
            title="Appearance"
            purpose="Choose how the workbench is drawn and when it notifies you."
            groups={settingsGroups()}
            search={settingsSearch()}
            onSearchChange={(event) => {
              settingsSearch.set(event.query);
              settingsLog.set(`SEARCH / ${event.query || "all"}`);
            }}
            onChange={(event) => {
              settingsLog.set(`CHANGE / ${event.id} = ${event.value}`);
              if (event.id === "theme") settingsTheme.set(event.value);
              if (event.id === "density") settingsDensity.set(event.value);
              if (event.id === "notifications") {
                settingsNotifications.set(event.value === "true");
                settingsError.set(null);
              }
              if (event.id === "autocompact") settingsAutoCompact.set(event.value === "true");
              if (event.id === "docs") settingsLog.set("LINK / keybindings reference");
            }}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Search compact"
            size="xs"
            variant="outline"
            onPress={() => {
              settingsSearch.set("compact");
              settingsLog.set("SEARCH / compact");
            }}
          />
          <Button
            label="No results"
            size="xs"
            variant="outline"
            onPress={() => {
              settingsSearch.set("zzzz");
              settingsLog.set("SEARCH / no results");
            }}
          />
          <Button
            label="Simulate saving"
            size="xs"
            variant="ghost"
            onPress={() => {
              settingsSaving.set("notifications");
              settingsError.set(null);
              settingsLog.set("SAVING / notifications");
            }}
          />
          <Button
            label="Simulate save error"
            size="xs"
            variant="ghost"
            onPress={() => {
              settingsSaving.set(null);
              settingsNotifications.set(true);
              settingsError.set("notifications");
              settingsLog.set("ROLLBACK / notifications restored to true");
            }}
          />
          <Button
            label="Clear search and states"
            size="xs"
            variant="ghost"
            onPress={() => {
              settingsSearch.set("");
              settingsSaving.set(null);
              settingsError.set(null);
              settingsLog.set("SETTINGS / reset");
            }}
          />
        </View>
        <Mono>{settingsLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Single row" note="Ungrouped">
          <SettingsList
            rows={[
              {
                id: "single",
                label: "Wrap long lines",
                description: "Soft-wrap output at the pane width.",
                control: { kind: "switch", checked: false },
              },
            ]}
          />
        </Cell>
        <Cell label="Disabled" note="Muted + reason">
          <SettingsList
            rows={[
              {
                id: "unavailable",
                label: "Manual compaction",
                description: "Run /compact on demand.",
                disabled: true,
                disabledReason: "This host cannot compact manually.",
                control: { kind: "button", label: "Compact" },
              },
            ]}
          />
        </Cell>
        <Cell label="Narrow" note="Rows stack label above control">
          <View class="w-full max-w-[300px]">
            <SettingsList
              title="Appearance"
              purpose="Narrow layout keeps the same skeleton."
              groups={[
                {
                  title: "GENERAL",
                  rows: [
                    {
                      id: "n1",
                      label: "Theme",
                      description: "Light, dark or follow the system.",
                      control: {
                        kind: "segmented",
                        value: "system",
                        options: [
                          { value: "system", label: "System" },
                          { value: "light", label: "Light" },
                          { value: "dark", label: "Dark" },
                        ],
                      },
                    },
                  ],
                },
              ]}
            />
          </View>
        </Cell>
      </View>
    </View>
  );
}

// ThemeSwatches
const swatchValue = signal("ascii-light");
const swatchPreview = signal<string | null>(null);
const swatchLog = signal("THEME / ascii-light");
const themeFontLog = signal("FONTS / idle");
const swatchThemes: ThemeOption[] = [
  {
    id: "auto",
    name: "Auto",
    description: "Follow the system appearance.",
    palette: "auto",
    badge: "System",
  },
  {
    id: "ascii-light",
    name: "ASCII Terminal",
    description: "Paper and carbon with the signal orange.",
    palette: "asciiLight",
    badge: "Default",
  },
  {
    id: "ascii-dark",
    name: "ASCII Dark",
    description: "Carbon surface for low light.",
    palette: "asciiDark",
  },
  {
    id: "monochrome",
    name: "Monochrome",
    description: "Black, white and grays only.",
    palette: "monochromeLight",
  },
  {
    id: "custom",
    name: "Custom theme file",
    description: "Load a theme.json from the app.",
    palette: "app",
    disabled: true,
    disabledReason: "No theme file is loaded in this gallery.",
  },
];

export function ThemeSwatchesDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Runtime font overrides" note="selectTheme(id, fonts) / setFonts / resetFonts">
        <View class="w-full flex-col gap-2" testID="theme-font-samples">
          <Text testID="theme-font-mono" class="font-mono text-primary">
            Mono sample / code 0123
          </Text>
          <Text testID="theme-font-display" class="font-display text-lg">
            Display sample
          </Text>
          <Text testID="theme-font-sans" class="font-sans text-sm">
            Sans sample
          </Text>
        </View>
        <View class="flex-row flex-wrap gap-2">
          <Button
            label="Select ASCII theme"
            size="sm"
            variant="outline"
            onPress={() => {
              Theme.selectTheme("ascii");
              themeFontLog.set("FONTS / ascii defaults");
            }}
          />
          <Button
            label="Apply runtime fonts"
            size="sm"
            variant="outline"
            onPress={() => {
              Theme.selectTheme("ascii", {
                fontMono: "\"Menlo\", monospace",
                fontDisplay: "Georgia, serif",
                fontSans: "system-ui, sans-serif",
              });
              themeFontLog.set("FONTS / Menlo + Georgia + system-ui");
            }}
          />
          <Button
            label="Change mono font"
            size="sm"
            variant="outline"
            onPress={() => {
              Theme.setFonts({ fontMono: "\"Courier New\", monospace" });
              themeFontLog.set("FONTS / Courier New, Georgia preserved");
            }}
          />
          <Button
            label="Reset runtime fonts"
            size="sm"
            variant="outline"
            onPress={() => {
              Theme.resetFonts();
              themeFontLog.set("FONTS / reset to selected theme");
            }}
          />
        </View>
        <Mono>{themeFontLog()}</Mono>
      </Section>
      <Section title="Appearance" note="Hover previews only · click, Enter or Space selects · ← → moves focus">
        <View class="w-full max-w-[980px]">
          <ThemeSwatches
            themes={swatchThemes}
            value={swatchValue()}
            onPreview={(event) => {
              swatchPreview.set(event.id);
              if (event.id) swatchLog.set(`PREVIEW / ${event.id}`);
            }}
            onSelect={(event) => {
              swatchValue.set(event.id);
              if (event.id === "ascii-light") {
                Theme.selectTheme("ascii");
                setColorScheme("light");
              } else if (event.id === "ascii-dark") {
                Theme.selectTheme("ascii");
                setColorScheme("dark");
              } else if (event.id === "monochrome") {
                Theme.selectTheme("monochrome");
              } else if (event.id === "auto") {
                Theme.selectTheme("ascii");
              }
              swatchLog.set(`SELECT / ${event.id} · ${colorScheme()}`);
            }}
          />
        </View>
        <Mono>{`${swatchLog()} · preview ${swatchPreview() ?? "none"} · scheme ${colorScheme()}`}</Mono>
      </Section>
      <Section title="Localized labels" note="labels + paletteLabel overrides">
        <View class="w-full max-w-[260px]">
          <ThemeSwatches
            themes={[
              {
                id: "auto",
                name: "自动",
                description: "跟随系统外观。",
                palette: "auto",
                paletteLabel: "跟随系统明暗",
              },
              {
                id: "ascii-light",
                name: "ASCII 浅色",
                description: "纸面与碳黑，配信号橙。",
                palette: "asciiLight",
                paletteLabel: "ASCII 浅色",
                badge: "默认",
              },
              {
                id: "monochrome",
                name: "单色",
                description: "仅黑白灰。",
                palette: "monochromeLight",
                paletteLabel: "单色浅色",
                disabled: true,
                disabledReason: "未加载主题文件。",
              },
            ]}
            value="ascii-light"
            labels={{
              current: "[✓] 当前",
              auto: "[A] 自动",
              unavailable: "[i] 不可用",
              group: "主题",
              currentSpoken: "当前主题",
              unavailableSpoken: "不可用",
            }}
          />
        </View>
      </Section>
      <Section title="688px width" note="Three cards wrap without clipping">
        <View class="w-full max-w-[688px]" testID="theme-swatches-688">
          <ThemeSwatches
            themes={[
              { id: "alpha", name: "Alpha", palette: "asciiLight" },
              { id: "beta", name: "Beta", palette: "asciiDark" },
              { id: "gamma", name: "Gamma", palette: "monochromeLight" },
            ]}
            value="alpha"
          />
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Narrow" note="Cards wrap to one column">
          <View class="w-full max-w-[260px]">
            <ThemeSwatches
              themes={swatchThemes.slice(0, 3)}
              value="ascii-light"
            />
          </View>
        </Cell>
        <Cell label="Current marker" note="1px primary frame + [✓] text">
          <Text class="font-mono text-[11px] text-muted-foreground">
            Current is encoded twice: a 1px primary frame and the `[✓] Current` label, so it is
            readable without color. The mini workbench uses the theme's real background, card,
            foreground, muted, primary and input tokens.
          </Text>
        </Cell>
        <Cell label="Disabled" note="Muted + reason">
          <ThemeSwatches themes={swatchThemes.slice(4)} />
        </Cell>
      </View>
    </View>
  );
}

// PermissionCard
const permissionStatus = signal<PermissionStatus>("notAsked");
const permissionSupported = signal(true);
const permissionLog = signal("PERMISSION / not asked");
const permissionEvents: PermissionEvent[] = [
  {
    id: "finished",
    label: "Turn finished",
    description: "One notice when a long run completes.",
  },
  {
    id: "needs-you",
    label: "Needs your approval or answer",
    description: "Only when the run is blocked on you.",
  },
  {
    id: "error",
    label: "Error",
    description: "When a run stops with a failure.",
  },
];

export function PermissionCardDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Notification permission" note="Only real triggers · unsupported platforms never show a request button">
        <View class="w-full max-w-[620px]">
          <PermissionCard
            status={permissionStatus()}
            supported={permissionSupported()}
            events={permissionEvents}
            onRequest={() => {
              permissionStatus.set("granted");
              permissionLog.set("REQUEST / granted");
            }}
            onTest={() => permissionLog.set("TEST / notification requested")}
            onDisable={() => {
              permissionStatus.set("disabled");
              permissionLog.set("DISABLE / notifications off, can be re-enabled");
            }}
            onOpenSettings={() => permissionLog.set("SETTINGS / open system notification settings")}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Not asked"
            size="xs"
            variant="outline"
            onPress={() => {
              permissionSupported.set(true);
              permissionStatus.set("notAsked");
              permissionLog.set("STATE / not asked");
            }}
          />
          <Button
            label="Granted"
            size="xs"
            variant="outline"
            onPress={() => {
              permissionSupported.set(true);
              permissionStatus.set("granted");
              permissionLog.set("STATE / granted");
            }}
          />
          <Button
            label="Denied"
            size="xs"
            variant="outline"
            onPress={() => {
              permissionSupported.set(true);
              permissionStatus.set("denied");
              permissionLog.set("STATE / denied");
            }}
          />
          <Button
            label="Disabled"
            size="xs"
            variant="outline"
            onPress={() => {
              permissionSupported.set(true);
              permissionStatus.set("disabled");
              permissionLog.set("STATE / disabled");
            }}
          />
          <Button
            label="Unsupported"
            size="xs"
            variant="ghost"
            onPress={() => {
              permissionSupported.set(false);
              permissionLog.set("STATE / unsupported platform");
            }}
          />
        </View>
        <Mono>{permissionLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Granted" note="Test runs spinner, then [OK]">
          <PermissionCard status="granted" events={permissionEvents} />
        </Cell>
        <Cell label="Denied" note="System settings path">
          <PermissionCard status="denied" events={permissionEvents} />
        </Cell>
        <Cell label="Unsupported" note="No request button + reason">
          <PermissionCard supported={false} />
        </Cell>
      </View>
    </View>
  );
}

// CommandMeta
const commandStatus = signal<CommandMetaStatus>("running");
const commandBackground = signal(false);
const commandExit = signal<number | null>(null);
const commandLog = signal("COMMAND / running");

export function CommandMetaDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Terminal command" note="Never truncates · Ctrl+B backgrounds · Kill asks once">
        <View class="w-full max-w-[720px]">
          <CommandMeta
            description="Run the full test suite"
            command="cargo test --all-features --workspace --no-fail-fast -- --nocapture"
            cwd="~/code/nsh-glyph/crates/ui"
            duration="1m 04s"
            status={commandStatus()}
            exitCode={commandExit()}
            background={commandBackground()}
            backgroundKey="Ctrl+B"
            onBackground={() => {
              commandBackground.set(true);
              commandLog.set("BACKGROUND / moved to background · View output");
            }}
            onKill={() => {
              commandBackground.set(false);
              commandStatus.set("cancelled");
              commandExit.set(null);
              commandLog.set("KILL / confirmed, output discarded");
            }}
            onViewOutput={() => commandLog.set("OUTPUT / open background view")}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Running"
            size="xs"
            variant="outline"
            onPress={() => {
              commandStatus.set("running");
              commandBackground.set(false);
              commandExit.set(null);
              commandLog.set("STATE / running");
            }}
          />
          <Button
            label="Completed"
            size="xs"
            variant="outline"
            onPress={() => {
              commandStatus.set("completed");
              commandBackground.set(false);
              commandExit.set(0);
              commandLog.set("STATE / exit 0");
            }}
          />
          <Button
            label="Failed"
            size="xs"
            variant="outline"
            onPress={() => {
              commandStatus.set("failed");
              commandBackground.set(false);
              commandExit.set(101);
              commandLog.set("STATE / exit 101");
            }}
          />
          <Button
            label="Timed out"
            size="xs"
            variant="outline"
            onPress={() => {
              commandStatus.set("timedOut");
              commandBackground.set(false);
              commandExit.set(null);
              commandLog.set("STATE / timed out");
            }}
          />
          <Button
            label="Cancelled"
            size="xs"
            variant="ghost"
            onPress={() => {
              commandStatus.set("cancelled");
              commandBackground.set(false);
              commandExit.set(null);
              commandLog.set("STATE / cancelled");
            }}
          />
        </View>
        <Mono>{commandLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Completed" note="exit 0">
          <CommandMeta
            description="Check formatting"
            command="cargo fmt --check"
            cwd="~/code/nsh-glyph"
            duration="0.8s"
            status="completed"
            exitCode={0}
          />
        </Cell>
        <Cell label="Failed" note="[!] + exit code">
          <CommandMeta
            description="Run tests"
            command="cargo test"
            cwd="~/code/nsh-glyph"
            duration="7.1s"
            status="failed"
            exitCode={101}
          />
        </Cell>
        <Cell label="Backgrounded" note="[BG] + View output">
          <CommandMeta
            description="Dev server"
            command="uv run dev --port 5173"
            cwd="~/code/nsh-glyph"
            duration="2m 18s"
            status="backgrounded"
            background
          />
        </Cell>
      </View>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Timed out" note="Move to background and continue">
          <CommandMeta
            description="Package release"
            command="cargo package --workspace"
            cwd="~/code/nsh-glyph"
            duration="5m 00s"
            status="timedOut"
          />
        </Cell>
        <Cell label="Cancelled" note="Quiet slash">
          <CommandMeta
            description="Long search"
            command="rg --files /tmp/archive | wc -l"
            cwd="~/code/nsh-glyph"
            duration="0.4s"
            status="cancelled"
          />
        </Cell>
        <Cell label="Long command" note="Wraps, never truncates">
          <CommandMeta
            description="One long command"
            command="cargo test --all-features --workspace --no-fail-fast -- --nocapture --test-threads=1"
            cwd="~/code/nsh-ascii-Yuze0101/p1-agent-0.4"
            duration="1m 04s"
            status="running"
          />
        </Cell>
      </View>
    </View>
  );
}

export function AgentP1Demo(props: { name: string }) {
  const terminal = platform.idiom === "terminal";
  const wrap = (children: JSX.Element) => (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>{children}</View>
  );
  switch (props.name) {
    case "HintNote":
      return wrap(<HintNoteDemo />);
    case "PasteChip":
      return wrap(<PasteChipDemo />);
    case "ImageAttachmentCard":
      return wrap(<ImageAttachmentCardDemo />);
    case "DraftChip":
      return wrap(<DraftChipDemo />);
    case "StepGroup":
      return wrap(<StepGroupDemo />);
    case "KeyValueList":
      return wrap(<KeyValueListDemo />);
    case "CommentThread":
      return wrap(<CommentThreadDemo />);
    case "ChangeSummary":
      return wrap(<ChangeSummaryDemo />);
    case "FilterBar":
      return wrap(<FilterBarDemo />);
    case "ViewToolbar":
      return wrap(<ViewToolbarDemo />);
    case "FindBar":
      return wrap(<FindBarDemo />);
    case "AnchorRail":
      return wrap(<AnchorRailDemo />);
    case "SettingsList":
      return wrap(<SettingsListDemo />);
    case "ThemeSwatches":
      return wrap(<ThemeSwatchesDemo />);
    case "PermissionCard":
      return wrap(<PermissionCardDemo />);
    case "CommandMeta":
      return wrap(<CommandMetaDemo />);
    default:
      return null;
  }
}
