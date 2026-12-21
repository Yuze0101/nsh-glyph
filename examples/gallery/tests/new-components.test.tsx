import { expect, open, test, type AccessibilityNode, type App } from "nsh/test";

async function openComponent(app: App, query: string, title: string) {
  await app.keyboard.press("mod+k");
  await app.type("Search components or docs...", query);
  await app.keyboard.press("enter");
  await app.waitFor("id:component-preview");
}

function accessibleNames(node: AccessibilityNode | null): string[] {
  if (!node) return [];
  return [node.name, ...node.children.flatMap(accessibleNames)];
}

test("new component demos keep their documented interactions", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "nav stack", "NAV STACK");
  expect(app.texts()).toContain("Current route");
  expect(app.texts()).toContain("Release notes");

  await openComponent(app, "nav page", "NAV PAGE");
  expect(app.texts()).toContain("Dismissals / 0");
  await app.press("Push child");
  await app.waitFor("Child 2");
  await app.back();
  await app.waitFor("Settings");
  expect(app.texts()).toContain("Back events / 1");

  await openComponent(app, "submenu", "SUBMENU");
  await app.press("Export menu");
  await app.waitFor("Quick export");
  await app.press("Export as");
  await app.waitFor("JSON");
  expect(app.texts()).toContain("CSV");

  await openComponent(app, "date picker", "DATE PICKER");
  const trigger = app.layout("text:Release");
  const clear = app.layout("Clear date");
  expect(trigger).not.toBeNull();
  expect(clear).not.toBeNull();
  if (trigger && clear) {
    expect(clear.x).toBeGreaterThan(trigger.x);
    expect(Math.abs(clear.y - trigger.y)).toBeLessThan(20);
  }
  await app.press("text:Release");
  await app.waitFor("December");
  const calendarTexts = app.texts();
  expect(calendarTexts).toContain("SU");
  await app.keyboard.press("escape");

  await openComponent(app, "number input", "NUMBER INPUT");
  await app.clear("Build count");
  expect(app.value("Build count")).toBe("");
  expect(app.texts()).toContain("Value / empty");

  await openComponent(app, "avatar", "AVATAR");
  expect(app.shows("text:+3")).toBe(true);
  const avatarNames = accessibleNames(app.accessibility());
  expect(avatarNames).toContain("Project members");

  await openComponent(app, "color picker", "COLOR PICKER");
  expect(accessibleNames(app.accessibility())).toContain("Accent");
  const alpha = app.layout("text:ALPHA");
  expect(alpha).not.toBeNull();
  if (alpha) {
    expect(alpha.width).toBeGreaterThanOrEqual(44);
    expect(alpha.height).toBeLessThan(20);
  }

  await openComponent(app, "calendar", "CALENDAR");
  const previous = app.layout("role:button[Previous month, single]");
  const next = app.layout("role:button[Next month, single]");
  expect(previous).not.toBeNull();
  expect(next).not.toBeNull();
  expect(app.texts()).toContain("December");

  await openComponent(app, "menu button", "MENU BUTTON");
  const menuTrigger = app.layout("role:button[Document actions]");
  expect(menuTrigger).not.toBeNull();
  if (menuTrigger) expect(menuTrigger.width).toBeLessThan(300);
}, 60000);

test("compact SplitView and TitleBar remain usable", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(390, 844);

  await openComponent(app, "split view", "SPLIT VIEW");
  expect(app.shows("Mailboxes")).toBe(true);
  await app.press("Open Inbox");
  await app.waitFor("Messages / Inbox");
  await app.press("Open Release notes");
  await app.waitFor("Message / detail");
  expect(app.texts()).toContain("Release notes");
  await app.press("Back to messages");
  await app.waitFor("Messages / Inbox");
  await app.press("Back to workspace");
  await app.waitFor("Mailboxes");

  await openComponent(app, "title bar", "TITLE BAR");
  const names = accessibleNames(app.accessibility());
  expect(names.some((name) => name.includes("Workspace"))).toBe(true);
  expect(names.some((name) => name.includes("Ready"))).toBe(true);
  expect(names).toContain("local");
}, 60000);

test("completed partials expose their full interactive surfaces", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "navigation menu", "NAVIGATION MENU");
  expect(app.texts()).toContain("Viewport / Open / select / None");
  await app.press("Reference");
  await app.press("Tokens");
  await app.waitFor("Viewport / Closed / select / tokens");

  await openComponent(app, "menubar", "MENUBAR");
  await app.press("text:File");
  await app.waitFor("New Tab");
  await app.press("text:New Tab");
  await app.waitFor("Menu / Closed / action / new tab");

  

  await app.keyboard.press("mod+k");
  await app.type("Search components or docs...", "terminal");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  await app.waitFor("id:component-preview");
  await app.press("Echo build");
  await app.waitFor("READY / WEB + NATIVE");
  expect(app.texts().some((text) => text.includes("TerminalApi.write"))).toBe(true);

  await openComponent(app, "toast", "TOAST");
  await app.press("Success");
  await app.waitFor("Event has been created.");
  await app.press("Dismiss all");

  await openComponent(app, "data table", "DATA TABLE");
  await app.press("Dump rows");
  await app.waitFor("DUMP / 4 cols / 6 rows");
  await app.press("Clear selection");
  await app.press("Scroll row 6");
}, 60000);
