import { expect, test } from "vitest";
import { start, position, sample, recommend } from "./calibration";
import { keys } from "./keys";

test("physical mappings are unique and include special keys", () => {
  expect(new Set(keys.map(position)).size).toBe(keys.length);
  expect([14, 49, 51, 117].map(position)).toEqual(["KeyE", "Space", "Backspace", "Delete"]);
});
test("measure gaps from accepted releases, ignore holds and protect intentional pairs", () => {
  let s = start();
  function tap(t: number, pair = false) {
    s = sample(s, t, true, pair);
    s = sample(s, t + 1, true, pair, true);
    s = sample(s, t + 10, false, pair);
  }
  for (let i = 0; i < 12; i++) tap(i * 1000);
  tap(11020);
  tap(11035);
  expect([s.singles, s.repeats, s.longest]).toEqual([12, 2, 25]);
  expect(recommend(s)).toBeNull();
  for (let i = 12; i < 17; i++) {
    tap(i * 1000, true);
    tap(i * 1000 + 90, true);
  }
  expect(s.shortest).toBe(80);
  expect(recommend(s)).toBe(30);
  expect(recommend({ ...s, shortest: 32 })).toBeNull();
  expect(recommend({ ...s, repeats: 0 })).toBeNull();
  expect(recommend({ ...s, longest: 249, shortest: 300 })).toBeNull();
});

test("ordinary single taps never inflate the measured chatter delay", () => {
  let s = start();
  let time = 0;
  for (const gap of [0, 245, 249, 250, 150, 80, 40, 1000]) {
    time += gap;
    s = sample(s, time, true, false);
    time += 25;
    s = sample(s, time, false, false);
  }
  expect([s.singles, s.repeats, s.longest]).toEqual([8, 0, 0]);
  s = sample(s, time + 19, true, false);
  expect([s.singles, s.repeats, s.longest]).toEqual([8, 1, 19]);
});

test("a fresh physical press after a lost release starts a new tap", () => {
  let s = sample(start(), 100, true, false);
  s = sample(s, 800, true, false);
  expect([s.singles, s.repeats]).toEqual([2, 0]);
});
