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

interface TuiCell {
  symbol: string;
}

interface TuiPicture {
  rows: TuiCell[][];
}

async function tuiRows(app: Awaited<ReturnType<typeof open>>) {
  const bytes = await app.screenshot();
  const picture = JSON.parse(
    new TextDecoder().decode(new Uint8Array(bytes)),
  ) as TuiPicture;
  return picture.rows.map((row) => row.map((cell) => cell.symbol).join(""));
}

test("composer exposes slots and ref focus while keeping Return, shift-newline and Stop", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "composer", "Prompt composer");

  expect(app.shows("Retry")).toBe(true);
  expect(
    app.shows(
      "CMD+N NEW · CMD+F SEARCH · ENTER SEND · SHIFT+ENTER NEWLINE",
    ),
  ).toBe(true);
  await app.press("Retry");
  await app.waitFor("RETRY / ready");

  await app.clear("Agent prompt");
  await app.type("Agent prompt", "Fix failing tests");
  await app.keyboard.press("shift+enter");
  await app.type("Agent prompt", "and explain");
  expect(app.value("Agent prompt")).toContain("\n");

  // Pressing a toolbar button moves keyboard focus off the field; the ref
  // must put it back before Return can submit.
  await app.press("Retry");
  await app.press("Focus prompt");
  await app.keyboard.press("enter");
  await app.waitFor("SUBMITTED / 29 chars");
  await app.press("Stop");
  await app.waitFor("STOPPED / draft kept");
}, 60000);

test("composer exposes fieldTestID and a cancelling state that keeps editing but locks Stop", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "composer", "Prompt composer");

  expect(app.layout("id:agent-prompt")).not.toBeNull();
  await app.clear("id:agent-prompt");
  await app.type("id:agent-prompt", "Draft while cancelling");
  expect(app.value("id:agent-prompt")).toBe("Draft while cancelling");
  await app.keyboard.press("enter");
  await app.waitFor("SUBMITTED / 22 chars");

  await app.press("Request cancel");
  await app.waitFor("CANCELLING / stop locked");
  expect(app.shows("Cancelling. Stop is unavailable.")).toBe(true);
  expect(app.accessibility("role:button[Stop]")?.disabled).toBe(true);

  await app.type("id:agent-prompt", " + more");
  expect(app.value("id:agent-prompt")).toContain(
    "Draft while cancelling + more",
  );
  await app.keyboard.press("enter");
  expect(app.shows("CANCELLING / stop locked")).toBe(true);
  expect(app.shows("SUBMITTED / 29 chars")).toBe(false);

  await app.press("Finish cancel");
  await app.waitFor("CANCELLED / draft kept");
  expect(app.accessibility("role:button[Stop]")).toBeNull();
}, 60000);

test("composer reports pasted text, files, file URLs and oversize files before onChange", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 1000);
  await openComponent(app, "composer", "Prompt composer");

  await app.paste("id:paste-composer", {
    text: "hello ",
    files: ["examples/gallery/icon.png"],
    uris: ["file:///tmp/shot.png"],
  });
  await app.waitFor("ORDER / PC");
  expect(
    app
      .texts()
      .some(
        (value) =>
          value.includes("PASTE / hello") &&
          value.includes("files:icon.png:image/png:37555:true"),
      ),
  ).toBe(true);
  expect(
    app.texts().some((value) => value.includes("uris:file:///tmp/shot.png")),
  ).toBe(true);
  expect(app.value("id:paste-composer")).toContain("hello ");
  await app.keyboard.press("enter");
  await app.waitFor("SUBMIT / hello ");

  await app.clear("id:paste-composer");
  await app.paste("id:paste-composer", { files: ["examples/gallery/icon.png"] });
  expect(app.value("id:paste-composer")).toBe("");
  await app.paste("id:paste-composer", { uris: ["file:///tmp/shot.png"] });
  expect(app.value("id:paste-composer")).toBe("");

  await app.paste("id:paste-limited", {
    text: "big ",
    files: ["examples/gallery/icon.png"],
  });
  await app.waitFor("LIMITED / files:0 / too:icon.png:image/png:37555");
  expect(app.value("id:paste-limited")).toBe("big ");
}, 60000);

test("diff view bounds its viewport and reports malformed patches", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "diff view", "Document / diff");

  const valid = app.layout("id:diff-valid");
  const bounded = app.layout("id:diff-bounded");
  const broken = app.layout("id:diff-broken");
  expect(valid).not.toBeNull();
  expect(bounded).not.toBeNull();
  expect(broken).not.toBeNull();
  if (valid) {
    expect(valid.height).toBeGreaterThan(0);
    expect(valid.height).toBeLessThanOrEqual(300);
  }
  if (bounded) {
    expect(bounded.height).toBeGreaterThan(0);
    expect(bounded.height).toBeLessThanOrEqual(160);
  }
  if (broken) {
    expect(broken.height).toBeGreaterThan(0);
  }

  expect(app.texts().some((value) => value.includes("let retries = 3"))).toBe(
    true,
  );
  expect(
    app.texts().some((value) => value.includes("DIFF UNAVAILABLE")),
  ).toBe(true);
  expect(
    app
      .texts()
      .some((value) =>
        value.includes(
          "Could not parse this unified diff: line 6",
        ),
      ),
  ).toBe(true);
  expect(
    app
      .texts()
      .some(
        (value) => value.includes("PARSE / line 6") && value.includes("ends early"),
      ),
  ).toBe(true);
}, 60000);

test("message scroller pauses on upward scroll and resumes with the jump control", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "message scroller", "Build chat");

  expect(app.shows("FOLLOW / ON")).toBe(true);
  await app.scroll("Build chat", -260);
  await app.waitFor("FOLLOW / PAUSED");
  expect(app.shows("Return to latest")).toBe(true);
  await app.press("Return to latest");
  await app.waitFor("FOLLOW / ON");

  await app.scroll("Build chat", -260);
  await app.waitFor("FOLLOW / PAUSED");
  await app.press("Jump via ref");
  await app.waitFor("FOLLOW / ON");
}, 60000);

test("tool call loads more output, expands it and opens the file", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "tool call", "Running command");

  expect(app.shows("1.2s")).toBe(true);
  expect(app.texts().some((value) => value.includes("RUNNING"))).toBe(true);
  const readout = app.layout("text:1.5 KB / 4.0 KB");
  const meter = app.layout("role:progressbar[Output loaded 1.5 KB of 4.0 KB, 38%]");
  expect(readout).not.toBeNull();
  expect(meter).not.toBeNull();
  if (readout && meter) {
    expect(readout.x + readout.width).toBeLessThanOrEqual(meter.x + 1);
    expect(
      Math.abs(readout.y + readout.height / 2 - (meter.y + meter.height / 2)),
    ).toBeLessThan(12);
    expect(meter.height).toBeLessThan(24);
  }
  await app.press("Load more output");
  await app.waitFor("4.0 KB / 4.0 KB");
  expect(
    app.accessibility("role:progressbar[Output loaded 4.0 KB of 4.0 KB, 100%]"),
  ).not.toBeNull();
  await app.press("Show full output");
  await app.waitFor("Collapse output");
  expect(app.texts().some((value) => value.includes("PASS  examples::gallery"))).toBe(true);
  await app.press("Open output file");
  await app.waitFor("OPENED / target/test-output.log");

  await app.press("Show all 10 files");
  await app.waitFor("Show fewer files");
}, 60000);

test("selectable item cards, Truncate buttons and scrollable dialog bodies stay usable", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "item", "Selectable cards");
  await app.press("Remote sandbox connection");
  await app.waitFor("SELECTED / remote");

  await openComponent(app, "button", "Truncating labels");
  const truncated = app.layout("text:Connect to production workspace");
  if (truncated) {
    expect(truncated.width).toBeLessThanOrEqual(200);
  }

  await openComponent(app, "dialog", "Scrollable body");
  await app.press("Open long dialog");
  await app.waitFor("Runner configuration");
  expect(app.shows("Save runner")).toBe(true);
  await app.keyboard.press("escape");
}, 60000);

test("dialog body has a natural bounded height without app classes on desktop", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "dialog", "Scrollable body");
  await app.press("Open long dialog");
  await app.waitFor("Runner configuration");

  const header = app.layout("text:Runner configuration");
  const body = app.layout("label:Runner settings");
  const footer = app.layout("text:Save runner");
  const firstField = app.layout("label:Concurrency");

  expect(header).not.toBeNull();
  expect(body).not.toBeNull();
  expect(footer).not.toBeNull();
  expect(firstField).not.toBeNull();
  if (body) {
    expect(body.height).toBeGreaterThan(0);
    expect(body.height).toBeLessThanOrEqual(160);
    expect(body.hidden).toBe(false);
    expect(body.clipped).toBe(false);
  }
  if (header) {
    expect(header.hidden).toBe(false);
    expect(header.clipped).toBe(false);
  }
  if (footer) {
    expect(footer.hidden).toBe(false);
    expect(footer.clipped).toBe(false);
  }

  await app.scroll("label:Runner settings", 80);
  const scrolledField = app.layout("label:Concurrency");
  const footerAfterScroll = app.layout("text:Save runner");
  expect(scrolledField).not.toBeNull();
  if (firstField && scrolledField) {
    expect(scrolledField.y).toBeLessThan(firstField.y);
  }
  expect(footerAfterScroll?.hidden ?? true).toBe(false);
  await app.keyboard.press("escape");
}, 60000);

test("spinner can announce a spoken-only label without drawing it", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);
  await openComponent(app, "spinner", "Spoken label");

  expect(app.shows("syncing")).toBe(true);
  expect(app.accessibility("role:progressbar[syncing]")?.label).toBe("syncing");

  const spoken = app.accessibility(
    "role:progressbar[Background sync in progress]",
  );
  expect(spoken).not.toBeNull();
  expect(spoken?.label).toBe("Background sync in progress");
  expect(
    app.texts().some((text) => text.includes("Background sync in progress")),
  ).toBe(false);
}, 60000);

test("code indentation, alert actions and stretched rules render in the showcase", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "code text", "Preserved indentation");
  expect(app.texts().some((value) => value.includes("\n    let delta"))).toBe(true);

  await openComponent(app, "alert", "Structured actions");
  await app.press("Reconnect provider");
  await app.waitFor("Credential flow opened.");

  await openComponent(app, "ascii rule", "Labeled / unlabeled");
  expect(app.texts().some((value) => value.includes("─".repeat(20)))).toBe(true);
}, 60000);

test("terminal: coding-agent components keep their Cell layout and interactions", async () => {
  const app = await open("../App.tsx", { width: 1280, height: 800 });
  if (!app.shows("id:terminal-root")) return;

  await app.waitFor("Native UI components for Rust and TSX.");
  await app.press("Components >> nth=0");
  await app.waitFor("TUI component previews");

  await app.press("Composer >> nth=0");
  await app.waitFor("Prompt composer");
  expect(app.texts().some((value) => value.includes("CMD+N NEW"))).toBe(true);
  await app.clear("Agent prompt");
  await app.type("Agent prompt", "Run terminal tests");
  await app.press("Retry");
  await app.waitFor("RETRY / ready");
  await app.press("Focus prompt");
  await app.keyboard.press("enter");
  await app.waitFor("SUBMITTED / 18 chars");
  await app.press("Stop");
  await app.waitFor("STOPPED / draft kept");

  await app.press("Code Text >> nth=0");
  await app.waitFor("Preserved indentation");
  let rows = await tuiRows(app);
  const fnRow = rows.find((row) => row.includes("fn compare"));
  const deltaRow = rows.find((row) => row.includes("let delta"));
  expect(fnRow).toBeDefined();
  expect(deltaRow).toBeDefined();
  if (fnRow && deltaRow) {
    expect(deltaRow.indexOf("let delta")).toBeGreaterThanOrEqual(
      fnRow.indexOf("fn compare") + 4,
    );
  }

  await app.press("Tool Call >> nth=0");
  await app.waitFor("Running command");
  rows = await tuiRows(app);
  expect(rows.join("\n")).toContain("RUNNING");
  expect(app.texts().some((value) => value.includes("CANCELLED"))).toBe(true);
  const statusRows = rows.filter((row) => row.includes("1.5 KB / 4.0 KB"));
  expect(statusRows).toHaveLength(1);
  expect(statusRows[0]).toContain("38%");
  expect(statusRows[0]).toMatch(/\[[#.]{8}\]/);
  expect(
    rows.filter((row) => row.includes("38%")),
  ).toHaveLength(1);
  expect(
    app.accessibility("role:progressbar[Output loaded 1.5 KB of 4.0 KB, 38%]"),
  ).not.toBeNull();
  await app.press("Load more output");
  await app.waitFor("4.0 KB / 4.0 KB");
  rows = await tuiRows(app);
  const loadedRows = rows.filter((row) => row.includes("4.0 KB / 4.0 KB"));
  expect(loadedRows).toHaveLength(1);
  expect(loadedRows[0]).toContain("100%");
  expect(
    app.accessibility("role:progressbar[Output loaded 4.0 KB of 4.0 KB, 100%]"),
  ).not.toBeNull();
  await app.press("Show full output");
  await app.waitFor("Collapse output");
  expect(app.texts().some((value) => value.includes("OK / 40 passed"))).toBe(true);
  await app.press("Open output file");
  await app.waitFor("OPENED / target/test-output.log");

  await app.press("Badge >> nth=0");
  await app.waitFor("With state dots");
  rows = await tuiRows(app);
  expect(rows.join("\n")).toContain("■ Live");
}, 600000);

test("terminal: composer cancelling, fieldTestID and DiffView bounds work in Cells", async () => {
  const app = await open("../App.tsx", { width: 1280, height: 800 });
  if (!app.shows("id:terminal-root")) return;

  await app.waitFor("Native UI components for Rust and TSX.");
  await app.press("Components >> nth=0");
  await app.waitFor("TUI component previews");

  await app.press("Composer >> nth=0");
  await app.waitFor("Prompt composer");
  await app.clear("id:agent-prompt");
  await app.type("id:agent-prompt", "Cancel terminal run");
  await app.keyboard.press("enter");
  await app.waitFor("SUBMITTED / 19 chars");
  await app.press("Request cancel");
  await app.waitFor("CANCELLING / stop locked");
  expect(
    app
      .texts()
      .some((value) => value.includes("Cancelling. Stop is unavailable.")),
  ).toBe(true);
  expect(app.accessibility("role:button[Stop]")?.disabled).toBe(true);

  await app.type("id:agent-prompt", " now");
  expect(app.value("id:agent-prompt")).toContain("Cancel terminal run now");
  await app.press("Finish cancel");
  await app.waitFor("CANCELLED / draft kept");

  await app.press("Diff View >> nth=0");
  await app.waitFor("Document / diff");
  expect(
    app.texts().some((value) => value.includes("DIFF UNAVAILABLE")),
  ).toBe(true);
  expect(
    app
      .texts()
      .some((value) =>
        value.includes("Could not parse this unified diff: line 6"),
      ),
  ).toBe(true);

  const bounded = app.layout("id:diff-bounded");
  expect(bounded).not.toBeNull();
  if (bounded) {
    expect(bounded.height).toBeGreaterThan(0);
    expect(bounded.height).toBeLessThanOrEqual(160);
  }
}, 600000);
