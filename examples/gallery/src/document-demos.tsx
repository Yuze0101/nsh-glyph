import type { JSX } from "nsh";
import { signal, Text, untracked, View } from "nsh";
import {
  Badge,
  Button,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
  CodeBlockView,
  DiffView,
  DockArea,
  Editor,
  RichEditor,
  Terminal,
  TextView,
} from "nsh-glyph";
import type { DockPanel, DockTab } from "nsh-glyph";

const OLD_SOURCE = `fn build() {
    run(false);
}
`;

const NEW_SOURCE = `fn build() {
    run(true);
}
`;

const BOUNDED_PATCH = `--- a/src/main.rs
+++ b/src/main.rs
@@ -1,11 +1,12 @@
 fn main() {
-    let retries = 1;
+    let retries = 3;
     let timeout = 30;
     let label = "release";
-    println!("{retries}");
+    println!("{retries} / {timeout}");
     let ready = true;
     if ready {
         run();
     }
+    log("done");
     done();
 }
`;

const BROKEN_PATCH = `--- a/src/main.rs
+++ b/src/main.rs
@@ -1,4 +1,4 @@
 fn main() {
-    let retries = 1;
+    let retries = 3;
`;

const diffParseError = signal("NONE");
const diffReviewLog = signal("DIFF REVIEW / idle");

const REVIEW_PATCH = `--- a/src/release.rs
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
`;

const EDITOR_SOURCE = `fn main() {
    let status = build("release");
    println!("{status}");
}
`;

const RICH_CONTENT = {
  type: "doc",
  content: [
    {
      type: "heading",
      attrs: { level: 1 },
      content: [{ type: "text", text: "Release 0.1" }],
    },
    {
      type: "paragraph",
      content: [
        { type: "text", text: "Native documents and workspace surfaces are " },
        { type: "text", marks: [{ type: "bold" }], text: "ready" },
        { type: "text", text: "." },
      ],
    },
    {
      type: "bulletList",
      content: [
        {
          type: "listItem",
          content: [
            {
              type: "paragraph",
              content: [{ type: "text", text: "Rust remains the source of truth." }],
            },
          ],
        },
        {
          type: "listItem",
          content: [
            {
              type: "paragraph",
              content: [{ type: "text", text: "TSX imports the registered wrappers." }],
            },
          ],
        },
      ],
    },
  ],
};

const MARKDOWN = `# Release notes

The terminal-paper document family is ready.

Inline math: $e^{i\\pi} + 1 = 0$ and \\(a^2 + b^2 = c^2\\).

$$
\\int_0^1 x\\,dx = \\frac{1}{2}
$$

\\[
\\sum_{i=1}^n i = \\frac{n(n+1)}{2}
\\]

Direct environment:

\\begin{aligned}
a &= b + c \\\\
d &= e - f
\\end{aligned}

Broken formula: $\\definitelynotacommand{$ still shows its TeX source.

## Checks

- Rust tests pass
- TSX declarations emitted
- Web bundle ready

\`\`\`rust
fn main() {
    let long_line = "a deliberately long code line that should wrap inside the narrow markdown column instead of forcing horizontal overflow";
    println!("{long_line}");
}
\`\`\`
`;

const STREAMING_MARKDOWN = "Streaming \\(e^{i";

const TABLE_MARKDOWN = `| Area | Location | Behavior |
| --- | --- | --- |
| 系统提示词与启动上下文注入策略，包含 provider 配置、工具说明和会话初始化 | \`crates/core/src/prompt.rs::system_prompt / interactive_system_prompt\` | 负责组装系统提示词，在会话启动时注入，同时兼容多种 provider 配置与历史窗口裁剪 |
| 交互式历史读取、长上下文裁剪、工具调用记录与回放链路 | \`crates/core/src/history.rs::interactive_history / restore_context\` | 用于交互式对话历史的读取与裁剪，支持长上下文、工具调用记录和流式增量更新 |`;

const tableMarkdown = signal(TABLE_MARKDOWN);

const EXTRA_TABLE_ROW = `\n| 流式追加的会话恢复策略，包含错误重试与退避 | \`crates/core/src/recovery.rs::restore_session\` | 在流式输出过程中增量追加行，同时保持窄聊天列内的三列完整可见与自动换行 |`;

const streamingMarkdown = signal(STREAMING_MARKDOWN);

function DemoFrame(props: { label: string; children: JSX.Element }) {
  return (
    <View class="w-full max-w-[760px] flex-col gap-2">
      <Text class="font-mono text-[11px] font-bold text-muted-foreground">
        {props.label}
      </Text>
      {props.children}
    </View>
  );
}

function DiffDemo() {
  return (
    <View class="w-full gap-4">
      <DemoFrame label="Document / diff">
        <DiffView
          testID="diff-valid"
          oldValue={OLD_SOURCE}
          newValue={NEW_SOURCE}
          language="rust"
          layout="split"
          class="h-[300px]"
        />
      </DemoFrame>
      <DemoFrame label="Bounded viewport / maxHeight">
        <DiffView
          testID="diff-bounded"
          patch={BOUNDED_PATCH}
          language="rust"
          layout="unified"
          maxHeight={160}
        />
      </DemoFrame>
      <DemoFrame label="Malformed patch / parse fallback">
        <DiffView
          testID="diff-broken"
          patch={BROKEN_PATCH}
          language="rust"
          layout="unified"
          onParseError={(event) =>
            untracked(() => diffParseError.set(event.message))
          }
        />
        <Text class="font-mono text-[11px] text-muted-foreground">
          {`PARSE / ${diffParseError()}`}
        </Text>
      </DemoFrame>
      <DemoFrame label="Review toolbar / hunk actions / summary">
        <DiffView
          testID="diff-review"
          patch={REVIEW_PATCH}
          language="rust"
          layout="unified"
          maxHeight={220}
          toolbarTabs={["All", "Uncommitted", "Last turn"]}
          defaultTab="Uncommitted"
          defaultReviewedFiles={[]}
          showReviewed
          showHunkActions
          acceptLabel="Accept hunk"
          rejectLabel="Reject hunk"
          summaryStrip={
            <Text class="font-mono text-[11px] text-muted-foreground">
              {"Review the hunk before committing."}
            </Text>
          }
          onScopeChange={(event) => diffReviewLog.set(`SCOPE / ${event.scope}`)}
          onReviewChange={(event) =>
            diffReviewLog.set(
              `REVIEWED / ${event.path} ${event.reviewed ? "on" : "off"}`,
            )
          }
          onHunkAccept={(event) =>
            diffReviewLog.set(`ACCEPT / ${event.path} #${event.index}`)
          }
          onHunkReject={(event) =>
            diffReviewLog.set(`REJECT / ${event.path} #${event.index}`)
          }
        />
        <Text class="font-mono text-[11px] text-muted-foreground">
          {diffReviewLog()}
        </Text>
      </DemoFrame>
    </View>
  );
}

function EditorDemo() {
  return (
    <DemoFrame label="Document / editor">
      <Editor
        defaultValue={EDITOR_SOURCE}
        language="rust"
        lineNumbers
        maxRows={12}
        softWrap
        accessibilityLabel="Rust code editor"
        class="max-h-[320px]"
      />
    </DemoFrame>
  );
}

function RichEditorDemo() {
  return (
    <DemoFrame label="Document / rich editor">
      <RichEditor
        content={RICH_CONTENT}
        placeholder="Write a release note..."
        accessibilityLabel="Release notes editor"
        class="max-h-[320px]"
      />
    </DemoFrame>
  );
}

function TextDemo() {
  return (
    <View class="w-full gap-5">
      <DemoFrame label="Document / text view">
        <TextView
          testID="text-view-markdown"
          markdown={MARKDOWN}
          selectable
          links="report"
          options={{ streaming: true }}
          class="w-full"
          renderCodeBlock={(block) => (
            <View testID="text-view-code" class="w-full min-w-0">
              <CodeBlockView>
                <CodeBlockHeader>
                  <CodeBlockTitle title={block.language ?? "code"} />
                  <CodeBlockActions>
                    <CodeBlockCopyButton
                      value={block.code}
                      accessibilityLabel="Copy markdown code"
                    />
                  </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent
                  code={block.code}
                  language={block.language}
                  wrap
                />
              </CodeBlockView>
            </View>
          )}
        />
      </DemoFrame>
      <DemoFrame label="Document / streaming math">
        <TextView
          testID="text-view-streaming"
          markdown={streamingMarkdown()}
          selectable
          links="report"
          options={{ streaming: true }}
          streamingCaret={<Text class="font-mono text-xs text-primary">▌</Text>}
          class="w-full"
        />
      </DemoFrame>
      <DemoFrame label="Document / narrow chat table">
        <View class="w-full max-w-[880px] min-w-0" testID="text-view-table-box">
          <TextView
            testID="text-view-table"
            markdown={tableMarkdown()}
            selectable
            links="report"
            tableScrollbar
            options={{ streaming: true }}
            tableLayout="fit"
            class="w-full min-w-0"
          />
        </View>
        <Button
          label="Append table row"
          size="sm"
          variant="outline"
          onPress={() => tableMarkdown.set(tableMarkdown() + EXTRA_TABLE_ROW)}
        />
      </DemoFrame>
    </View>
  );
}

function DockPanelContent(props: { panel: DockPanel }) {
  if (props.panel.id === "files") {
    const files = ["dock_area.rs", "tabs.rs", "tree.rs", "README.md"];
    return (
      <View class="h-full w-full flex-col gap-1 p-2">
        <Text class="px-2 pb-1 font-mono text-[11px] font-bold text-muted-foreground">
          Explorer
        </Text>
        {files.map((file, index) => (
          <View
            class={`flex-row items-center gap-2 px-2 py-1.5 font-mono text-xs ${
              index === 0 ? "bg-accent text-accent-foreground" : "text-muted-foreground"
            }`}
          >
            <Text>{index === 0 ? ">" : " "}</Text>
            <Text class="truncate">{file}</Text>
          </View>
        ))}
      </View>
    );
  }
  if (props.panel.id === "preview") {
    return (
      <View class="h-full w-full flex-col gap-2 p-4">
        <Text class="font-mono text-[11px] font-bold text-muted-foreground">
          Preview
        </Text>
        <View class="gap-1 border border-border bg-background p-3">
          <Text class="font-mono text-xs text-foreground">{`fn main() {`}</Text>
          <Text class="font-mono text-xs text-accent-foreground">{`    dock_area::render();`}</Text>
          <Text class="font-mono text-xs text-foreground">{`}`}</Text>
        </View>
      </View>
    );
  }
  if (props.panel.id === "output") {
    return (
      <View class="h-full w-full flex-col gap-1 p-2">
        <Text class="px-2 font-mono text-[11px] font-bold text-muted-foreground">
          Output
        </Text>
        <Text class="px-2 font-mono text-[11px] text-muted-foreground">{`> cargo check --workspace`}</Text>
        <Text class="px-2 font-mono text-[11px] text-foreground">{`  finished in 0.42s`}</Text>
      </View>
    );
  }
  return (
    <View class="h-full w-full flex-col gap-3 p-4">
      <View class="flex-row items-center justify-between">
        <Text class="font-mono text-xs font-bold text-foreground">Release notes</Text>
        <Badge label="draft" variant="outline" />
      </View>
      <Text class="font-mono text-xs leading-relaxed text-muted-foreground">
        Drag tabs between groups, resize the split, or use a narrow window for compact mode.
      </Text>
      <View class="gap-1 border-l-2 border-primary pl-3">
        <Text class="font-mono text-[11px] text-foreground">{`- dock tabs keep their state`}</Text>
        <Text class="font-mono text-[11px] text-foreground">{`- splits resize with matrix handles`}</Text>
        <Text class="font-mono text-[11px] text-foreground">{`- compact width turns docks into sheets`}</Text>
      </View>
    </View>
  );
}

function DockDemo() {
  return (
    <DemoFrame label="Workspace / dock area">
      <DockArea
        class="h-[340px]"
        defaultLayout={{
          center: {
            type: "split",
            axis: "horizontal",
            children: [
              { type: "tabs", panels: ["notes"], activeIndex: 0 },
              { type: "tabs", panels: ["preview"], activeIndex: 0 },
            ],
          },
          left: {
            layout: { type: "tabs", panels: ["files"], activeIndex: 0 },
            size: 190,
          },
          bottom: {
            layout: { type: "tabs", panels: ["output"], activeIndex: 0 },
            size: 110,
          },
        }}
        renderTab={(tab: DockTab) => (
          <Text class="font-mono text-[11px] font-bold">
            {tab.panel}
          </Text>
        )}
        renderPanel={(panel: DockPanel) => <DockPanelContent panel={panel} />}
      />
    </DemoFrame>
  );
}

function TerminalDemo() {
  const writes = signal(0);
  let terminal:
    | {
        write(data: string): void;
        reset(): void;
        text(): string;
        focus(): void;
        clearInput(): void;
      }
    | undefined;

  const echo = () => {
    writes.update((value) => value + 1);
    terminal?.write(
      `\u001b[32m$ nsh check --run ${writes()}\u001b[0m\r\n` +
        "\u001b[90m12:04:03\u001b[0m  cargo check\r\n" +
        "\u001b[90m12:04:04\u001b[0m  nsh test / 6 passed\r\n" +
        "\u001b[1mREADY / WEB + NATIVE\u001b[0m\r\n",
    );
    terminal?.focus();
  };

  return (
    <DemoFrame label="Workspace / terminal">
      <View class="w-full flex-col gap-2">
        <View class="border border-border bg-card p-3">
          <Text class="font-mono text-xs leading-5 text-muted-foreground">
            {"> nsh build --release"}
          </Text>
          <Text class="font-mono text-xs leading-5 text-foreground">
            {"12:04:03 emit    tsx declarations generated"}
          </Text>
          <Text class="font-mono text-xs leading-5 text-accent-foreground">
            {"Ready / 3 modules / 0 errors"}
          </Text>
        </View>
        <Terminal
          ref={(node) => {
            terminal = node as unknown as typeof terminal;
          }}
          scrollback={1000}
          accessibilityLabel="Interactive terminal surface"
          class="h-[180px]"
        />
        <View class="flex-row flex-wrap items-center gap-2">
          <Button label="Echo build" size="sm" variant="ascii" onPress={echo} />
          <Button
            label="Read text"
            size="sm"
            variant="outline"
            onPress={() => {
              const text = terminal?.text() ?? "";
              console.log(text);
            }}
          />
          <Button
            label="Reset"
            size="sm"
            variant="outline"
            onPress={() => {
              terminal?.reset();
              writes.set(0);
            }}
          />
          <Badge label={`${writes()} writes`} variant="outline" />
        </View>
        <Text class="font-mono text-[11px] leading-4 text-muted-foreground">
          {"[ REF ] TerminalApi.write, reset, text, focus and clearInput are forwarded through the TSX ref."}
        </Text>
      </View>
    </DemoFrame>
  );
}

export function DocumentDemo(props: { kind: string }) {
  switch (props.kind) {
    case "DiffView":
      return <DiffDemo />;
    case "Editor":
      return <EditorDemo />;
    case "RichEditor":
      return <RichEditorDemo />;
    case "TextView":
      return <TextDemo />;
    case "DockArea":
      return <DockDemo />;
    case "Terminal":
      return <TerminalDemo />;
    default:
      return (
        <Text class="font-mono text-xs text-muted-foreground">
          {`No document demo registered for ${props.kind}.`}
        </Text>
      );
  }
}
