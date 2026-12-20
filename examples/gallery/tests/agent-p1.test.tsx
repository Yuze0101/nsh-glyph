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

test("P1 settings, themes, hints and inserted corrections respond", async () => {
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
