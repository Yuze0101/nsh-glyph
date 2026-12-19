import type { JSX } from "nsh";
import { Text, View } from "nsh";
import {
  AttachmentStrip,
  Checklist,
  Command,
  Composer,
  DecisionCard,
  DiffView,
  ElapsedTimer,
  ErrorState,
  Input,
  Kbd,
  ListPicker,
  NoticeBanner,
  QuestionForm,
  QueueList,
  ReconnectBar,
  RefChip,
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
  ReviewFileList,
  SecretField,
  ShimmerLabel,
  Switch,
  ToolCall,
  ToolCallCommand,
  ToolCallHeader,
  ToolCallOutput,
  ToggleGroup,
  ToggleGroupItem,
  Tree,
} from "nsh-glyph";

import type { SnapshotComponent } from "./l1-matrix";
import { l1Component, l1State, l1Theme } from "./l1-scenario";

const HINT = "font-mono text-[11px] text-muted-foreground";
const ERROR = "font-mono text-[11px] font-bold text-destructive";

function Frame(props: { children: JSX.Element; width?: string }) {
  return (
    <View class={props.width ?? "w-full max-w-[680px] flex-col gap-2"}>
      {props.children}
    </View>
  );
}

const REVIEW_FILES = [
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
];

const QUEUE_ITEMS = [
  { id: "q1", text: "Also update the changelog" },
  { id: "q2", text: "Run the full gallery suite" },
  { id: "q3", text: "Open a draft PR when green" },
];

const CHECK_MIXED = [
  { id: "t1", label: "Read the failing spec", status: "completed" as const },
  {
    id: "t2",
    label: "Patch the composer guard",
    status: "inProgress" as const,
  },
  {
    id: "t3",
    label: "Run the gallery suite",
    status: "blocked" as const,
    note: "needs terminal host",
  },
  { id: "t4", label: "Summarize for review", status: "pending" as const },
  { id: "t5", label: "Open the P0 review PR", status: "pending" as const },
];

const CHECK_ALL_DONE = [
  { id: "c1", label: "Read the failing spec", status: "completed" as const },
  { id: "c2", label: "Patch the composer guard", status: "completed" as const },
  { id: "c3", label: "Run the gallery suite", status: "completed" as const },
  { id: "c4", label: "Summarize for review", status: "completed" as const },
];

const DECISION_OPTIONS = [
  { id: "allow-once", label: "Allow once", kind: "outline" as const, safe: false },
  {
    id: "allow-session",
    label: "Allow for session",
    kind: "outline" as const,
    safe: false,
  },
  { id: "deny", label: "Deny", kind: "destructive" as const, safe: true },
];

const QUESTIONS = [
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
];

const ANSWERS = [
  { questionId: "store", values: ["sqlite"] },
  { questionId: "checks", values: ["tests", "lint"] },
];

const COMMAND_ITEMS = [
  { id: "review", label: "review", shortcut: "mod+shift+r", group: "Recent" },
  { id: "compact", label: "compact", shortcut: "mod+shift+c", group: "Session" },
  { id: "new", label: "new", group: "Session", keywords: ["reset", "chat"] },
  { id: "deploy", label: "deploy", group: "Project" },
];

const COMMAND_META = [
  {
    id: "review",
    description: "Review working tree changes",
    source: "project",
    recent: true,
  },
  {
    id: "compact",
    description: "Summarize and free context",
    source: "builtin",
    recent: true,
  },
  {
    id: "new",
    description: "Start a fresh conversation",
    source: "builtin",
  },
  {
    id: "deploy",
    description: "Run the release pipeline",
    source: "skill",
  },
];

const PICKER_ITEMS = [
  {
    id: "gpt-6.2-sol",
    label: "gpt-6.2-sol",
    description: "reasoning · tools · vision",
    meta: "256k",
    badge: "default",
    group: "OpenAI",
  },
  {
    id: "gpt-6.1-mini",
    label: "gpt-6.1-mini",
    description: "fast · cheap",
    meta: "128k",
    group: "OpenAI",
  },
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

const PICKER_UNAVAILABLE = [
  {
    id: "gpt-offline",
    label: "gpt-6.2-sol",
    description: "provider offline",
    meta: "256k",
    group: "OpenAI",
    disabled: true,
    disabledReason: "not connected",
  },
  {
    id: "claude-offline",
    label: "claude-opus-5-5",
    description: "authentication expired",
    meta: "200k",
    group: "Anthropic",
    disabled: true,
    disabledReason: "reconnect required",
  },
];

const TREE_ITEMS = [
  {
    id: "src",
    label: "src",
    expandable: true,
    children: [
      {
        id: "src/ui",
        label: "ui",
        expandable: true,
        children: [
          { id: "src/ui/composer.rs", label: "composer.rs" },
          { id: "src/ui/tree.rs", label: "tree.rs" },
          { id: "src/queue", label: "queue", expandable: true, children: [] },
        ],
      },
      { id: "src/locked", label: "locked", expandable: true, children: [] },
      { id: "src/legacy.rs", label: "legacy.rs" },
    ],
  },
  {
    id: "docs",
    label: "docs",
    children: [{ id: "docs/readme.md", label: "README.md" }],
  },
];

const TREE_META = [
  { id: "src", status: "modified" as const, added: 24, removed: 6, recent: true },
  { id: "src/ui", status: "modified" as const, added: 82, removed: 7, recent: true },
  {
    id: "src/ui/composer.rs",
    status: "modified" as const,
    added: 18,
    removed: 3,
    reviewed: true,
    recent: true,
  },
  {
    id: "src/ui/tree.rs",
    status: "added" as const,
    added: 64,
    removed: 0,
    recent: true,
  },
  { id: "src/queue", loading: true },
  { id: "src/locked", error: "permission denied" },
  { id: "src/legacy.rs", status: "deleted" as const, added: 0, removed: 44 },
  { id: "docs", status: "modified" as const, added: 2, removed: 0 },
  { id: "docs/readme.md", status: null, ignored: true },
];

const TREE_ERROR_ITEMS = [
  {
    id: "src",
    label: "src",
    expandable: true,
    children: [
      { id: "src/locked", label: "locked", expandable: true, children: [] },
      { id: "src/empty", label: "empty", expandable: true, children: [] },
    ],
  },
];

const TREE_ERROR_META = [
  { id: "src", status: "modified" as const, added: 12, removed: 2 },
  { id: "src/locked", error: "permission denied" },
  { id: "src/empty", status: null },
];

const REVIEW_PATCH = `diff --git a/src/release.rs b/src/release.rs
index 1111111..2222222 100644
--- a/src/release.rs
+++ b/src/release.rs
@@ -1,5 +1,5 @@
 pub fn release() {
-    let retries = 1;
-    let label = "release";
-    println!("{label}");
+    let timeout = 30;
+    let retries = 3;
+    println!("{label} / {retries}");
 }
diff --git a/tests/release.test.ts b/tests/release.test.ts
new file mode 100644
index 0000000..3333333
--- /dev/null
+++ b/tests/release.test.ts
@@ -0,0 +1,4 @@
+import { release } from "../src/release";
+
+test("release retries", () => {
+  expect(release().retries).toBe(3);
+});
`;

const BROKEN_PATCH = `--- a/src/release.rs
+++ b/src/release.rs
@@ -1,4 +1,4 @@
 pub fn release() {
-    let retries = 1;
+    let retries = 3;
`;

function refChipSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[460px] flex-col gap-3">
      <View class="flex-row flex-wrap items-center gap-2">
        {state === "default" ? (
          <RefChip kind="file" label="src/auth.ts" range="20-45" />
        ) : state === "failed" ? (
          <RefChip kind="file" label="src/missing.rs" failed />
        ) : (
          <RefChip
            kind="file"
            label="src/auth.ts"
            range="20-45"
            removed
          />
        )}
      </View>
      <Text class={HINT}>
        {state === "failed"
          ? "Preview request failed; the path stays readable."
          : state === "removed"
            ? "Removed chips write back as plain @path text."
            : "Inline reference with path, range and remove control."}
      </Text>
    </Frame>
  );
}

function attachmentStripSpecimen(state: string) {
  const items =
    state === "rejected"
      ? [
          {
            id: "a1",
            name: "screenshot.png",
            kind: "image" as const,
            sizeBytes: 5_400_000,
            optimizedBytes: 3_900_000,
            state: "optimized" as const,
          },
          {
            id: "a3",
            name: "manual.pdf",
            kind: "pdf" as const,
            sizeBytes: 24_000_000,
            state: "rejected" as const,
            reason: "Exceeds 20 MB message budget",
          },
        ]
      : [
          {
            id: "a1",
            name: "screenshot.png",
            kind: "image" as const,
            sizeBytes: 5_400_000,
            optimizedBytes: 3_900_000,
            state: "optimized" as const,
          },
          {
            id: "a2",
            name: "notes.md",
            kind: "text" as const,
            sizeBytes: 18_400,
            state: "ready" as const,
          },
          {
            id: "a3",
            name: "manual.pdf",
            kind: "pdf" as const,
            sizeBytes: 2_400_000,
            state: "ready" as const,
          },
        ];
  return (
    <Frame>
      <AttachmentStrip
        items={items}
        maxCount={8}
        maxBytes={20 * 1024 * 1024}
        optimizeAboveBytes={4 * 1024 * 1024}
        accessibilityLabel="Staged attachments"
      />
    </Frame>
  );
}

function queueListSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[620px] flex-col gap-2">
      <QueueList
        items={QUEUE_ITEMS}
        editing={state === "editing" ? "q2" : null}
        collapsed={state === "collapsed"}
        maxVisible={2}
        accessibilityLabel="Queued follow-ups"
      />
    </Frame>
  );
}

function checklistSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[560px] flex-col gap-2">
      <Checklist
        title={state === "completed" ? "P0 verification" : "Release checks"}
        items={state === "completed" ? CHECK_ALL_DONE : CHECK_MIXED}
        maxVisible={4}
        accessibilityLabel="Task checklist"
      />
    </Frame>
  );
}

function decisionCardSpecimen(state: string) {
  if (state === "expired") {
    return (
      <Frame>
        <DecisionCard
          tone="neutral"
          title="Trust this workspace?"
          status="expired"
          body="The approval window closed before an answer arrived."
          preview="$ cargo test --workspace"
          options={DECISION_OPTIONS.slice(1)}
          expiredLabel="This decision expired. Re-run the command to request approval again."
        />
      </Frame>
    );
  }
  return (
    <Frame>
      <DecisionCard
        tone="danger"
        title="Run cargo clean?"
        toneLabel="! Irreversible"
        status="pending"
        body="This removes every build artifact under the workspace target directory."
        preview="$ cargo clean --manifest-path crates/ui/Cargo.toml"
        options={DECISION_OPTIONS}
        selected="deny"
        showNote
        notePlaceholder="Tell the agent why, or what to do instead"
      />
    </Frame>
  );
}

function questionFormSpecimen(state: string) {
  return (
    <Frame>
      <QuestionForm
        questions={QUESTIONS}
        answered={state === "answered"}
        defaultValue={state === "answered" ? ANSWERS : []}
        allowSkip
        allowCancel
        accessibilityLabel="Agent questions"
      />
    </Frame>
  );
}

function elapsedTimerSpecimen(state: string) {
  return (
    <Frame width="w-fit max-w-full flex-col gap-3">
      {state === "timeout" ? (
        <ElapsedTimer
          elapsedMs={30_500}
          running
          timeoutMs={20_000}
          label="Timed out after"
        />
      ) : (
        <ElapsedTimer
          startedAtMs={1000}
          nowMs={8400}
          running
          label="Worked for"
        />
      )}
    </Frame>
  );
}

function shimmerLabelSpecimen(state: string) {
  return (
    <Frame width="w-fit max-w-full flex-col gap-3">
      <ShimmerLabel
        label={state === "failed" ? "Build failed" : "Compacting"}
        state={state === "failed" ? "failed" : "running"}
        count={state === "failed" ? "2/5" : "3/7"}
        animated={false}
      />
    </Frame>
  );
}

function noticeBannerSpecimen(state: string) {
  if (state === "warning") {
    return (
      <Frame>
        <NoticeBanner
          tone="warning"
          title="Rate limited"
          body="Retrying in 12s. The current turn stays open."
          actions={[
            { id: "retry", label: "Retry now", primary: true },
            { id: "wait", label: "Wait" },
          ]}
        />
      </Frame>
    );
  }
  if (state === "danger") {
    return (
      <Frame>
        <NoticeBanner
          tone="danger"
          title="Response cut off"
          body="The model stopped at the token limit before the patch was complete."
          details="finish_reason=length · 8192 output tokens"
          actions={[{ id: "continue", label: "Continue", primary: true }]}
          defaultDetailsOpen
        />
      </Frame>
    );
  }
  return (
    <Frame>
      <NoticeBanner
        tone="info"
        title="Context updated"
        body="Three project files were re-read after the branch changed."
        details="crates/ui/src/lib.rs · examples/gallery/App.tsx · Cargo.toml"
        actions={[{ id: "open", label: "Open files" }]}
        defaultDetailsOpen
      />
    </Frame>
  );
}

function errorStateSpecimen(state: string) {
  if (state === "details") {
    return (
      <Frame>
        <ErrorState
          code="E_NET"
          tone="network"
          message="The stream closed before the response finished."
          details={
            "authorization: Bearer sk-demo-secret-1234\nconnection reset by peer · retry 1 of 3"
          }
          defaultDetailsOpen
          retryLabel="Retry network"
          copyLabel="Copy details"
        />
      </Frame>
    );
  }
  return (
    <Frame>
      <ErrorState
        code="429"
        tone="rateLimit"
        message="Too many requests. The provider asked for a short pause."
        details={"HTTP 429 rate_limit_exceeded\nretry-after: 12"}
        retryLabel="Retry request"
        switchLabel="Switch model"
        copyLabel="Copy details"
        editLabel="Edit prompt"
      />
    </Frame>
  );
}

function reconnectBarSpecimen(state: string) {
  return (
    <Frame>
      <ReconnectBar
        state={state === "recovered" ? "recovered" : "reconnecting"}
        attempt={state === "recovered" ? 3 : 2}
        maxAttempts={5}
        message={
          state === "recovered"
            ? "Current turn continues from where it stopped."
            : "The current turn continues from where it stopped."
        }
        animated={false}
        collapsed={state === "recovered" ? false : undefined}
        dismissible
      />
    </Frame>
  );
}

function secretFieldSpecimen(state: string) {
  if (state === "invalid") {
    return (
      <Frame width="w-full max-w-[520px] flex-col gap-3">
        <SecretField
          label="TOKEN"
          defaultValue="tok_expired"
          status="invalid"
          error="401 Unauthorized · token expired"
          accessibilityLabel="Expired token"
        />
      </Frame>
    );
  }
  return (
    <Frame width="w-full max-w-[520px] flex-col gap-3">
      <SecretField
        label="API KEY"
        defaultValue="sk-demo-secret-1234"
        status="saved"
        accessibilityLabel="Saved API key"
      />
      <SecretField
        label="OPENAI KEY"
        envVar="OPENAI_API_KEY"
        accessibilityLabel="OpenAI key from environment"
      />
    </Frame>
  );
}

function listPickerSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[560px]">
      <ListPicker
        items={state === "unavailable" ? PICKER_UNAVAILABLE : PICKER_ITEMS}
        value={state === "unavailable" ? null : "gpt-6.2-sol"}
        placeholder="Search models..."
        favoritesEnabled
        defaultFavorites={["gpt-6.2-sol"]}
        accessibilityLabel="Choose a model"
      />
    </Frame>
  );
}

function reviewFileListSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[620px]">
      <ReviewFileList
        title="Changes"
        files={state === "empty" ? [] : REVIEW_FILES}
        defaultReviewed={["f1"]}
        defaultSelected="f1"
        emptyLabel="No changes in this session"
        accessibilityLabel="Changed files"
      />
    </Frame>
  );
}

function resizableSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[680px] flex-col gap-2">
      <ResizablePanelGroup
        orientation="horizontal"
        withHandle
        step={20}
        resetOnDoubleClick
        stackBelow={620}
        handleAccessibilityLabel="Resize snapshot panels"
        class="h-[240px] w-full"
      >
        <ResizablePanel
          size={200}
          minSize={100}
          collapsible
          collapsed={state === "collapsed"}
          title="Files"
        >
          <View class="h-full w-full flex-col gap-2 bg-background p-3">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              FILES
            </Text>
            <Text class="font-mono text-[11px] text-foreground">
              {`> ${state === "collapsed" ? "collapse rail / expand" : "drag / Ctrl+Arrow step 20"}`}
            </Text>
          </View>
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel size={360} minSize={140}>
          <View class="h-full w-full flex-col gap-2 bg-card p-3">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              DETAIL
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              {state === "collapsed"
                ? "> expand the rail to restore files"
                : "> double-click divider resets sizes"}
            </Text>
          </View>
        </ResizablePanel>
      </ResizablePanelGroup>
      <Text class={HINT}>
        {state === "collapsed"
          ? "Collapsed rail keeps a visible Expand Files control."
          : "Step 20 / reset on double-click / narrow windows stack below 620px."}
      </Text>
    </Frame>
  );
}

function diffViewSpecimen(state: string) {
  if (state === "invalid") {
    return (
      <Frame>
        <DiffView
          patch={BROKEN_PATCH}
          language="rust"
          layout="unified"
          maxHeight={160}
        />
      </Frame>
    );
  }
  return (
    <Frame width="w-full max-w-[720px]">
      <DiffView
        patch={REVIEW_PATCH}
        language="rust"
        layout="unified"
        maxHeight={250}
        toolbarTabs={["All", "Uncommitted", "Last turn"]}
        defaultTab="Uncommitted"
        defaultReviewedFiles={["src/release.rs"]}
        showReviewed
        showHunkActions
        acceptLabel="Accept hunk"
        rejectLabel="Reject hunk"
        summaryStrip={
          <Text class="font-mono text-[11px] text-muted-foreground">
            {"1/2 reviewed · review each hunk before committing"}
          </Text>
        }
      />
    </Frame>
  );
}

function composerSpecimen(state: string) {
  if (state === "shell") {
    return (
      <Frame>
        <Composer
          mode="shell"
          defaultValue="cargo test --workspace"
          placeholder="Run a shell command..."
          accessibilityLabel="Shell composer"
        />
      </Frame>
    );
  }
  if (state === "invalid") {
    return (
      <Frame>
        <Composer
          mode="invalid"
          defaultValue="Run the stale command"
          invalid
          error="Credentials expired. Reconnect before sending."
          accessibilityLabel="Invalid composer"
        />
      </Frame>
    );
  }
  return (
    <Frame>
      <Composer
        mode="normal"
        placeholder="Ask the agent..."
        accessibilityLabel="Slot composer"
        ghostSuggestion="and update the regression test"
        history={[
          "fix the failing tests",
          "add a regression case",
          "summarize the diff",
        ]}
        historySearch
        queue={
          <Text class="font-mono text-[11px] text-muted-foreground">
            {"○ Also update the changelog · ↑ Take back"}
          </Text>
        }
        header={
          <View class="flex-row flex-wrap items-center gap-2">
            <Kbd label="gpt-6.2-sol" />
            <Kbd label="main" />
          </View>
        }
        toolbar={
          <View class="flex-row flex-wrap items-center gap-2">
            <Kbd label="Enter" />
            <Text class="font-mono text-[11px] text-muted-foreground">send</Text>
            <Kbd label="Ctrl Enter" />
            <Text class="font-mono text-[11px] text-muted-foreground">queue</Text>
          </View>
        }
      />
    </Frame>
  );
}

function commandSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[600px]">
      <Command
        trigger="/"
        items={COMMAND_ITEMS}
        meta={COMMAND_META}
        query={state === "empty" ? "zzzz" : ""}
        showRecent
        showDetail
        showFooterHints
        empty="No matching command"
        emptySuggestion="/review or /compact"
        placeholder="Type a slash command..."
        autoFocus={false}
        accessibilityLabel="Slash command palette"
      />
    </Frame>
  );
}

function toolCallSpecimen(state: string) {
  if (state === "error") {
    return (
      <Frame width="w-full max-w-[720px]">
        <ToolCall>
          <ToolCallHeader
            name="apply_patch"
            status="error"
            durationMs={420}
            exitCode={1}
          />
          <ToolCallCommand command="apply_patch src/lib.rs" />
          <ToolCallOutput
            output={
              "error[E0308]: mismatched types\n  --> src/lib.rs:12:5\n   |\n12 |     parse(input)\n   |     ^^^^^^^^^^^^ expected `&str`, found `String`"
            }
            error="Command failed with exit code 1."
            previewLines={2}
            expandLabel="Show error output"
            collapseLabel="Collapse error output"
          />
        </ToolCall>
      </Frame>
    );
  }
  return (
    <Frame width="w-full max-w-[720px]">
      <ToolCall>
        <ToolCallHeader
          name="run_command"
          status="running"
          durationMs={6200}
          background
          canRerun
          rerunLabel="Re-run command"
        />
        <ToolCallCommand command="cargo test --workspace" />
        <ToolCallOutput
          output={"line 01\nline 02\nline 03\nline 04\nline 05\nline 06"}
          previewLines={2}
          previewFromTail
          truncatedLines={12}
          eof
          expandLabel="Show full tail"
          collapseLabel="Collapse tail"
        />
      </ToolCall>
    </Frame>
  );
}

function treeSpecimen(state: string) {
  if (state === "error") {
    return (
      <Frame width="w-full max-w-[680px] flex-col gap-2">
        <Tree
          accessibilityLabel="Unreadable tree"
          fileMode
          showReviewed
          defaultExpanded={["src", "src/locked", "src/empty"]}
          items={TREE_ERROR_ITEMS}
          fileMeta={TREE_ERROR_META}
        />
        <Text class={ERROR}>[!] permission denied · empty directory</Text>
      </Frame>
    );
  }
  return (
    <Frame width="w-full max-w-[680px]">
      <Tree
        accessibilityLabel="Changed files tree"
        fileMode
        showReviewed
        defaultExpanded={["src", "src/ui"]}
        defaultSelected="src/ui/composer.rs"
        items={TREE_ITEMS}
        fileMeta={TREE_META}
      />
    </Frame>
  );
}

function toggleGroupSpecimen(state: string) {
  if (state === "disabled") {
    return (
      <Frame width="w-fit max-w-full flex-col gap-2">
        <ToggleGroup
          type="single"
          variant="segmented"
          defaultValue={["plan"]}
          accessibilityLabel="Mode"
        >
          <ToggleGroupItem value="plan" label="Plan" />
          <ToggleGroupItem value="act" label="Act" dot />
          <ToggleGroupItem
            value="goal"
            label="Goal"
            description="Not enabled for this workspace"
            disabled
          />
        </ToggleGroup>
      </Frame>
    );
  }
  return (
    <Frame width="w-fit max-w-full flex-col gap-4">
      <ToggleGroup
        type="single"
        variant="segmented"
        defaultValue={["plan"]}
        accessibilityLabel="Primary mode"
      >
        <ToggleGroupItem value="plan" label="Plan" />
        <ToggleGroupItem value="act" label="Act" dot />
        <ToggleGroupItem value="goal" label="Goal" />
      </ToggleGroup>
      <ToggleGroup
        type="multiple"
        variant="outline"
        defaultValue={["grid", "ascii"]}
        accessibilityLabel="Display layers"
      >
        <ToggleGroupItem value="grid" label="Grid" />
        <ToggleGroupItem value="ascii" label="ASCII" />
        <ToggleGroupItem value="motion" label="Motion" />
      </ToggleGroup>
    </Frame>
  );
}

function kbdSpecimen(state: string) {
  const keys = state === "symbols" ? ["⌘", "⌥", "⏎", "Esc"] : ["Ctrl", "K", "Shift", "Enter"];
  return (
    <Frame width="w-fit max-w-full flex-col gap-2">
      <View class="flex-row flex-wrap items-center gap-2">
        {keys.map((key) => (
          <Kbd label={key} />
        ))}
      </View>
    </Frame>
  );
}

function switchSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[360px] flex-col gap-4">
      <Switch
        label="Auto-scroll"
        defaultChecked={state === "on"}
        disabled={state === "disabled"}
      />
      <Switch
        label="Suggestions"
        defaultChecked={state === "on"}
        disabled={state === "disabled"}
        size="sm"
      />
    </Frame>
  );
}

function inputSpecimen(state: string) {
  return (
    <Frame width="w-full max-w-[420px] flex-col gap-2">
      <Text class="font-mono text-xs font-bold text-foreground">
        Repository path
      </Text>
      <Input
        defaultValue={state === "invalid" ? "src/missing" : "src/components"}
        placeholder="src/components"
        invalid={state === "invalid"}
        disabled={state === "disabled"}
        accessibilityLabel="Repository path"
      />
      <Text class={state === "invalid" ? ERROR : HINT}>
        {state === "invalid"
          ? "[ERR] Path does not exist in this workspace."
          : state === "disabled"
            ? "Editing is locked while the workspace is offline."
            : "Relative to the project root."}
      </Text>
    </Frame>
  );
}

const SPECIMENS: Record<SnapshotComponent, (state: string) => JSX.Element> = {
  "ref-chip": refChipSpecimen,
  "attachment-strip": attachmentStripSpecimen,
  "queue-list": queueListSpecimen,
  checklist: checklistSpecimen,
  "decision-card": decisionCardSpecimen,
  "question-form": questionFormSpecimen,
  "elapsed-timer": elapsedTimerSpecimen,
  "shimmer-label": shimmerLabelSpecimen,
  "notice-banner": noticeBannerSpecimen,
  "error-state": errorStateSpecimen,
  "reconnect-bar": reconnectBarSpecimen,
  "secret-field": secretFieldSpecimen,
  "list-picker": listPickerSpecimen,
  "review-file-list": reviewFileListSpecimen,
  resizable: resizableSpecimen,
  "diff-view": diffViewSpecimen,
  composer: composerSpecimen,
  command: commandSpecimen,
  "tool-call": toolCallSpecimen,
  tree: treeSpecimen,
  "toggle-group": toggleGroupSpecimen,
  kbd: kbdSpecimen,
  switch: switchSpecimen,
  input: inputSpecimen,
};

export function L1Specimen() {
  return (
    <View class="w-full flex-1 flex-col gap-4">
      {() => {
        l1Theme();
        return SPECIMENS[l1Component()](l1State());
      }}
    </View>
  );
}
