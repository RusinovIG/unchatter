import { names } from "./keys";

// KeyboardEvent.code describes a physical position, regardless of typed text.
const special: Record<number, string> = {
  10: "IntlBackslash",
  24: "Equal",
  27: "Minus",
  30: "BracketRight",
  33: "BracketLeft",
  36: "Enter",
  39: "Quote",
  41: "Semicolon",
  42: "Backslash",
  43: "Comma",
  44: "Slash",
  47: "Period",
  50: "Backquote",
  51: "Backspace",
  117: "Delete",
  123: "ArrowLeft",
  124: "ArrowRight",
  125: "ArrowDown",
  126: "ArrowUp",
};
export function position(code: number) {
  const name = names[code];
  return (
    special[code] ??
    (/^[A-Z]$/.test(name) ? "Key" + name : /^\d$/.test(name) ? "Digit" + name : name)
  );
}

export const singleTarget = 12;
export const pairTarget = 5;
export function start() {
  return {
    singles: 0,
    repeats: 0,
    longest: 0,
    pairs: 0,
    shortest: Infinity,
    release: -1,
    down: false,
    anchor: false,
  };
}
export type Sample = ReturnType<typeof start>;

// Use the same release-to-press interval and accepted-release anchor as Rust.
export function sample(s: Sample, time: number, down: boolean, pairs: boolean): Sample {
  if (down === s.down || s.pairs >= pairTarget) return s;
  if (!down) return { ...s, down: false, release: s.anchor ? time : s.release };
  const gap = s.release < 0 ? Infinity : time - s.release;
  if (gap < 0) return start();
  if (pairs) {
    if (gap <= 350)
      return {
        ...s,
        down: true,
        anchor: false,
        release: -1,
        pairs: s.pairs + 1,
        shortest: Math.min(gap, s.shortest),
      };
    return { ...s, down: true, anchor: true };
  }
  if (gap < 250)
    return {
      ...s,
      down: true,
      anchor: false,
      repeats: s.repeats + 1,
      longest: Math.max(s.longest, gap),
    };
  return { ...s, down: true, anchor: true, singles: s.singles + 1 };
}
export function recommend(s: Sample) {
  if (s.singles < singleTarget || s.pairs < pairTarget || !s.repeats) return null;
  const ms = Math.ceil(s.longest) + 5;
  return ms <= 250 && ms + 5 < s.shortest ? ms : null;
}
