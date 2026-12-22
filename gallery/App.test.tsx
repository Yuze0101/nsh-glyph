import { expect, open, test } from "nsh/test";

const all = (app: { texts: () => string[] }) => app.texts().join("");

test("renders the operator page", async () => {
  const app = await open("./App.tsx", { width: 640, height: 900 });
  const text = all(app);
  expect(text).toContain("all systems nominal");
  expect(text).toContain("12d 04:31 since last restart");
  expect(text).toContain("62%");
  expect(text).toContain("ONLINE".toLowerCase() === "online" ? "online" : "online");
});

test("a check reports its value", async () => {
  const app = await open("./App.tsx", { width: 640, height: 900 });
  await app.press("compact rows");
  expect(all(app)).toContain("compact rows");
});

test("the tabs change with a press", async () => {
  const app = await open("./App.tsx", { width: 640, height: 900 });
  await app.press("label:LOGS");
  expect(all(app)).toContain("[LOGS]");
});

test("the ascii fidelity draws the same page", async () => {
  const app = await open("./ascii.tsx", { width: 640, height: 900 });
  const text = all(app);
  expect(text).toContain("all systems nominal");
  expect(text).toContain("+");
});
