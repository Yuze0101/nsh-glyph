import { expect, test } from "nsh/test";
import { apiByComponent } from "../src/api";
import {
  catalog,
  catalogPages,
  componentCount,
  componentGroups,
  familyMembers,
  referenceFamilyOrder,
  referencePageOrder,
  shownPages,
  variantCount,
} from "../src/catalog";
import { hasUsage } from "../src/usage";

test("every catalog entry has explicit usage and API metadata", () => {
  for (const item of catalog) {
    expect(hasUsage(item.name)).toBe(true);
    expect(apiByComponent[item.name]).toBeDefined();
  }
});

test("the planned catalog is complete with no partial entries", () => {
  expect(catalog.length).toBe(164);
  expect(componentCount).toBe(164);
  expect(componentCount).toBe(catalog.length);
  expect(catalogPages.length).toBe(131);
  expect(variantCount).toBe(141);
  expect(catalog.filter((item) => item.partial)).toHaveLength(0);
});

test("every catalog entry has a unique route and a live demo branch", () => {
  const ids = catalog.map((item) => item.id);
  expect(new Set(ids).size).toBe(ids.length);
  expect(new Set(catalog.map((item) => item.name)).size).toBe(catalog.length);
  expect(catalogPages.every((item) => item.parent === item.id)).toBe(true);
  expect(variantCount).toBeLessThan(catalog.length);
});

test("variant families share one route and keep every member reachable", () => {
  for (const page of catalogPages) {
    const members = familyMembers(page);
    expect(members.length).toBeGreaterThan(0);
    expect(members[0].id).toBe(page.id);
    for (const member of members) {
      const entry = componentGroups.find((item) => item.name === member.name);
      expect(entry?.parent).toBe(page.id);
    }
  }

  for (const id of ["dialog", "alert-dialog", "sheet", "drawer"]) {
    const page = catalogPages.find((item) => item.id === id);
    expect(page).toBeDefined();
    expect(familyMembers(page!).map((item) => item.id)).toEqual([id]);
  }
});

test("the visible pages follow the reference gallery order", () => {
  const indexed = new Set(referencePageOrder);
  const groups = new Map<string, number[]>();
  for (const item of shownPages) {
    if (!indexed.has(item.id)) continue;
    const values = groups.get(item.family) ?? [];
    values.push(referencePageOrder.indexOf(item.id));
    groups.set(item.family, values);
  }
  for (const values of groups.values()) {
    expect([...values].sort((a, b) => a - b)).toEqual(values);
  }

  const families = shownPages
    .map((item) => referenceFamilyOrder.indexOf(item.family))
    .filter((index) => index >= 0);
  expect([...families].sort((a, b) => a - b)).toEqual(families);
});
