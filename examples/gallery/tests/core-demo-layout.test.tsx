import { expect, open, test, type App, type LayoutTreeNode } from "nsh/test";

async function openComponent(app: App, query: string, title: string) {
  if (query === "Progress") {
    await app.press("Components >> nth=0");
    await app.press("Open Progress");
    await app.waitFor("id:component-preview");
    return;
  }
  await app.keyboard.press("mod+k");
  await app.type("Search components or docs...", query);
  await app.keyboard.press("enter");
  await app.waitFor("id:component-preview");
}

function expectInsideViewport(app: App, testID: string) {
  const layout = app.layout(`id:${testID}`);
  expect(layout).not.toBeNull();
  if (layout) {
    expect(layout.x).toBeGreaterThanOrEqual(0);
    expect(layout.x + layout.width).toBeLessThanOrEqual(390.5);
    expect(layout.width).toBeGreaterThan(0);
  }
}

test("fixed-glyph demos stay inside the compact viewport", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(390, 844);

  await openComponent(app, "ascii rule", "ASCII RULE");
  expectInsideViewport(app, "core-ascii-rule");
  expect(app.texts()).toContain("Labeled / unlabeled");

  await openComponent(app, "pixel grid", "PIXEL GRID");
  expectInsideViewport(app, "core-pixel-grid");
  expect(app.texts()).toContain("Sparse");

  await openComponent(app, "input otp", "INPUT OTP");
  expect(app.texts()).toContain("Compact / eight");
  expect(app.count("label:Backup code")).toBe(1);

  await openComponent(app, "carousel", "CAROUSEL");
  expectInsideViewport(app, "core-carousel");

  await openComponent(app, "toolbar", "TOOLBAR");
  expectInsideViewport(app, "core-toolbar");
  expect(app.texts()).toContain("Vertical");

}, 60000);

test("core demos follow the reference state groups", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1200);

  await openComponent(app, "button", "BUTTON");
  expect(app.texts()).toContain("Variants");
  expect(app.texts()).toContain("Sizes");
  expect(app.texts()).toContain("With icons");
  expect(app.texts()).toContain("Loading");

  await openComponent(app, "badge", "BADGE");
  expect(app.texts()).toContain("Variants");
  expect(app.texts()).toContain("With icon and counts");

  await openComponent(app, "Progress", "PROGRESS");
  expect(app.texts()).toContain("Indeterminate");

  await openComponent(app, "input", "INPUT");
  expect(app.texts()).toContain("Default");
  expect(app.texts()).toContain("With label");
  expect(app.texts()).toContain("Text types");

  await openComponent(app, "checkbox", "CHECKBOX");
  expect(app.texts()).toContain("With text");
  expect(app.texts()).toContain("Invalid");

  await openComponent(app, "dialog", "DIALOG");
  expect(app.texts()).toContain("Edit profile");
  expect(app.texts()).toContain("Confirmation");

  await openComponent(app, "attachment", "ATTACHMENT");
  expect(app.texts()).toContain("File states");
  expect(app.texts()).toContain("Structured file");
}, 60000);

test("FileIcon demo covers code, config, docs, image, archive and directory rows", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1000);
  await openComponent(app, "file icon", "src/main.rs");
  expect(app.texts()).toContain("src/main.rs");
  expect(app.texts()).toContain("package.json");
  expect(app.texts()).toContain("README.md");
  expect(app.texts()).toContain("photo.png");
  expect(app.texts()).toContain("bundle.zip");
  expect(app.texts()).toContain("directory");
}, 60000);

test("highlighted CodeBlock keeps a fixed narrow width when wrapping is off", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1000);
  await openComponent(app, "code block", "Source");
  const box = app.layout("id:codeblock-nowrap");
  expect(box).not.toBeNull();
  if (box) {
    expect(box.width).toBeLessThanOrEqual(421);
  }
  expect(app.texts().some((value) => value.includes("fn"))).toBe(true);
  expect(app.texts().some((value) => value.includes("main"))).toBe(true);
  expect(app.texts().some((value) => value.includes("deliberately long"))).toBe(true);
}, 60000);

test("TextView tableLayout fit wraps long Chinese and inline code inside a narrow chat column", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1000);
  await openComponent(app, "text view", "Document / text view");
  const box = app.layout("id:text-view-table-box");
  expect(box).not.toBeNull();
  if (!box) return;

  const inside = (text: string) => {
    const cell = app.layout(`text:${text}`);
    expect(cell).not.toBeNull();
    if (!cell) return;
    expect(cell.x).toBeGreaterThanOrEqual(box.x - 0.5);
    expect(cell.x + cell.width).toBeLessThanOrEqual(box.x + box.width + 0.5);
  };
  const findNode = (nodes: LayoutTreeNode[], testID: string): LayoutTreeNode | null => {
    for (const node of nodes) {
      if (node.testID === testID) return node;
      const found = findNode(node.children, testID);
      if (found) return found;
    }
    return null;
  };
  const findScroll = (node: LayoutTreeNode): LayoutTreeNode | null => {
    if (node.type === "scroll") return node;
    for (const child of node.children) {
      const found = findScroll(child);
      if (found) return found;
    }
    return null;
  };
  const scrollWidth = () => {
    const root = findNode(app.layoutTree(), "text-view-table");
    expect(root).not.toBeNull();
    if (!root) return 0;
    const scroll = findScroll(root);
    expect(scroll).not.toBeNull();
    return scroll?.children[0]?.frame.width ?? 0;
  };

  expect(scrollWidth()).toBeLessThanOrEqual(box.width + 0.5);
  inside("系统提示词与启动上下文注入策略，包含 provider 配置、工具说明和会话初始化");
  inside("负责组装系统提示词，在会话启动时注入，同时兼容多种 provider 配置与历史窗口裁剪");
  expect(app.texts()).toContain(
    "crates/core/src/prompt.rs::system_prompt / interactive_system_prompt",
  );

  await app.press("Append table row");
  await app.waitFor(
    "流式追加的会话恢复策略，包含错误重试与退避",
    { timeout: 5000 },
  );
  expect(scrollWidth()).toBeLessThanOrEqual(box.width + 0.5);
  inside("流式追加的会话恢复策略，包含错误重试与退避");
  inside("在流式输出过程中增量追加行，同时保持窄聊天列内的三列完整可见与自动换行");
});

test("TextView typesets math, wraps fenced code and copies it", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1100);
  await openComponent(app, "text view", "Document / text view");
  const texts = app.texts();
  expect(
    texts.some(
      (value) => value.includes("Inline math:") && !value.includes("$e^{i"),
    ),
  ).toBe(true);
  expect(texts.some((value) => value.includes("Direct environment:"))).toBe(true);
  expect(texts.some((value) => value.includes("\\begin{aligned}"))).toBe(false);
  expect(
    texts.some(
      (value) =>
        value.includes("Broken formula") &&
        value.includes("\\definitelynotacommand{"),
    ),
  ).toBe(true);
  expect(texts.some((value) => value.includes("Streaming e^{i"))).toBe(true);
  const markdown = app.layout("id:text-view-markdown");
  const codeBox = app.layout("id:text-view-code");
  expect(markdown).not.toBeNull();
  expect(codeBox).not.toBeNull();
  if (markdown && codeBox) {
    expect(codeBox.width).toBeLessThanOrEqual(markdown.width + 0.5);
  }
  expect(app.accessibility("role:button[Copy markdown code]")).not.toBeNull();
  await app.press("Copy markdown code");
  expect(app.clipboard()).toContain("long_line");
}, 60000);

test("composer accepts ghost suggestions with Tab and Right arrow, and continues lists on Shift+Enter", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 1000);
  await openComponent(app, "composer", "Prompt composer");

  await app.clear("Ghost composer");
  await app.keyboard.press("right");
  await app.waitFor("GHOST / accepted or typed · 30 chars");
  expect(app.value("Ghost composer")).toBe("and update the regression test");
  expect(app.shows("SUBMITTED")).toBe(false);

  await app.press("Suggestion off");
  await app.press("Suggestion on");
  await app.clear("Ghost composer");
  await app.keyboard.press("tab");
  await app.waitFor("GHOST / accepted or typed · 30 chars");
  expect(app.value("Ghost composer")).toBe("and update the regression test");

  await app.clear("id:list-composer");
  await app.type("id:list-composer", "- first");
  await app.keyboard.press("shift+enter");
  expect(app.value("id:list-composer")).toBe("- first\n- ");
  await app.type("id:list-composer", "second");
  expect(app.value("id:list-composer")).toBe("- first\n- second");

  await app.clear("id:list-composer");
  await app.type("id:list-composer", "1. first");
  await app.keyboard.press("shift+enter");
  expect(app.value("id:list-composer")).toBe("1. first\n2. ");

  await app.clear("id:list-composer");
  await app.type("id:list-composer", "- [ ] task");
  await app.keyboard.press("shift+enter");
  expect(app.value("id:list-composer")).toBe("- [ ] task\n- [ ] ");

  await app.type("id:list-composer", "done");
  await app.keyboard.press("enter");
  await app.waitFor("LIST / SUBMITTED / 21 chars");
}, 60000);

test("discrete slider shows step labels and the current value bubble", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 1000);
  await openComponent(app, "slider", "A native range control with a readable value.");

  const box = app.layout("id:effort-slider");
  expect(box).not.toBeNull();
  expect(app.texts()).toContain("AUTO");
  expect(app.texts()).toContain("EXTRA HIGH");
  expect(app.texts()).toContain("ULTRA");
  expect(app.texts().filter((value) => value === "MEDIUM").length).toBeGreaterThanOrEqual(2);
  expect(app.accessibility("role:adjustable[Reasoning effort MEDIUM]")).not.toBeNull();
}, 60000);
