import { expect, open, test } from "nsh/test";
import { catalog, families } from "../src/catalog";

test("navigates the component docs and runs live demos", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 900);
  expect(app.texts()).toContain("Native UI components for Rust and TSX.");
  expect(app.texts()).toContain(
    `${catalog.length} square-edged components and 704 pixel icons built on NSH 0.11. Write once in Rust, then use from Rust or TSX with generated types.`,
  );

  await app.press("All components");
  expect(app.texts()).toContain(
    `${catalog.length} Rust-first components across ${families.length} families. Select any component to inspect its live demo and API.`,
  );
  await app.press("Filter Actions");
  await app.press("Open Button");
  await app.waitFor("id:component-preview");

  await app.press("API tab");
  expect(app.texts()).toContain("PROPS");
  expect(app.texts()).toContain("EVENTS");
  await app.press("Usage tab");
  expect(app.texts()).toContain("Button.tsx");
  await app.keyboard.press("mod+k");
  await app.type("Search components or docs...", "calendar");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Month and date selection with dense day cells.");
});

test("button copy receipt copies, announces, and settles on the lattice clock", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(1440, 900);
  await app.press("All components");
  await app.press("Filter Actions");
  await app.press("Open Button");
  await app.waitFor("id:component-preview");

  await app.press("Copy path");
  expect(app.clipboard()).toBe("src/components/workspace");
  expect(app.shows("[OK] Copied")).toBe(true);
  expect(app.accessibility("role:button[Copied]")).not.toBeNull();
  await app.wait(2300);
  expect(app.shows("[OK] Copied")).toBe(false);
  expect(app.accessibility("role:button[Copy path]")).not.toBeNull();

  await app.press("Copy session");
  expect(app.clipboard()).toBe("session-42");
  expect(app.shows("[OK]")).toBe(true);
  expect(app.accessibility("role:button[Session copied]")).not.toBeNull();

  const undo = app.layout("id:undo-icon-button");
  expect(undo).not.toBeNull();
  await app.press("Copy icon");
  expect(app.clipboard()).toBe("icon-copy");
  expect(app.accessibility("role:button[Icon copied]")).not.toBeNull();
  expect(app.shows("[OK] Copied")).toBe(false);
  const copyIcon = app.layout("id:copy-icon-button");
  expect(copyIcon).not.toBeNull();
  if (copyIcon && undo) {
    expect(copyIcon.width).toBeLessThanOrEqual(30);
    expect(copyIcon.x + copyIcon.width).toBeLessThanOrEqual(undo.x + 0.5);
  }
}, 60000);
