import type { JSX } from "nsh";
import { platform, signal, Text, View } from "nsh";
import {
  AttachmentStrip,
  Button,
  Checklist,
  DecisionCard,
  ElapsedTimer,
  ErrorState,
  ListPicker,
  NoticeBanner,
  QuestionForm,
  QueueList,
  ReconnectBar,
  RefChip,
  ReviewFileList,
  SecretField,
  ShimmerLabel,
  type AttachmentItem,
  type ChecklistItem,
  type QuestionAnswer,
} from "nsh-glyph";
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

// RefChip
const refRemoved = signal(false);
const refLog = signal("REF / idle");

export function RefChipDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Reference chips" note="Preview / × or Backspace removes / plain text writes back">
        <View class="flex-row flex-wrap items-center gap-3">
          <RefChip
            kind="file"
            label="src/auth.ts"
            range="20-45"
            removed={refRemoved()}
            onOpen={() => refLog.set("OPEN / src/auth.ts#20-45")}
            onRemove={() => {
              refRemoved.set(true);
              refLog.set("REMOVED / plain @src/auth.ts#20-45 kept");
            }}
          />
          <RefChip
            kind="directory"
            label="crates/ui/src/agent"
            onOpen={() => refLog.set("OPEN / crates/ui/src/agent")}
            onRemove={() => refLog.set("REMOVED / directory chip")}
          />
          <RefChip kind="symbol" label="parse_unified_patch" range="12" onRemove={() => refLog.set("REMOVED / symbol chip")} />
          <Button
            label="Restore chip"
            variant="ghost"
            size="xs"
            onPress={() => {
              refRemoved.set(false);
              refLog.set("REF / restored");
            }}
          />
        </View>
        <Mono>{refLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Removed" note="Plain text, no chip">
          <RefChip kind="file" label="src/auth.ts" range="20-45" removed />
        </Cell>
        <Cell label="Loading" note="Preview request in flight">
          <RefChip kind="file" label="src/tool_call.rs" loading />
        </Cell>
        <Cell label="Failed" note="[!] keeps the path visible">
          <RefChip kind="file" label="src/missing.rs" failed />
        </Cell>
      </View>
    </View>
  );
}

// AttachmentStrip
const attachmentItems = signal<AttachmentItem[]>([
  {
    id: "a1",
    name: "screenshot.png",
    kind: "image" as const,
    sizeBytes: 5_400_000,
    optimizedBytes: 3_900_000,
    state: "optimized" as const,
    thumbnail:
      "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
  },
  { id: "a2", name: "notes.md", kind: "text" as const, sizeBytes: 18_400, state: "ready" as const },
  {
    id: "a3",
    name: "manual.pdf",
    kind: "pdf" as const,
    sizeBytes: 24_000_000,
    state: "rejected" as const,
    reason: "Exceeds 20 MB message budget",
  },
]);
const attachmentLog = signal("ATTACH / 3 staged");
let attachmentSeq = 4;

export function AttachmentStripDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Staged attachments" note="Add / remove / inspect optimization">
        <AttachmentStrip
          items={attachmentItems()}
          maxCount={8}
          maxBytes={20 * 1024 * 1024}
          optimizeAboveBytes={4 * 1024 * 1024}
          accessibilityLabel="Staged attachments"
          onAdd={() => {
            const next = attachmentSeq++;
            attachmentItems.set([
              ...attachmentItems(),
              {
                id: `a${next}`,
                name: `capture-${next}.png`,
                kind: "image" as const,
                sizeBytes: 1_200_000,
                state: "ready" as const,
              },
            ]);
            attachmentLog.set(`ADDED / capture-${next}.png`);
          }}
          onRemove={(event) => {
            attachmentItems.set(attachmentItems().filter((item) => item.id !== event.id));
            attachmentLog.set(`REMOVED / ${event.id}`);
          }}
          onInspect={(event) => attachmentLog.set(`INSPECT / ${event.id}`)}
        />
        <Mono>{attachmentLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Adding" note="One transfer in flight">
          <AttachmentStrip
            items={[
              { id: "b1", name: "diagram.png", kind: "image", sizeBytes: 2_100_000, state: "adding" },
            ]}
            adding
            onRemove={() => {}}
          />
        </Cell>
        <Cell label="Empty" note="No files staged">
          <AttachmentStrip items={[]} onAdd={() => {}} />
        </Cell>
      </View>
    </View>
  );
}

// QueueList
const queueItems = signal([
  { id: "q1", text: "Also update the changelog" },
  { id: "q2", text: "Run the full gallery suite" },
  { id: "q3", text: "Open a draft PR when green" },
]);
const queueLog = signal("QUEUE / 3 waiting");
const queueCollapsed = signal(false);
const queueEditing = signal<string | null>(null);
const queueInserted = signal<string | null>(null);

export function QueueListDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Queued follow-ups" note="Take back / delete / Alt+↑↓ or drag to reorder">
        <QueueList
          items={queueItems()}
          collapsed={queueCollapsed()}
          maxVisible={2}
          editing={queueEditing()}
          inserted={queueInserted()}
          onCollapseChange={(event) => queueCollapsed.set(event.collapsed)}
          onEdit={(event) => {
            queueEditing.set(event.id);
            queueLog.set(`EDIT / ${event.id}`);
          }}
          onTakeBack={(event) => {
            queueItems.set(queueItems().filter((item) => item.id !== event.id));
            queueEditing.set(null);
            queueLog.set(`TAKE BACK / ${event.text}`);
          }}
          onRemove={(event) => {
            queueItems.set(queueItems().filter((item) => item.id !== event.id));
            queueLog.set(`REMOVED / ${event.id}`);
          }}
          onReorder={(event) => {
            const ordered = event.order
              .map((id) => queueItems().find((item) => item.id === id))
              .filter((item): item is { id: string; text: string } => Boolean(item));
            queueItems.set(ordered);
            queueLog.set(`REORDER / ${event.order.join(" < ")}`);
          }}
        />
        <Mono>{queueLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Inserted" note="● confirmation before silence">
          <QueueList
            items={[{ id: "i1", text: "Refine the diff header" }]}
            inserted="i1"
            onRemove={() => {}}
          />
        </Cell>
        <Cell label="Multiple inserted" note="Numbered 1/2 · Withdraw calls back only">
          <QueueList
            items={[
              { id: "m1", text: "Keep the run active while editing" },
              { id: "m2", text: "Preserve the queued order" },
            ]}
            insertedIds={["m1", "m2"]}
            withdrawLabel="Withdraw"
            takeBackLabel="Pull"
            deleteLabel="Drop"
            onWithdraw={(event) => queueLog.set(`WITHDRAW / ${event.id}`)}
            onRemove={() => {}}
          />
        </Cell>
        <Cell label="Empty" note="Nothing queued">
          <QueueList items={[]} />
        </Cell>
        <Cell label="Editing" note="Row text is being edited">
          <QueueList
            items={[{ id: "e1", text: "Tweak the cancel copy" }]}
            editing="e1"
            onRemove={() => {}}
          />
        </Cell>
      </View>
      <Text class="font-mono text-[11px] text-muted-foreground">
        Hosts that cannot steer mid-turn omit insertedIds; no confirmation row appears. A single
        inserted correction keeps the legacy `inserted` prop.
      </Text>
    </View>
  );
}

// Checklist
const checklistTasks = signal<ChecklistItem[]>([
  { id: "t1", label: "Read the failing spec", status: "completed" as const },
  { id: "t2", label: "Patch the composer guard", status: "inProgress" as const },
  { id: "t3", label: "Run the gallery suite", status: "pending" as const },
  { id: "t4", label: "Verify in TUI", status: "blocked" as const, note: "needs terminal host" },
]);
const checklistLog = signal("CHECKLIST / 1 of 4 done");

export function ChecklistDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Task list" note="Click a row to toggle / progress readout">
        <Checklist
          title="P0 verification"
          items={checklistTasks()}
          onCheckedChange={(event) => {
            checklistTasks.set(
              checklistTasks().map((item) =>
                item.id === event.id
                  ? { ...item, status: event.completed ? ("completed" as const) : ("pending" as const) }
                  : item,
              ),
            );
            const done = checklistTasks().filter((item) => item.status === "completed").length;
            checklistLog.set(`CHECKLIST / ${done} of ${checklistTasks().length} done`);
          }}
        />
        <Mono>{checklistLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Collapsed" note="Folded summary">
          <Checklist
            title="Release checklist"
            items={[
              { id: "c1", label: "Build the crate", status: "completed" },
              { id: "c2", label: "Run gallery tests", status: "completed" },
              { id: "c3", label: "Tag the release", status: "pending" },
            ]}
            defaultCollapsed
          />
        </Cell>
        <Cell label="Show more" note="maxVisible=2">
          <Checklist
            title="Inbox triage"
            maxVisible={2}
            items={[
              { id: "d1", label: "Read the transcript", status: "completed" },
              { id: "d2", label: "Patch ToolCall", status: "inProgress" },
              { id: "d3", label: "Check Tree file mode", status: "pending" },
              { id: "d4", label: "Summarize for review", status: "pending" },
            ]}
          />
        </Cell>
      </View>
    </View>
  );
}

// DecisionCard
const decisionOptions = [
  { id: "allow-once", label: "Allow once", kind: "outline" as const, safe: false },
  { id: "allow-session", label: "Allow for session", kind: "outline" as const, safe: false },
  { id: "deny", label: "Deny", kind: "destructive" as const, safe: true },
];
const decisionStatus = signal<"pending" | "submitting" | "decided" | "expired">("pending");
const decisionSelected = signal<string | null>("deny");
const decisionDecided = signal<string | null>(null);
const decisionNote = signal("");
const decisionLog = signal("DECISION / awaiting");

export function DecisionCardDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Command approval" note="Safe option focused by default / 1–9, Enter and Esc work">
        <DecisionCard
          tone="danger"
          title="Run cargo clean?"
          toneLabel="! Irreversible"
          status={decisionStatus()}
          body="This removes every build artifact under the workspace target directory."
          preview="$ cargo clean --manifest-path crates/ui/Cargo.toml"
          options={decisionOptions}
          selected={decisionSelected()}
          decided={decisionDecided()}
          showNote
          note={decisionNote()}
          notePlaceholder="Tell the agent why, or what to do instead"
          onSelect={(event) => decisionSelected.set(event.option)}
          onNoteChange={(event) => decisionNote.set(event.note)}
          onDecide={(event) => {
            decisionStatus.set("decided");
            decisionSelected.set(event.option);
            decisionDecided.set(event.option);
            decisionLog.set(`DECIDED / ${event.option}${event.note ? ` · ${event.note}` : ""}`);
          }}
          onCancel={() => {
            decisionStatus.set("pending");
            decisionDecided.set(null);
            decisionLog.set("CANCELLED / decision dismissed");
          }}
        />
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Reset decision"
            variant="outline"
            size="xs"
            onPress={() => {
              decisionStatus.set("pending");
              decisionDecided.set(null);
              decisionSelected.set("deny");
              decisionLog.set("DECISION / awaiting");
            }}
          />
          <Button
            label="Expire"
            variant="ghost"
            size="xs"
            onPress={() => {
              decisionStatus.set("expired");
              decisionLog.set("EXPIRED / decision window closed");
            }}
          />
          <Mono>{decisionLog()}</Mono>
        </View>
      </Section>
      <Section title="Narrow width" note="Options wrap and hints stay visible at 280px">
        <View class="w-full max-w-[280px]" testID="decision-card-narrow">
          <DecisionCard
            tone="danger"
            title="Run cargo clean?"
            status="pending"
            preview="$ cargo clean"
            options={[
              { id: "allow-once", label: "Allow once", kind: "outline" },
              { id: "allow-session", label: "Allow for session", kind: "outline" },
              { id: "always-allow", label: "Always allow", kind: "outline" },
              { id: "deny", label: "Deny", kind: "destructive", safe: true },
            ]}
            showNote
            noteLabel="Reason or note"
            notePlaceholder="Optional note for the decision"
          />
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Submitting" note="Button locked while sending">
          <DecisionCard
            tone="caution"
            title="Allow network access?"
            status="submitting"
            preview="$ curl https://api.example.com/v1/models"
            options={decisionOptions.slice(0, 2)}
          />
        </Cell>
        <Cell label="Expired" note="No longer actionable">
          <DecisionCard
            tone="neutral"
            title="Trust this workspace?"
            status="expired"
            body="The approval window closed before an answer arrived."
            options={decisionOptions.slice(1)}
          />
        </Cell>
      </View>
    </View>
  );
}

// QuestionForm
const surveyQuestions = [
  {
    id: "store",
    title: "Which local store should the review panel use?",
    description: "The choice only affects this workspace.",
    kind: "single" as const,
    options: [
      { id: "sqlite", label: "SQLite", description: "single file, no daemon" },
      { id: "postgres", label: "Postgres", description: "requires a local server" },
    ],
  },
  {
    id: "checks",
    title: "Which checks should block a merge?",
    kind: "multiple" as const,
    options: [
      { id: "tests", label: "Unit tests" },
      { id: "lint", label: "Clippy" },
      { id: "tui", label: "TUI snapshot" },
    ],
  },
  {
    id: "notes",
    title: "Anything else the agent should know?",
    kind: "text" as const,
    placeholder: "Optional context",
  },
];
const questionLog = signal("QUESTIONS / waiting for an answer");

export function QuestionFormDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Agent questions" note="Single / multiple / text / next and skip">
        <QuestionForm
          questions={surveyQuestions}
          allowSkip
          allowCancel
          onChange={(event) =>
            questionLog.set(
              `CHANGED / ${event.answers.length} question${event.answers.length === 1 ? "" : "s"} touched`,
            )
          }
          onSubmit={(event) =>
            questionLog.set(
              `SUBMITTED / ${event.answers.map((answer: QuestionAnswer) => `${answer.questionId}=${(answer.values ?? []).join(",") || answer.text || ""}`).join(" ")}`,
            )
          }
          onSkip={(event) => questionLog.set(`SKIPPED / ${event.answers.length} answered`)}
          onCancel={() => questionLog.set("CANCELLED / questions dismissed")}
        />
        <Mono>{questionLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Answered" note="Read-back view">
          <QuestionForm
            questions={surveyQuestions.slice(0, 2)}
            answered
            defaultValue={[
              { questionId: "store", values: ["sqlite"] },
              { questionId: "checks", values: ["tests", "lint"] },
            ]}
          />
        </Cell>
        <Cell label="Validation" note="Red frame and reason">
          <QuestionForm
            questions={surveyQuestions.slice(0, 1)}
            invalidReason="Choose one option to continue."
          />
        </Cell>
      </View>
    </View>
  );
}

// ElapsedTimer
const timerRunning = signal(true);

export function ElapsedTimerDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Elapsed readouts" note="tabular numerals / injectable clock">
        <View class="flex-row flex-wrap items-center gap-6">
          <ElapsedTimer startedAtMs={1000} nowMs={8400} running={timerRunning()} label="Worked for" />
          <ElapsedTimer elapsedMs={64_000} />
          <ElapsedTimer elapsedMs={3_720_000} />
          <ElapsedTimer elapsedMs={500} compact />
        </View>
        <View class="flex-row flex-wrap items-center gap-3">
          <Button
            label={timerRunning() ? "Pause timer" : "Resume timer"}
            variant="outline"
            size="xs"
            onPress={() => timerRunning.set(!timerRunning())}
          />
          <Mono>{timerRunning() ? "RUNNING / injectable clock frozen" : "PAUSED / focus lost"}</Mono>
        </View>
      </Section>
      <Section title="Countdown" note="Deadline or explicit remaining / expiry marks [!]">
        <View class="flex-row flex-wrap items-center gap-6">
          <ElapsedTimer endsAtMs={76_000} nowMs={1_000} label="Expires in" />
          <ElapsedTimer remainingMs={12_000} label="Expires in" compact />
          <ElapsedTimer endsAtMs={1_000} nowMs={2_000} label="Expires in" />
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Paused" note="Freezes on blur">
          <ElapsedTimer elapsedMs={12_400} running paused label="Paused for" />
        </Cell>
        <Cell label="Timeout" note="Orange underline and [!]">
          <ElapsedTimer elapsedMs={30_500} running timeoutMs={20_000} label="Timed out after" />
        </Cell>
        <Cell label="Compact" note="Inline header size">
          <ElapsedTimer elapsedMs={4200} running={false} compact timeoutMs={1000} />
        </Cell>
      </View>
    </View>
  );
}

// ShimmerLabel
const shimmerRunning = signal(true);

export function ShimmerLabelDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Activity labels" note="Braille frame + shade wave / reduced motion freezes">
        <View class="flex-row flex-wrap items-center gap-6">
          <ShimmerLabel
            label={shimmerRunning() ? "Compacting" : "Compaction paused"}
            state="running"
            count="3/7"
            slowed={!shimmerRunning()}
          />
          <ShimmerLabel label="Patch applied" state="success" />
          <ShimmerLabel label="Build failed" state="failed" count="2/5" />
          <ShimmerLabel label="Cancelled" state="cancelled" />
        </View>
        <View class="flex-row items-center gap-3">
          <Button
            label={shimmerRunning() ? "Slow frames" : "Normal frames"}
            variant="outline"
            size="xs"
            onPress={() => shimmerRunning.set(!shimmerRunning())}
          />
          <Mono>{shimmerRunning() ? "FRAME / 90ms" : "FRAME / slowed"}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Reduced motion" note="Static bold label">
          <ShimmerLabel label="Waiting on approval" state="running" animated={false} count="1/3" />
        </Cell>
        <Cell label="Success" note="[OK] and stop">
          <ShimmerLabel label="Saved workspace" state="success" />
        </Cell>
        <Cell label="Failure" note="Hand off to NoticeBanner">
          <ShimmerLabel label="Request failed" state="failed" />
        </Cell>
      </View>
    </View>
  );
}

// NoticeBanner
const noticeDismissed = signal(false);
const noticeLog = signal("NOTICE / idle");

export function NoticeBannerDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Notice tones" note="Symbol + color, actions wrap on narrow widths">
        <View class="w-full gap-2">
          <NoticeBanner
            tone="info"
            title="Context updated"
            body="Three project files were re-read after the branch changed."
            details="crates/ui/src/lib.rs · examples/gallery/App.tsx · Cargo.toml"
            actions={[{ id: "open", label: "Open files" }]}
            onAction={(event) => noticeLog.set(`ACTION / ${event.id}`)}
            onDetailsChange={(event) =>
              noticeLog.set(`DETAILS / ${event.open ? "open" : "closed"}`)
            }
          />
          <NoticeBanner
            tone="success"
            title="Checks passed"
            body="Rust, gallery and blocks checks are green."
          />
          <NoticeBanner
            tone="warning"
            title="Rate limited"
            body="Retrying in 12s. The current turn stays open."
            actions={[
              { id: "retry", label: "Retry now", primary: true },
              { id: "wait", label: "Wait" },
            ]}
            onAction={(event) => noticeLog.set(`ACTION / ${event.id}`)}
          />
          <NoticeBanner
            tone="danger"
            title="Response cut off"
            body="The model stopped at the token limit before the patch was complete."
            details="finish_reason=length · 8192 output tokens"
            actions={[{ id: "continue", label: "Continue", primary: true }]}
            onAction={(event) => noticeLog.set(`ACTION / ${event.id}`)}
          />
          {noticeDismissed() ? (
            <Mono>DISMISSED / banner removed</Mono>
          ) : (
            <NoticeBanner
              tone="info"
              title="Dismissible notice"
              body="Close returns focus to the transcript."
              dismissible
              onDismiss={() => noticeDismissed.set(true)}
            />
          )}
        </View>
        <Mono>{noticeLog()}</Mono>
      </Section>
    </View>
  );
}

// ErrorState
const errorRetrying = signal(false);
const errorLog = signal("ERROR / idle");

export function ErrorStateDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Error recovery" note="Code + tone / retry guard / copy / folded details">
        <ErrorState
          code="429"
          tone="rateLimit"
          message="Too many requests. The provider asked for a short pause."
          details={"HTTP 429 rate_limit_exceeded\nretry-after: 12\nrequest_id: req_01HZX8"}
          retrying={errorRetrying()}
          retryLabel="Retry request"
          switchLabel="Switch model"
          copyLabel="Copy details"
          editLabel="Edit prompt"
          onRetry={() => {
            errorLog.set("RETRY / requested once");
            errorRetrying.set(true);
          }}
          onSwitchModel={() => errorLog.set("SWITCH / model picker")}
          onCopy={() => errorLog.set("COPY / sanitized details")}
          onEdit={() => errorLog.set("EDIT / last prompt")}
          onDetailsChange={(event) =>
            errorLog.set(`DETAILS / ${event.open ? "open" : "closed"}`)
          }
        />
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Reset error"
            variant="ghost"
            size="xs"
            onPress={() => {
              errorRetrying.set(false);
              errorLog.set("ERROR / idle");
            }}
          />
          <Mono>{errorLog()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Network" note="Details open">
          <ErrorState
            code="E_NET"
            tone="network"
            message="The stream closed before the response finished."
            details="connection reset by peer · retry 1 of 3"
            defaultDetailsOpen
            retryLabel="Retry network"
          />
        </Cell>
        <Cell label="Auth" note="Reconnect before retrying">
          <ErrorState
            code="401"
            tone="auth"
            message="The session token expired. Sign in again to continue."
            details="authorization: Bearer ***"
            retryLabel="Retry auth"
            switchLabel="Switch provider"
          />
        </Cell>
        <Cell label="Recovered" note="Collapses to one line">
          <ErrorState
            code="503"
            tone="server"
            message="Service unavailable."
            recovered="Connection restored. The current turn continues."
          />
        </Cell>
      </View>
    </View>
  );
}

// ReconnectBar
const reconnectState = signal<
  "disconnected" | "reconnecting" | "recovered" | "abandoned"
>("reconnecting");
const reconnectAttempt = signal(2);
const reconnectLog = signal("RECONNECT / attempt 2 of 5");

export function ReconnectBarDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Connection status" note="Non-blocking / current turn continues / 2s recovery collapse">
        <ReconnectBar
          state={reconnectState()}
          attempt={reconnectAttempt()}
          maxAttempts={5}
          message="The current turn continues from where it stopped."
          dismissible
          animated={false}
          collapsed={reconnectState() === "recovered"}
          onRetry={() => {
            reconnectAttempt.set(reconnectAttempt() + 1);
            reconnectState.set("reconnecting");
            reconnectLog.set(`MANUAL RETRY / attempt ${reconnectAttempt()}`);
          }}
          onCancel={() => {
            reconnectState.set("abandoned");
            reconnectLog.set("ABANDONED / automatic reconnect stopped");
          }}
          onDismiss={() => reconnectLog.set("DISMISSED / bar hidden")}
        />
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Disconnect"
            variant="ghost"
            size="xs"
            onPress={() => {
              reconnectAttempt.set(1);
              reconnectState.set("disconnected");
              reconnectLog.set("DISCONNECTED / waiting");
            }}
          />
          <Button
            label="Simulate reconnect"
            variant="ghost"
            size="xs"
            onPress={() => {
              reconnectAttempt.set(reconnectAttempt() + 1);
              reconnectState.set("reconnecting");
              reconnectLog.set(`RECONNECTING / attempt ${reconnectAttempt()} of 5`);
            }}
          />
          <Button
            label="Recover"
            variant="ghost"
            size="xs"
            onPress={() => {
              reconnectState.set("recovered");
              reconnectLog.set("RECOVERED / current turn continues");
            }}
          />
          <Mono>{reconnectLog()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Disconnected" note="Manual retry available">
          <ReconnectBar
            state="disconnected"
            attempt={0}
            maxAttempts={5}
            message="The current turn is paused. Send again after reconnecting."
            animated={false}
          />
        </Cell>
        <Cell label="Abandoned" note="Stopped after max attempts">
          <ReconnectBar
            state="abandoned"
            attempt={5}
            maxAttempts={5}
            message="Automatic reconnect stopped. Your draft is preserved."
            animated={false}
          />
        </Cell>
      </View>
    </View>
  );
}

// SecretField
const secretValue = signal("");
const secretStatus = signal<"idle" | "saved" | "validating" | "valid" | "invalid">("idle");
const secretLog = signal("SECRET / idle");

export function SecretFieldDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Masked secrets" note="Never logs or labels the secret / explicit Show and Hide">
        <View class="w-full max-w-[560px] gap-3">
          <SecretField
            label="LIVE KEY"
            value={secretValue()}
            status={secretStatus()}
            placeholder="sk-..."
            error={secretStatus() === "invalid" ? "401 Unauthorized · key was rejected" : null}
            showLabel="Reveal live key"
            hideLabel="Mask live key"
            onChange={(event) => {
              secretValue.set(event.value);
              secretLog.set(`SECRET / changed · ${event.value.length} chars`);
            }}
            onSubmit={() => {
              secretStatus.set("validating");
              secretLog.set("SECRET / validating");
            }}
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Validate"
              variant="outline"
              size="xs"
              onPress={() => {
                secretStatus.set("validating");
                secretLog.set("SECRET / validating");
              }}
            />
            <Button
              label="Mark valid"
              variant="ghost"
              size="xs"
              onPress={() => {
                secretStatus.set("valid");
                secretLog.set("SECRET / valid");
              }}
            />
            <Button
              label="Mark invalid"
              variant="ghost"
              size="xs"
              onPress={() => {
                secretStatus.set("invalid");
                secretLog.set("SECRET / invalid");
              }}
            />
            <Mono>{secretLog()}</Mono>
          </View>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Saved" note="Masked after save">
          <SecretField label="TOKEN" defaultValue="tok_live_demo" status="saved" />
        </Cell>
        <Cell label="Env var source" note="Read-only · variable name only">
          <SecretField label="OPENAI KEY" envVar="OPENAI_API_KEY" />
        </Cell>
        <Cell label="Invalid" note="Value is kept for correction">
          <SecretField
            label="TOKEN"
            defaultValue="tok_expired"
            status="invalid"
            error="401 Unauthorized · token expired"
          />
        </Cell>
      </View>
    </View>
  );
}

// ListPicker
const pickerItems = [
  {
    id: "gpt-6.2-sol",
    label: "gpt-6.2-sol",
    description: "reasoning · tools · vision",
    meta: "256k",
    badge: "default",
    group: "OpenAI",
  },
  { id: "gpt-6.1-mini", label: "gpt-6.1-mini", description: "fast · cheap", meta: "128k", group: "OpenAI" },
  {
    id: "claude-opus-5-5",
    label: "claude-opus-5-5",
    description: "long context · coding",
    meta: "200k",
    group: "Anthropic",
  },
  {
    id: "local-mini",
    label: "local-mini",
    description: "offline runtime",
    meta: "32k",
    group: "Local",
    disabled: true,
    disabledReason: "not connected",
  },
];
const pickedModel = signal<string | null>("gpt-6.2-sol");
const pickerFavorites = signal<string[]>(["gpt-6.2-sol"]);
const pickerQuery = signal("");
const pickerLog = signal("PICKER / idle");

export function ListPickerDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Model list" note="Type to filter / ↑↓ move / Enter choose / Esc cancel">
        <View class="w-full max-w-[560px]">
          <ListPicker
            items={pickerItems}
            value={pickedModel()}
            query={pickerQuery()}
            placeholder="Search models..."
            favoritesEnabled
            favorites={pickerFavorites()}
            accessibilityLabel="Choose a model"
            onQueryChange={(event) => pickerQuery.set(event.query)}
            onSelect={(event) => {
              pickedModel.set(event.id);
              pickerLog.set(`PICKER / selected ${event.id}`);
            }}
            onFavoriteChange={(event) => {
              pickerFavorites.set(
                event.favorite
                  ? [...pickerFavorites(), event.id]
                  : pickerFavorites().filter((id) => id !== event.id),
              );
              pickerLog.set(`FAVORITE / ${event.id} ${event.favorite ? "on" : "off"}`);
            }}
            onCancel={() => pickerLog.set("PICKER / cancelled")}
          />
        </View>
        <Mono>{pickerLog()}</Mono>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Loading" note="Skeleton rows">
          <ListPicker items={[]} loading placeholder="Loading choices" />
        </Cell>
        <Cell label="Empty filter" note="No matches with clear action">
          <ListPicker items={pickerItems} defaultQuery="zzz" placeholder="Filter models" />
        </Cell>
        <Cell label="Empty" note="No choices at all">
          <ListPicker items={[]} placeholder="No choices" />
        </Cell>
      </View>
    </View>
  );
}

// ReviewFileList
const reviewFiles = signal([
  {
    id: "f1",
    path: "src/ui/forms_ext/composer.rs",
    status: "modified" as const,
    added: 42,
    removed: 8,
    current: true,
    mtimeMs: 300,
  },
  {
    id: "f2",
    path: "tests/agent_p0.test.tsx",
    status: "added" as const,
    added: 96,
    removed: 0,
    mtimeMs: 200,
  },
  {
    id: "f3",
    path: "src/ui/legacy_panel.rs",
    status: "deleted" as const,
    added: 0,
    removed: 64,
    mtimeMs: 100,
  },
]);
const reviewedFiles = signal<string[]>(["f1"]);
const selectedReviewFile = signal<string | null>("f1");
const reviewLog = signal("REVIEW / 1 of 3 viewed");
let reviewSeq = 4;

export function ReviewFileListDemo() {
  return (
    <View class="w-full gap-4">
      <Section title="Changed files" note="M/A/D + counts / reviewed marks / filter + recent sort">
        <View class="w-full max-w-[620px]">
          <ReviewFileList
            files={reviewFiles()}
            reviewed={reviewedFiles()}
            selected={selectedReviewFile()}
            title="Changes"
            onSelect={(event) => {
              selectedReviewFile.set(event.id);
              reviewLog.set(`SELECT / ${event.id}`);
            }}
            onOpen={(event) => reviewLog.set(`OPEN / ${event.id}`)}
            onReviewedChange={(event) => {
              reviewedFiles.set(
                event.reviewed
                  ? [...reviewedFiles(), event.id]
                  : reviewedFiles().filter((id) => id !== event.id),
              );
              reviewLog.set(
                `REVIEWED / ${event.reviewed ? "on" : "off"} · ${reviewedFiles().length} of ${reviewFiles().length}`,
              );
            }}
            onFilterChange={(event) => reviewLog.set(`FILTER / ${event.filter}`)}
            onSortChange={(event) =>
              reviewLog.set(`SORT / ${event.recentFirst ? "recent first" : "path"}`)
            }
            onContextMenu={(event) => reviewLog.set(`CONTEXT MENU / ${event.id}`)}
          />
        </View>
        <View class="flex-row flex-wrap items-center gap-2">
          <Button
            label="Add file"
            variant="ghost"
            size="xs"
            onPress={() => {
              const next = reviewSeq++;
              reviewFiles.set([
                {
                  id: `f${next}`,
                  path: `src/ui/agent/new_${next}.rs`,
                  status: "added" as const,
                  added: 18,
                  removed: 0,
                  mtimeMs: 500,
                },
                ...reviewFiles(),
              ]);
              reviewLog.set(`ADDED / src/ui/agent/new_${next}.rs`);
            }}
          />
          <Mono>{reviewLog()}</Mono>
        </View>
      </Section>
      <View class="w-full flex-col gap-4 md:flex-row">
        <Cell label="Loading" note="Scan in progress">
          <ReviewFileList files={[]} loading />
        </Cell>
        <Cell label="Empty" note="No changes in this session">
          <ReviewFileList files={[]} emptyLabel="No changes in this session" />
        </Cell>
        <Cell label="All reviewed" note="Complete read-back">
          <ReviewFileList
            files={[
              { id: "r1", path: "src/lib.rs", status: "modified", added: 6, removed: 2 },
              { id: "r2", path: "src/ui/tree.rs", status: "modified", added: 18, removed: 4 },
            ]}
            defaultReviewed={["r1", "r2"]}
          />
        </Cell>
      </View>
    </View>
  );
}

export function AgentP0Demo(props: { name: string }) {
  const terminal = platform.idiom === "terminal";
  const wrap = (children: JSX.Element) => (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>{children}</View>
  );
  switch (props.name) {
    case "RefChip":
      return wrap(<RefChipDemo />);
    case "AttachmentStrip":
      return wrap(<AttachmentStripDemo />);
    case "QueueList":
      return wrap(<QueueListDemo />);
    case "Checklist":
      return wrap(<ChecklistDemo />);
    case "DecisionCard":
      return wrap(<DecisionCardDemo />);
    case "QuestionForm":
      return wrap(<QuestionFormDemo />);
    case "ElapsedTimer":
      return wrap(<ElapsedTimerDemo />);
    case "ShimmerLabel":
      return wrap(<ShimmerLabelDemo />);
    case "NoticeBanner":
      return wrap(<NoticeBannerDemo />);
    case "ErrorState":
      return wrap(<ErrorStateDemo />);
    case "ReconnectBar":
      return wrap(<ReconnectBarDemo />);
    case "SecretField":
      return wrap(<SecretFieldDemo />);
    case "ListPicker":
      return wrap(<ListPickerDemo />);
    case "ReviewFileList":
      return wrap(<ReviewFileListDemo />);
    default:
      return null;
  }
}
