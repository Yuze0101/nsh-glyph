import { expect, test } from "nsh/test";

import { headerText, pad, truncate, width } from "../src/lib/text";

test("a cell counts wide characters twice", () => {
  expect(width("abc")).toBe(3);
  expect(width("中文")).toBe(4);
  expect(width("a中b")).toBe(4);
  expect(width("")).toBe(0);
});

test("truncate cuts on a cell boundary and keeps the ellipsis in the budget", () => {
  expect(truncate("abcdef", 4)).toBe("abc…");
  expect(truncate("abc", 4)).toBe("abc");
  expect(truncate("中文字", 5)).toBe("中文…");
  expect(truncate("abcdef", 1)).toBe("…");
  expect(truncate("abcdef", 0)).toBe("");
});

test("pad puts numbers at the end and names at the start", () => {
  expect(pad("abc", 5)).toBe("abc  ");
  expect(pad("12", 5, "end")).toBe("   12");
  expect(pad("abcdef", 3)).toBe("ab…");
});

test("a header lines up with its cells", () => {
  const columns = [
    { title: "NAME", width: 6 },
    { title: "N", width: 4, align: "end" as const },
  ];
  expect(headerText(columns)).toBe("NAME       N");
});
