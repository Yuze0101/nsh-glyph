import { expect, open, test } from "nsh/test";

async function openComponent(
  app: Awaited<ReturnType<typeof open>>,
  query: string,
  heading: string,
) {
  await app.keyboard.press("mod+k");
  await app.type("Search components or docs...", query);
  await app.keyboard.press("enter");
  await app.waitFor("id:component-preview");
  await app.waitFor(heading);
}

test("settings, themes, hints and inserted corrections respond", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);

  await openComponent(app, "settings list", "Settings page");
  expect(app.shows("Appearance")).toBe(true);
  await app.type("Search settings >> nth=0", "compact");
  expect(app.shows("Manual compaction")).toBe(true);
  expect(app.texts().some((value) => value === "Notifications")).toBe(false);
  await app.clear("Search settings >> nth=0");
  await app.type("Search settings >> nth=0", "zzzz");
  await app.waitFor('No settings match "zzzz"');

  await openComponent(app, "theme swatches", "Appearance");
  expect(app.shows("[✓] Current")).toBe(true);
  expect(app.texts().some((value) => value.includes("Monochrome"))).toBe(true);
  expect(app.count("role:radiogroup[Theme]")).toBeGreaterThan(0);
  expect(app.shows("[✓] 当前")).toBe(true);
  expect(app.shows("[A] 自动")).toBe(true);
  expect(app.shows("[i] 不可用 · 未加载主题文件。")).toBe(true);
  expect(app.count("role:radiogroup[主题]")).toBeGreaterThan(0);

  await openComponent(app, "hint note", "Non-blocking hint");
  await app.press("Understood");
  await app.waitFor("[OK] Mark learned");
  await app.press("Read hint: Mark learned. Show again");
  expect(app.shows("Rate limit approaching")).toBe(true);
  await app.press("Collapse");
  await app.waitFor("[OK] Mark learned");
  await app.press("Read hint: Mark learned. Show again");
  await app.keyboard.press("escape");
  await app.waitFor("Hint dismissed.");

  await openComponent(app, "queue list", "Queued follow-ups");
  await app.press("Withdraw inserted correction 1 >> nth=1");
  await app.waitFor("WITHDRAW / m1");
}, 60000);

test("Theme runtime font overrides preserve theme colors and reset cleanly", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);
  await openComponent(app, "theme swatches", "Appearance");
  await app.waitFor("id:theme-font-mono");

  await app.press("Select ASCII theme");
  const monoBefore = app.spanStyle("text:Mono sample / code 0123");
  expect(monoBefore.fontFamily ?? "").toContain("JetBrains Mono");
  const color = monoBefore.color;

  await app.press("Apply runtime fonts");
  const mono = app.spanStyle("text:Mono sample / code 0123");
  const display = app.spanStyle("text:Display sample");
  const sans = app.spanStyle("text:Sans sample");
  expect(mono.fontFamily ?? "").toContain("Menlo");
  expect(display.fontFamily ?? "").toContain("Georgia");
  expect(sans.fontFamily ?? "").toContain("system-ui");
  expect(mono.color).toBe(color);
  expect(app.shows("FONTS / Menlo + Georgia + system-ui")).toBe(true);

  await app.press("Change mono font");
  const monoAfter = app.spanStyle("text:Mono sample / code 0123");
  const displayAfter = app.spanStyle("text:Display sample");
  expect(monoAfter.fontFamily ?? "").toContain("Courier New");
  expect(displayAfter.fontFamily ?? "").toContain("Georgia");
  expect(monoAfter.color).toBe(color);

  await app.press("Reset runtime fonts");
  const monoReset = app.spanStyle("text:Mono sample / code 0123");
  const displayReset = app.spanStyle("text:Display sample");
  expect(monoReset.fontFamily ?? "").toContain("JetBrains Mono");
  expect(displayReset.fontFamily ?? "").toContain("Doto");
  expect(monoReset.color).toBe(color);
}, 60000);

test("ThemeSwatches cards wrap inside a 688px column without overflow", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);
  await openComponent(app, "theme swatches", "Appearance");

  const box = app.layout("id:theme-swatches-688");
  const alpha = app.layout("role:radio[Alpha, ASCII light, current]");
  const beta = app.layout("role:radio[Beta, ASCII dark]");
  const gamma = app.layout("role:radio[Gamma, Monochrome light]");
  expect(box).not.toBeNull();
  expect(alpha).not.toBeNull();
  expect(beta).not.toBeNull();
  expect(gamma).not.toBeNull();
  if (box && alpha && beta && gamma) {
    for (const card of [alpha, beta, gamma]) {
      expect(card.x).toBeGreaterThanOrEqual(box.x - 0.5);
      expect(card.x + card.width).toBeLessThanOrEqual(box.x + box.width + 0.5);
      expect(card.width).toBeGreaterThanOrEqual(210);
    }
  }
}, 60000);

test("Tabs keep inline, overflow and reorder in children order after a middle insert", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);

  await openComponent(app, "tabs", "Order probe");
  await app.press("Reset probe");
  await app.press("Insert mid");
  await app.waitFor("PROBE / insert x → a x b c d e f g");

  const probeList = app.accessibility("role:tablist[Order probe tabs]");
  const tabs = (probeList?.children ?? []).filter((node) => node.role === "tab");
  expect(tabs.filter((node) => !node.disabled).map((node) => node.name)).toEqual([
    "a",
    "x",
    "b",
    "c",
    "d",
    "e",
  ]);
  expect(tabs.filter((node) => node.disabled).map((node) => node.name)).toEqual(["f", "g"]);

  await app.press("Show 2 more tabs");
  await app.waitFor("f");
  expect(app.count("role:menuitem[f]")).toBe(1);
  expect(app.count("role:menuitem[g]")).toBe(1);
  expect(app.count("role:menuitem")).toBe(2);

  await app.keyboard.press("escape");
  await app.press("Focus selected tab");
  await app.keyboard.press("alt+arrowright");
  await app.waitFor("PROBE REORDER / x < a < b < c < d < e < f < g");

  const reordered = app.accessibility("role:tablist[Order probe tabs]");
  const reorderedTabs = (reordered?.children ?? []).filter(
    (node) => node.role === "tab" && !node.disabled,
  );
  expect(reorderedTabs.map((node) => node.name)).toEqual(["x", "a", "b", "c", "d", "e"]);
}, 60000);
