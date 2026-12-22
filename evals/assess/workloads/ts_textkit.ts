import { readFileSync } from "node:fs";
import * as textkit from "./textkit.ts";

const WORDS = ["alpha", "Beta", "gamma-ray", "o'neil", "x", "the", "MIXED case", "naïve", "1st", ""];
const fns = textkit as unknown as Record<string, (...args: unknown[]) => unknown>;
const calls = readFileSync("examples.jsonl", "utf8")
  .split("\n")
  .filter((l) => l.trim())
  .map((l) => JSON.parse(l) as { fn: string; args: unknown[] });

function vary(v: unknown, i: number): unknown {
  if (typeof v === "number") return Number.isInteger(v) ? v * ((i % 7) + 1) - i : (v * ((i % 11) + 1)) / 3 - i;
  if (typeof v === "string") return `${v} ${WORDS[i % WORDS.length]}${i}`;
  return v;
}

for (let i = 0; i < 20000; i++) {
  for (const c of calls) {
    try {
      fns[c.fn](...c.args.map((a) => vary(a, i)));
    } catch {}
  }
}
