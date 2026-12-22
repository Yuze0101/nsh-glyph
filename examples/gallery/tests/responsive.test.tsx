import { expect, open, test } from "nsh/test";

test("mobile navigation opens and reaches the component index", async () => {
  const app = await open("../App.tsx");
  await app.setViewport(390, 844);
  await app.press("Menu");
  await app.waitFor("Home");
  await app.press("All components >> nth=0");
  expect(app.texts()).toContain(
    "165 Rust-first components across 13 families. Select any component to inspect its live demo and API.",
  );
});
