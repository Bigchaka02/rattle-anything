import * as compute from "./compute.ts";

let seed = 7;
const rand = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const int = (lo: number, hi: number) => lo + Math.floor(rand() * (hi - lo + 1));
const ALPHA = "abcdefghijklmnopqrstuvwxyz é'";
const WORDS = ["error", "warn", "info", "disk", "full", "retry", "user's", "timeout", "Ok", "ok", "net", "db"];
const word = (n: number) => Array.from({ length: n }, () => ALPHA[int(0, ALPHA.length - 1)]).join("");
const csvLine = () =>
  Array.from({ length: int(1, 8) }, () => {
    const f = word(int(0, 10));
    return rand() < 0.3 ? `"${f},x"` : f;
  }).join(",");

const POOL = Array.from({ length: 400 }, () => ({
  a: word(int(0, 24)),
  b: word(int(0, 24)),
  blob: word(int(0, 200)),
  line: csvLine(),
  text: Array.from({ length: int(0, 60) }, () => WORDS[int(0, WORDS.length - 1)]).join(" "),
  k: int(0, 6),
  run: word(int(0, 30)),
  n: int(1, 3999),
}));

for (let i = 0; i < 60; i++) {
  for (const p of POOL) {
    compute.levenshtein(p.a, p.b);
    compute.crc32(p.blob);
    compute.csvSplit(p.line);
    compute.topWords(p.text, p.k);
    compute.rle(p.run);
    compute.roman(p.n);
  }
}
