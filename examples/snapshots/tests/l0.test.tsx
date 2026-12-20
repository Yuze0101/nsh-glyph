import { expect, open, test, type App } from "nsh/test";

import {
  captures,
  type Capture,
  type SnapshotComponent,
} from "../src/matrix";

const OUT = "examples/snapshots/.out/raw/l0/";

async function apply(app: App, capture: Capture) {
  await app.setColorScheme(capture.theme === "dark" ? "dark" : "light");
  await app.host.send("l0:scenario", {
    component: capture.component,
    state: capture.state,
    theme: capture.theme,
  });
  await app.wait(90);
}

const FOCUS_TABS: Partial<Record<SnapshotComponent, number>> = {
  dialog: 2,
};

async function focus(app: App, capture: Capture) {
  const tabs = FOCUS_TABS[capture.component] ?? 1;
  for (let step = 0; step < tabs; step += 1) {
    await app.keyboard.press("tab");
  }
  await app.wait(50);
}

function tuiPath(capture: Capture, width: number, height: number) {
  return `${OUT}tui/${capture.component}__${capture.state}__${capture.theme}__${width}x${height}.json`;
}

function guiPath(capture: Capture) {
  return `${OUT}gui/${capture.component}__${capture.state}__${capture.theme}.png`;
}

async function captureTui(
  app: App,
  capture: Capture,
  width: number,
  height: number,
) {
  await apply(app, capture);
  if (capture.state === "focus") await focus(app, capture);
  const bytes = await app.screenshot(tuiPath(capture, width, height));
  const picture = JSON.parse(new TextDecoder().decode(new Uint8Array(bytes)));
  expect(picture.format).toBe("nsh-tui-cells");
  expect(picture.rows.length).toBe(height);
  expect(picture.rows[0].length).toBe(width);
}

async function captureGui(app: App, capture: Capture) {
  await apply(app, capture);
  if (capture.state === "hover") {
    await app.hover("id:l0-target");
    await app.wait(60);
  } else {
    await app.hover("id:l0-header");
    await app.wait(20);
    if (capture.state === "focus") await focus(app, capture);
  }
  const bytes = await app.screenshot(guiPath(capture));
  expect(bytes[0]).toBe(0x89);
  expect(bytes[1]).toBe(0x50);
  const view = new DataView(
    bytes.buffer,
    bytes.byteOffset,
    bytes.byteLength,
  );
  expect(view.getUint32(16)).toBe(1200);
  expect(view.getUint32(20)).toBe(800);
}

test(
  "snapshot: L0 TUI frames at 120x40 and 80x24",
  async () => {
    const wide = await open("../App.tsx", { width: 960, height: 640 });
    for (const capture of captures("tui")) {
      await captureTui(wide, capture, 120, 40);
    }
    const narrow = await open("../App.tsx", { width: 640, height: 384 });
    for (const capture of captures("tui")) {
      await captureTui(narrow, capture, 80, 24);
    }
  },
  300000,
);

test(
  "snapshot: L0 GUI frames at 1200x800",
  async () => {
    const app = await open("../App.tsx", { width: 1200, height: 800 });
    await app.setViewport(1200, 800);
    for (const capture of captures("gui")) {
      await captureGui(app, capture);
    }
  },
  300000,
);

test(
  "snapshot: every core component and state is covered",
  () => {
    const components = new Set<SnapshotComponent>();
    for (const capture of captures("tui")) components.add(capture.component);
    expect(components.size).toBe(8);
    expect(captures("tui").length).toBe(84);
    expect(captures("gui").length).toBe(108);
  },
);
