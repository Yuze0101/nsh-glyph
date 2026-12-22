import { expect } from "nsh/test";
import { open, test } from "nsh/test";

test("the outline opens a folder", async () => {
  const app = await open("./outline.tsx", { width: 520, height: 400 });
  expect(app.texts().join("")).toContain("src");
  await app.press("label:src");
  expect(app.texts().join("")).toContain("main.ts");
});
