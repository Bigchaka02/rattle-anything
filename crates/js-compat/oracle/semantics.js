// The Node side of tests/node_oracle.rs for the string, number, Date and json modules: reads
// cases (JSON lines) on stdin and writes one result line per case.
//
//   TZ=America/New_York node oracle/semantics.js < cases.jsonl > node.jsonl
//
// A case is {id, op, a}. Strings are arrays of UTF-16 code units, numbers the hex of their bits
// (`{"f": "3ff0000000000000"}`), `null` an argument left out. A result is {id, r} or
// {id, err: [constructor name, message]}; a number in a result is the hex of its bits, or "NaN".
'use strict';

const readline = require('readline');

const fromUnits = (a) => String.fromCharCode(...a);
const toUnits = (s) => Array.from({ length: s.length }, (_, i) => s.charCodeAt(i));
const view = new DataView(new ArrayBuffer(8));
const fromBits = (v) => {
  view.setBigUint64(0, BigInt('0x' + v.f));
  return view.getFloat64(0);
};
const bits = (n) => {
  if (Number.isNaN(n)) return 'NaN';
  view.setFloat64(0, n);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
const arg = (v) => (v === null ? undefined : Array.isArray(v) ? fromUnits(v) : fromBits(v));
const present = (args) => args.filter((v) => v !== null).map(arg);

const COMPARATORS = [
  (a, b) => a - b,
  (a, b) => b - a,
  (a, b) => ((a * 7 + b * 3) % 5) - 2,
  (a, b) => (a % 3 === 0 ? NaN : a - b),
  () => 1,
  () => -1,
];

const OPS = {
  String: ([n]) => toUnits(String(arg(n))),
  Number: ([s]) => bits(Number(arg(s))),
  BigInt: ([s]) => toUnits(BigInt(arg(s)).toString()),
  compareBig: ([s, n]) => {
    const b = BigInt(arg(s));
    const x = arg(n);
    return [b < x, b > x];
  },
  slice: ([s, start, end]) => toUnits(arg(s).slice(arg(start), arg(end))),
  indexOf: ([s, search, from]) => arg(s).indexOf(arg(search), arg(from)),
  lastIndexOf: ([s, search]) => arg(s).lastIndexOf(arg(search)),
  padStart: ([s, n, fill]) => toUnits(arg(s).padStart(arg(n), arg(fill))),
  padEnd: ([s, n, fill]) => toUnits(arg(s).padEnd(arg(n), arg(fill))),
  repeat: ([s, n]) => toUnits(arg(s).repeat(arg(n))),
  split: ([s, sep]) => arg(s).split(arg(sep)).map(toUnits),
  toLowerCase: ([s]) => toUnits(arg(s).toLowerCase()),
  trim: ([s]) => toUnits(arg(s).trim()),
  replace: ([s, search, rep]) => toUnits(arg(s).replace(arg(search), arg(rep))),
  replaceAll: ([s, search, rep]) => toUnits(arg(s).replaceAll(arg(search), arg(rep))),
  codePoints: ([s]) => Array.from(arg(s)).map(toUnits),
  toLocaleNoGrouping: ([n]) => toUnits(arg(n).toLocaleString('en-US', { useGrouping: false })),
  mathRound: ([n]) => bits(Math.round(arg(n))),
  sort: ([items, cmp]) => items.slice().sort(COMPARATORS[cmp]),
  dateLocal: (args) => bits(new Date(...present(args)).getTime()),
  dateFromNumber: ([t]) => bits(new Date(arg(t)).getTime()),
  dateFields: ([t]) => {
    const d = new Date(arg(t));
    return [d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds(), d.getMilliseconds()].map(bits);
  },
  dateUtcFields: ([t]) => {
    const d = new Date(arg(t));
    return [d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate(), d.getUTCHours(), d.getUTCMinutes(), d.getUTCSeconds(), d.getUTCMilliseconds()].map(bits);
  },
  setFullYear: ([t, ...rest]) => bits(new Date(arg(t)).setFullYear(...present(rest))),
  setHours: ([t, ...rest]) => bits(new Date(arg(t)).setHours(...present(rest))),
  toISOString: ([t]) => toUnits(new Date(arg(t)).toISOString()),
  enUsParts: ([t]) => {
    const parts = new Intl.DateTimeFormat('en-US', { month: '2-digit', day: '2-digit', year: 'numeric' }).formatToParts(new Date(arg(t)));
    const get = (type) => toUnits(parts.find((p) => p.type === type).value);
    return [get('month'), get('day'), get('year')];
  },
};

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
const out = [];
rl.on('line', (line) => {
  if (!line.trim()) return;
  const c = JSON.parse(line);
  try {
    out.push(JSON.stringify({ id: c.id, r: OPS[c.op](c.a) }));
  } catch (e) {
    out.push(JSON.stringify({ id: c.id, err: [e.constructor.name, String(e.message)] }));
  }
});
rl.on('close', () => {
  process.stdout.write(out.join('\n') + (out.length ? '\n' : ''));
  process.stderr.write(JSON.stringify({ node: process.version, tz: process.versions.tz, icu: process.versions.icu }) + '\n');
});
