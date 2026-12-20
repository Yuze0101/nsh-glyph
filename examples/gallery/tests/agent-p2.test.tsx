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

test("P2 history search, checks and browser bar respond to host callbacks", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);

  await openComponent(app, "history search popover", "Composer history search");
  await app.type("History search query", "cargo");
  await app.keyboard.press("enter");
  await app.waitFor('FILL / "cargo test --all-targets" · not sent');
  await app.press("Search 'cargo'");
  await app.waitFor('OPEN / nsh-glyph · query "cargo"');
  await app.keyboard.press("escape");
  await app.waitFor('ESC / restored "cargo test --all-targets"');
  await app.press("No matches ('zzzz')");
  await app.waitFor("No matching history");
  await app.waitFor("0/0");

  await openComponent(app, "checks list", "Checks");
  await app.press("Rerun test >> nth=0");
  await app.waitFor("RERUN / test · waiting");
  await app.waitFor("RERUN / test passed in 1.4s", { timeout: 5000 });
  await app.press("Open log for test >> nth=0");
  await app.waitFor("OPEN LOG / test · host opens the full output");

  await openComponent(app, "browser bar", "Preview browser bar");
  await app.press("Refresh preview >> nth=0");
  await app.waitFor("REFRESH / http://localhost:4173/ reloaded", { timeout: 5000 });
  await app.press("Mobile >> nth=0");
  await app.waitFor("WIDTH / Mobile 390");
  await app.press("Open address in external browser >> nth=0");
  await app.waitFor("EXTERNAL / http://localhost:4173/");
  await app.clear("Preview address >> nth=0");
  await app.type("Preview address >> nth=0", "not a url");
  await app.waitFor("URL / not a url");
  expect(app.shows("[!] Address is invalid or empty")).toBe(true);
}, 90000);

test("P2 shortcut recorder, density switch and file tab strip stay bounded", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);

  await openComponent(app, "shortcut recorder", "Keybinding recorder");
  await app.press("Linux");
  await app.press("Record shortcut for Focus prompt >> nth=0");
  await app.keyboard.press("mod+shift+p");
  await app.waitFor('CONFLICT / Mod+Shift+P is used by "Open settings" · host decides');
  expect(app.shows('[!] Mod+Shift+P conflicts with "Open settings"')).toBe(true);
  await app.press("Replace");
  await app.waitFor("REPLACE / Mod+Shift+P moved to focus");
  await app.press("Record shortcut for Search history >> nth=0");
  await app.keyboard.press("mod+alt+h");
  await app.waitFor("CAPTURE / history → Mod+Alt+H");
  await app.press("Record shortcut for Open command palette >> nth=0");
  await app.keyboard.press("escape");
  await app.waitFor("CANCEL / palette · no dirty value");

  await openComponent(app, "density switch", "Density and font size");
  await app.press("Increase font size >> nth=0");
  await app.waitFor("FONT / 15px");
  await app.press("Decrease font size >> nth=0");
  await app.waitFor("FONT / 14px");
  await app.press("Compact >> nth=0");
  await app.waitFor("DENSITY / compact");
  await app.press("Reset density and font size >> nth=0");
  await app.waitFor("RESET / cozy · 14px");

  await openComponent(app, "tabs", "File tab strip");
  await app.press("Close tabs.rs");
  await app.waitFor("CLOSE / tabs.rs tab only · file untouched · 7 open");
  await app.press("Fill to 12");
  await app.waitFor("FILL / +5 tabs · 12/12 open · + disabled");
  expect(app.shows("[i] Max 12 tabs")).toBe(true);
  await app.press("Reopen closed");
  await app.waitFor("[!] Max 12 tabs · close one before reopening");
  await app.press("Single tab");
  await app.waitFor("SINGLE / 1 open tab · no overflow");
}, 90000);

test("P2 voice button and annotated screenshot complete local flows", async () => {
  const app = await open("../App.tsx", { platform: "linux" });
  await app.setViewport(1440, 1000);

  await openComponent(app, "voice button", "Local voice state machine");
  await app.press("role:group[Voice input state machine] >> Start voice input");
  await app.waitFor("START / recording · host would open the microphone");
  await app.press("role:group[Voice input state machine] >> Cancel recording");
  await app.waitFor("CANCEL / no residue");
  await app.press("role:group[Voice input state machine] >> Start voice input");
  await app.press("role:group[Voice input state machine] >> Stop recording");
  await app.waitFor("STOP / transcribing…");
  await app.waitFor("TRANSCRIPT / filled into composer, not sent", { timeout: 6000 });

  await openComponent(app, "annotated screenshot", "Annotated screenshot");
  await app.press("Insert screenshot and annotations into the input >> nth=0");
  await app.waitFor("INSERT / 2 annotations · image + list passed to composer");
  await app.waitFor("[OK] Inserted into input");
  await app.press("Add annotation >> nth=0");
  await app.waitFor("[~] Click image to place annotation");
  await app.press("Place annotation on image");
  await app.waitFor("ANNOTATIONS / 3 items");
  await app.press("Delete annotation 3 >> nth=0");
  await app.waitFor("ANNOTATIONS / 2 items");
}, 90000);
