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

test("reference chips, attachments and queued follow-ups respond to removal and take-back", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "ref chip", "Reference chips");
  expect(app.texts().some((value) => value.includes("src/auth.ts"))).toBe(true);
  expect(app.shows("#20-45")).toBe(true);
  await app.press("Remove reference @src/auth.ts#20-45");
  await app.waitFor("REMOVED / plain @src/auth.ts#20-45 kept");
  expect(app.accessibility("role:button[Remove reference @src/auth.ts#20-45]")).toBeNull();
  expect(app.texts().some((value) => value.includes("src/auth.ts"))).toBe(true);
  await app.press("Restore chip");
  await app.press("Open file reference @src/auth.ts#20-45");
  await app.waitFor("OPEN / src/auth.ts#20-45");

  await openComponent(app, "attachment strip", "Staged attachments");
  expect(app.texts().some((value) => value.includes("3/8"))).toBe(true);
  await app.press("Inspect optimization for screenshot.png");
  await app.waitFor("INSPECT / a1");
  expect(app.texts().some((value) => value.includes("optimized"))).toBe(true);
  await app.press("Remove manual.pdf");
  await app.waitFor("REMOVED / a3");
  expect(app.texts().some((value) => value.includes("manual.pdf"))).toBe(false);
  await app.press("Add attachment >> nth=0");
  await app.waitFor("ADDED / capture-4.png");
  expect(app.texts().some((value) => value.includes("capture-4.png"))).toBe(true);

  await openComponent(app, "queue list", "Queued follow-ups");
  expect(app.shows("Also update the changelog")).toBe(true);
  expect(app.shows("Open a draft PR when green")).toBe(true);
  expect(app.shows("● Inserted in this turn")).toBe(true);
  expect(app.shows("[EDIT]")).toBe(true);
  await app.press("Collapse · show 2");
  await app.waitFor("1 more · expand");
  expect(app.shows("Open a draft PR when green")).toBe(false);
  await app.press("1 more · expand");
  await app.waitFor("Collapse · show 2");
  expect(app.shows("Open a draft PR when green")).toBe(true);
  await app.press("↑ Take back queued message 1 >> nth=0");
  await app.waitFor("TAKE BACK / Also update the changelog");
  expect(app.shows("Collapse · show 2")).toBe(false);
  await app.press("× Delete queued message 2");
  await app.waitFor("REMOVED / q3");
}, 60000);

test("checklist, decision card and question form complete task and approval flows", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "checklist", "Task list");
  expect(app.shows("1/4")).toBe(true);
  expect(app.shows("blocked · needs terminal host")).toBe(true);
  await app.press("Patch the composer guard, in progress");
  await app.waitFor("CHECKLIST / 2 of 4 done");
  expect(app.shows("2/4")).toBe(true);
  await app.press("Run the gallery suite, pending");
  await app.waitFor("CHECKLIST / 3 of 4 done");
  await app.press("Expand checklist");
  await app.waitFor("Collapse checklist");
  expect(app.shows("Tag the release, pending")).toBe(true);
  await app.press("Show all 4 · 2 hidden");
  await app.waitFor("Show fewer");
  expect(app.shows("Summarize for review, pending")).toBe(true);

  await openComponent(app, "decision card", "Command approval");
  expect(app.shows("! Irreversible")).toBe(true);
  expect(app.texts().some((value) => value.includes("cargo clean"))).toBe(true);
  await app.press("Deny >> nth=0");
  await app.waitFor("DECIDED / deny");
  expect(app.shows("[OK] Deny")).toBe(true);
  await app.press("Reset decision");
  await app.waitFor("DECISION / awaiting");
  await app.type("Decision note >> nth=0", "Keep the target directory");
  await app.press("Allow once >> nth=0");
  await app.waitFor("DECIDED / allow-once · Keep the target directory");
  expect(app.shows("[OK] Allow once")).toBe(true);
  await app.press("Expire");
  await app.waitFor("EXPIRED / decision window closed");

  await openComponent(app, "question form", "Agent questions");
  expect(app.shows("Question 1/3")).toBe(true);
  expect(app.shows("Which local store should the review panel use?")).toBe(true);
  await app.press("SQLite >> nth=0");
  await app.waitFor("CHANGED / 1 question touched");
  await app.press("Next question");
  expect(app.shows("Which checks should block a merge?")).toBe(true);
  await app.press("Clippy");
  await app.waitFor("Next (1)");
  await app.press("Next (1)");
  expect(app.shows("Anything else the agent should know?")).toBe(true);
  await app.type("Anything else the agent should know?", "Keep the diff tight");
  await app.press("Submit answers >> nth=0");
  await app.waitFor(
    "SUBMITTED / store=sqlite checks=lint notes=Keep the diff tight",
  );
  expect(app.shows("[!] Choose one option to continue.")).toBe(true);
  expect(app.texts().some((value) => value.includes("Unit tests, Clippy"))).toBe(true);
}, 60000);

test("decision card wraps options and keeps its note and hints inside a 280px column", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 1400);
  await openComponent(app, "decision card", "Command approval");

  const box = app.layout("id:decision-card-narrow");
  expect(box).not.toBeNull();
  if (!box) return;

  const options = [
    app.layout("role:button[Allow once] >> nth=1"),
    app.layout("role:button[Allow for session] >> nth=1"),
    app.layout("role:button[Always allow] >> nth=0"),
    app.layout("role:button[Deny] >> nth=1"),
  ];
  const labels = [
    app.layout("text:Allow once >> nth=1"),
    app.layout("text:Allow for session >> nth=1"),
    app.layout("text:Always allow >> nth=0"),
    app.layout("text:Deny >> nth=1"),
  ];
  for (const option of options) {
    expect(option).not.toBeNull();
    if (!option) continue;
    expect(option.clipped).toBe(false);
    expect(option.x).toBeGreaterThanOrEqual(box.x - 0.5);
    expect(option.x + option.width).toBeLessThanOrEqual(box.x + box.width + 0.5);
  }
  for (let index = 0; index < labels.length; index += 1) {
    const label = labels[index];
    const option = options[index];
    expect(label).not.toBeNull();
    if (!label || !option) continue;
    expect(label.clipped).toBe(false);
    expect(label.x).toBeGreaterThanOrEqual(option.x - 0.5);
    expect(label.x + label.width).toBeLessThanOrEqual(option.x + option.width + 0.5);
  }
  const rows = new Set(
    options
      .filter((option) => option !== null)
      .map((option) => Math.round(option!.y)),
  );
  expect(rows.size).toBeGreaterThan(1);

  const note = app.layout("label:Decision note >> nth=1");
  expect(note).not.toBeNull();
  if (note) {
    expect(note.clipped).toBe(false);
    expect(note.x).toBeGreaterThanOrEqual(box.x - 0.5);
    expect(note.x + note.width).toBeLessThanOrEqual(box.x + box.width + 0.5);
    expect(note.width).toBeGreaterThanOrEqual(box.width - 40);
  }
  const esc = app.layout("text:Esc >> nth=1");
  expect(esc).not.toBeNull();
  if (esc) {
    expect(esc.clipped).toBe(false);
    expect(esc.x).toBeGreaterThanOrEqual(box.x - 0.5);
    expect(esc.x + esc.width).toBeLessThanOrEqual(box.x + box.width + 0.5);
  }
}, 60000);

test("elapsed timer, shimmer, notices and error states report their transitions", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "elapsed timer", "Elapsed readouts");
  expect(app.texts().some((value) => value.includes("7.4s"))).toBe(true);
  expect(app.texts().some((value) => value.includes("1m 04s"))).toBe(true);
  expect(app.texts().some((value) => value.includes("1h 02m"))).toBe(true);
  expect(app.texts().some((value) => value.includes("1m 15s"))).toBe(true);
  expect(app.shows("Expires in")).toBe(true);
  expect(app.accessibility("role:timer[Expires in: 1 minute 15 seconds]")).not.toBeNull();
  expect(app.accessibility("role:timer[Expires in: 12 seconds]")).not.toBeNull();
  expect(app.accessibility("role:timer[Expires in: 0 seconds]")).not.toBeNull();
  await app.press("Pause timer");
  await app.waitFor("PAUSED / focus lost");
  await app.press("Resume timer");
  await app.waitFor("RUNNING / injectable clock frozen");

  await openComponent(app, "shimmer label", "Activity labels");
  expect(app.shows("Compacting")).toBe(true);
  expect(app.shows("3/7")).toBe(true);
  expect(app.shows("Patch applied")).toBe(true);
  expect(app.shows("Build failed")).toBe(true);
  expect(app.shows("Cancelled")).toBe(true);
  await app.press("Slow frames");
  await app.waitFor("FRAME / slowed");
  expect(app.shows("Normal frames")).toBe(true);
  await app.press("Normal frames");
  await app.waitFor("FRAME / 90ms");

  await openComponent(app, "notice banner", "Notice tones");
  expect(app.shows("[i]")).toBe(true);
  expect(app.shows("[OK]")).toBe(true);
  expect(app.shows("[~]")).toBe(true);
  expect(app.shows("[!]")).toBe(true);
  expect(app.shows("Retry now")).toBe(true);
  await app.press("Open files");
  await app.waitFor("ACTION / open");
  await app.press("▸ Details >> nth=0");
  await app.waitFor("DETAILS / open");
  expect(
    app.texts().some((value) => value.includes("crates/ui/src/lib.rs")),
  ).toBe(true);
  await app.press("Continue");
  await app.waitFor("ACTION / continue");
  await app.press("Dismiss notice");
  await app.waitFor("DISMISSED / banner removed");

  await openComponent(app, "error state", "Error recovery");
  expect(app.shows("[ERR] 429 · RATE LIMIT")).toBe(true);
  await app.press("▸ Show details >> nth=0");
  await app.waitFor("DETAILS / open");
  expect(app.texts().some((value) => value.includes("retry-after: 12"))).toBe(true);
  await app.press("Copy details");
  await app.waitFor("COPY / sanitized details");
  expect(app.shows("Receipt · copied sanitized")).toBe(true);
  await app.press("Retry request");
  await app.waitFor("RETRY / requested once");
  expect(app.shows("Retrying…")).toBe(true);
  expect(app.accessibility("role:button[Retry request]")?.disabled).toBe(true);
  await app.press("Reset error");
  await app.waitFor("ERROR / idle");
  await app.wait(400);
  expect(app.shows("Retrying…")).toBe(false);
  await app.press("Switch model");
  await app.waitFor("SWITCH / model picker");
  await app.press("Edit prompt");
  await app.waitFor("EDIT / last prompt");
  expect(
    app.texts().some((value) =>
      value.includes("Connection restored. The current turn continues."),
    ),
  ).toBe(true);
}, 60000);

test("reconnect bar, secret field, list picker and review file list stay usable", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "reconnect bar", "Connection status");
  expect(app.shows("Reconnecting 2/5")).toBe(true);
  expect(
    app.texts().some((value) => value.includes("current turn continues")),
  ).toBe(true);
  await app.press("Disconnect");
  await app.waitFor("DISCONNECTED / waiting");
  await app.press("Simulate reconnect");
  await app.waitFor("RECONNECTING / attempt 2 of 5");
  await app.press("Recover");
  await app.waitFor("RECOVERED / current turn continues");
  expect(app.shows("[OK] Recovered")).toBe(true);
  expect(app.shows("Reconnect stopped")).toBe(true);

  await openComponent(app, "secret field", "Masked secrets");
  await app.type("LIVE KEY secret", "sk-demo-secret-1234");
  await app.waitFor("SECRET / changed · 19 chars");
  expect(app.texts().some((value) => value.includes("sk-demo-secret-1234"))).toBe(false);
  await app.press("Reveal live key");
  expect(app.value("LIVE KEY secret")).toBe("sk-demo-secret-1234");
  await app.press("Mask live key");
  await app.press("Validate");
  await app.waitFor("SECRET / validating");
  expect(app.texts().some((value) => value.includes("Validating credential"))).toBe(true);
  await app.press("Mark valid");
  await app.waitFor("SECRET / valid");
  expect(app.texts().some((value) => value.includes("Verified"))).toBe(true);
  await app.press("Mark invalid");
  await app.waitFor("SECRET / invalid");
  expect(
    app.texts().some((value) => value.includes("401 Unauthorized · key was rejected")),
  ).toBe(true);
  expect(
    app.texts().some((value) => value.includes("OPENAI_API_KEY")),
  ).toBe(true);

  await openComponent(app, "list picker", "Model list");
  expect(app.shows("gpt-6.2-sol")).toBe(true);
  expect(app.shows("not connected")).toBe(true);
  await app.type("Search models...", "opus");
  expect(app.shows("gpt-6.2-sol")).toBe(false);
  expect(app.shows("claude-opus-5-5")).toBe(true);
  await app.press("claude-opus-5-5");
  await app.waitFor("PICKER / selected claude-opus-5-5");
  await app.press("Add claude-opus-5-5 to favorites");
  await app.waitFor("FAVORITE / claude-opus-5-5 on");
  expect(app.accessibility("role:button[Remove claude-opus-5-5 from favorites]")).not.toBeNull();
  await app.press("Clear search >> nth=0");
  await app.waitFor("gpt-6.2-sol");
  await app.type("Search models...", "mini");
  await app.keyboard.press("escape");
  await app.waitFor("PICKER / cancelled");

  await openComponent(app, "review file list", "Changed files");
  expect(app.shows("3 files · 1 reviewed")).toBe(true);
  await app.press("Open tests/agent_p0.test.tsx");
  await app.waitFor("SELECT / f2");
  await app.press("Mark tests/agent_p0.test.tsx reviewed");
  await app.waitFor("REVIEWED / on · 2 of 3");
  expect(app.shows("3 files · 2 reviewed")).toBe(true);
  await app.press("Filter Modified >> nth=0");
  await app.waitFor("FILTER / modified");
  expect(app.texts().some((value) => value.includes("legacy_panel.rs"))).toBe(false);
  await app.press("Filter All >> nth=0");
  await app.waitFor("FILTER / all");
  expect(app.texts().some((value) => value.includes("legacy_panel.rs"))).toBe(true);
  await app.press("Sort by most recent >> nth=0");
  await app.waitFor("SORT / recent first");
  await app.press("Add file");
  await app.waitFor("ADDED / src/ui/agent/new_4.rs");
  expect(app.shows("4 files · 2 reviewed")).toBe(true);
  expect(app.shows("[OK] 2 files · all reviewed")).toBe(true);
  expect(app.shows("Scanning changes")).toBe(true);
  expect(app.shows("No changes in this session")).toBe(true);
}, 60000);

test("composer slots, command trigger and tool call header expose their states", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "composer", "Prompt composer");
  expect(app.shows("and update the regression test")).toBe(true);
  expect(app.shows("gpt-6.2-sol")).toBe(true);
  expect(app.shows("○ Also update the changelog · ↑ Take back")).toBe(true);
  await app.press("Mode shell");
  await app.waitFor("! SHELL");
  expect(app.shows("MODE / shell")).toBe(true);
  await app.type("Slot composer", "ls");
  await app.keyboard.press("enter");
  await app.waitFor("SHELL / SUBMITTED / 2 chars");
  await app.press("Mode waiting");
  await app.waitFor("[~] WAITING");
  await app.type("Slot composer", " next");
  await app.keyboard.press("enter");
  expect(app.shows("MODE / waiting")).toBe(true);
  expect(app.shows("WAITING / SUBMITTED")).toBe(false);
  await app.press("Mode invalid");
  await app.waitFor("[!] INVALID");
  await app.press("Mode normal");
  await app.clear("Slot composer");
  await app.keyboard.press("tab");
  expect(app.value("Slot composer")).toBe("and update the regression test");
  await app.clear("Slot composer");
  await app.type("Slot composer", "run checks");
  await app.keyboard.press("enter");
  await app.waitFor("NORMAL / SUBMITTED / 10 chars");
  await app.keyboard.press("up");
  expect(app.value("Slot composer")).toBe("summarize the diff");

  await openComponent(app, "command", "Command palette");
  expect(app.shows("/")).toBe(true);
  expect(app.shows("Commands")).toBe(true);
  expect(app.shows(":: Recent")).toBe(true);
  expect(app.shows("[project]")).toBe(true);
  expect(app.shows("Select")).toBe(true);
  await app.type("Slash command palette", "zzzz");
  await app.waitFor("No matching command");
  expect(app.shows("try /review or /compact")).toBe(true);
  await app.clear("Slash command palette");
  await app.type("Slash command palette", "rev");
  await app.keyboard.press("enter");
  await app.waitFor("COMMAND / review");

  await openComponent(app, "tool call", "Running command");
  expect(app.shows("[BG]")).toBe(true);
  expect(app.texts().some((value) => value.includes("line 06"))).toBe(true);
  expect(app.texts().some((value) => value.includes("4 earlier lines"))).toBe(true);
  expect(app.texts().some((value) => value.includes("12 more lines not loaded"))).toBe(true);
  await app.press("Re-run command");
  await app.waitFor("RERUN / requested");
  expect(app.shows("Collapse error output")).toBe(true);
  expect(
    app.texts().some((value) => value.includes("expected `&str`, found `String`")),
  ).toBe(true);
  await app.press("Collapse error output");
}, 60000);

test("diff review toolbar, tree file mode, resizable rail and segmented toggles interact", async () => {
  const app = await open("../App.tsx", { platform: "macos" });
  await app.setViewport(1440, 900);

  await openComponent(app, "diff view", "Document / diff");
  await app.waitFor("Review the hunk before committing.");
  expect(app.shows("Uncommitted")).toBe(true);
  expect(app.shows("Accept hunk")).toBe(true);
  await app.press("Last turn");
  await app.waitFor("SCOPE / Last turn");
  await app.press("Mark b/src/release.rs reviewed");
  await app.waitFor("REVIEWED / b/src/release.rs on");
  expect(app.shows("1/1 reviewed")).toBe(true);
  await app.press("Accept hunk");
  await app.waitFor("ACCEPT / b/src/release.rs #0");
  await app.press("Reject hunk");
  await app.waitFor("REJECT / b/src/release.rs #0");

  await openComponent(app, "tree", "Project files");
  await app.waitFor("File review mode");
  await app.press("queue");
  await app.waitFor("LOAD CHILDREN / src/queue");
  expect(app.shows("[!] permission denied")).toBe(true);
  expect(app.shows("FILTER / modified only")).toBe(true);
  expect(app.shows("SEARCH / composer")).toBe(true);
  expect(app.texts().some((value) => value.includes("composer.rs"))).toBe(true);
  expect(app.shows("[✓]")).toBe(true);

  await openComponent(app, "resizable", "Nested split");
  await app.waitFor("Step / reset / collapse");
  await app.press("Collapse Files");
  await app.waitFor("Expand Files");
  expect(app.shows("> collapse rail / drag / keyboard")).toBe(false);
  await app.press("Expand Files");
  await app.waitFor("Collapse Files");
  expect(app.shows("> collapse rail / drag / keyboard")).toBe(true);

  await app.scroll("Live handle readout", 900);
  await app.waitFor("label:Resize live panels");
  await app.dragAndHold("label:Resize live panels", { x: 80 });
  await app.waitFor("⟨ 280px ⟩");
  await app.drop();
  await app.dragAndHold("label:Resize custom handle", { x: 80 });
  await app.waitFor("⟨ 200px ⟩");
  await app.drop();

  await openComponent(app, "toggle group", "Multiple selection");
  await app.waitFor("Segmented single mode");
  expect(app.shows("MODE / plan")).toBe(true);
  await app.press("Act");
  await app.waitFor("MODE / act");
  expect(app.shows("Not enabled for this workspace")).toBe(true);
  expect(app.accessibility("role:button[Goal]")?.disabled).toBe(true);
  await app.keyboard.press("right");
  await app.waitFor("MODE / plan");
}, 60000);
