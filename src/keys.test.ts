import { expect, test } from "vitest";
import { keys, names, rows } from "./keys";

test("the key picker covers exactly the physical codes accepted by Rust", () => {
  const supported = [...Array.from({ length: 52 }, (_, i) => i), 53, 117, 123, 124, 125, 126];
  expect([...keys].sort((a, b) => a - b)).toEqual(supported);
  expect(new Set(Object.values(names)).size).toBe(keys.length);
});

test("common keys use macOS physical positions", () => {
  expect([0, 14, 49, 51, 117].map((code) => names[code])).toEqual([
    "A",
    "E",
    "Space",
    "Delete",
    "Forward delete",
  ]);
});

test("the keyboard has every configurable key exactly once", () => {
  const positions = rows.flat().filter((code) => typeof code === "number");
  expect(positions.sort((a, b) => a - b)).toEqual([...keys].sort((a, b) => a - b));
});
