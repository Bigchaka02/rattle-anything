// Small text and number utilities used by a log-processing tool.

const CRC_TABLE: number[] = [];
for (let i = 0; i < 256; i++) {
  let c = i;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  CRC_TABLE.push(c >>> 0);
}

export function levenshtein(a: string, b: string): number {
  if (a === b) return 0;
  const A = Array.from(a);
  const B = Array.from(b);
  if (A.length === 0) return B.length;
  if (B.length === 0) return A.length;
  let prev = Array.from({ length: B.length + 1 }, (_, j) => j);
  for (let i = 1; i <= A.length; i++) {
    const cur = [i];
    for (let j = 1; j <= B.length; j++) {
      const cost = A[i - 1] === B[j - 1] ? 0 : 1;
      cur.push(Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + cost));
    }
    prev = cur;
  }
  return prev[B.length];
}

export function crc32(text: string): number {
  let crc = 0xffffffff;
  for (const byte of new TextEncoder().encode(text)) {
    crc = CRC_TABLE[(crc ^ byte) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

export function csvSplit(line: string, sep = ","): string[] {
  if (sep.length !== 1) throw new Error("sep must be one character");
  const fields: string[] = [];
  let field = "";
  let quoted = false;
  for (let i = 0; i < line.length; i++) {
    const ch = line[i];
    if (quoted) {
      if (ch === '"') {
        if (line[i + 1] === '"') {
          field += '"';
          i++;
        } else quoted = false;
      } else field += ch;
    } else if (ch === '"') quoted = true;
    else if (ch === sep) {
      fields.push(field);
      field = "";
    } else field += ch;
  }
  if (quoted) throw new Error("unterminated quote");
  fields.push(field);
  return fields;
}

export function topWords(text: string, k: number): [string, number][] {
  if (k < 0) throw new Error("k must not be negative");
  const counts = new Map<string, number>();
  for (const raw of text.toLowerCase().split(/[^\p{L}\p{N}']+/u)) {
    const w = raw.replace(/^'+|'+$/g, "");
    if (w) counts.set(w, (counts.get(w) ?? 0) + 1);
  }
  return [...counts.entries()]
    .sort((x, y) => y[1] - x[1] || (x[0] < y[0] ? -1 : x[0] > y[0] ? 1 : 0))
    .slice(0, k);
}

export function rle(text: string): string {
  let out = "";
  let prev: string | undefined;
  let n = 0;
  for (const ch of text) {
    if (ch === prev) n++;
    else {
      if (prev !== undefined) out += `${n}${prev}`;
      prev = ch;
      n = 1;
    }
  }
  if (prev !== undefined) out += `${n}${prev}`;
  return out;
}

export function luhnValid(digits: string): boolean {
  if (/[^0-9 ]/.test(digits)) return false;
  const ds = [...digits].filter((c) => c !== " ").map(Number);
  if (ds.length < 2) return false;
  let total = 0;
  ds.reverse().forEach((d, i) => {
    if (i % 2) {
      d *= 2;
      if (d > 9) d -= 9;
    }
    total += d;
  });
  return total % 10 === 0;
}

export function roman(n: number): string {
  if (!Number.isInteger(n) || n < 1 || n > 3999) throw new Error("out of range");
  const table: [number, string][] = [[1000, "M"], [900, "CM"], [500, "D"], [400, "CD"], [100, "C"], [90, "XC"],
    [50, "L"], [40, "XL"], [10, "X"], [9, "IX"], [5, "V"], [4, "IV"], [1, "I"]];
  let out = "";
  for (const [value, sym] of table) {
    while (n >= value) {
      out += sym;
      n -= value;
    }
  }
  return out;
}

export function histogram(values: number[], buckets: number, lo: number, hi: number): number[] {
  if (buckets <= 0 || hi <= lo) throw new Error("bad buckets or range");
  const counts = new Array(buckets).fill(0);
  const width = (hi - lo) / buckets;
  for (const v of values) {
    if (v >= lo && v < hi) counts[Math.min(Math.floor((v - lo) / width), buckets - 1)]++;
  }
  return counts;
}
