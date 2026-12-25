#!/usr/bin/env node
'use strict';
const fs = require('fs');

const [file, ...wanted] = process.argv.slice(2);
if (!file) {
  console.error('usage: node scripts/tz-oracle.js icu.json [TZ values, (unset) for none...]');
  process.exit(2);
}
const icu = JSON.parse(fs.readFileSync(file, 'utf8'));
if (process.versions.tz !== icu.tz) {
  console.error(`this Node's ICU has tz ${process.versions.tz}, the data is tz ${icu.tz}`);
  process.exit(1);
}

const HOST = [
  null,
  '',
  ':Europe/Berlin',
  'posix/Asia/Tokyo',
  'right/Asia/Tokyo',
  'EST5EDT,M3.2.0,M11.1.0',
  'JST-9',
  'GMT+3',
  'UTC0',
  'PST',
  'EST',
  '/usr/share/zoneinfo/Europe/Berlin',
  'Nowhere/Special',
];

const MS_DAY = 86400000;
const MAX = 8.64e15;
const BEFORE_UTC = MAX + 30 * MS_DAY;

let tz = null;
const fresh = () => {
  if (tz === null) delete process.env.TZ;
  else process.env.TZ = tz;
};

function daysFromCivil(y, m, d) {
  y -= m <= 2 ? 1 : 0;
  const era = Math.floor(y / 400);
  const yoe = y - era * 400;
  const doy = Math.floor((153 * ((m + 9) % 12) + 2) / 5) + d - 1;
  const doe = yoe * 365 + Math.floor(yoe / 4) - Math.floor(yoe / 100) + doy;
  return era * 146097 + doe - 719468;
}
function civil(days) {
  const z = days + 719468;
  const era = Math.floor(z / 146097);
  const doe = z - era * 146097;
  const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365);
  const y = yoe + era * 400;
  const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100));
  const mp = Math.floor((5 * doy + 2) / 153);
  const d = doy - Math.floor((153 * mp + 2) / 5) + 1;
  const m = mp < 10 ? mp + 3 : mp - 9;
  return [m <= 2 ? y + 1 : y, m, d];
}

function offsetAt(t) {
  fresh();
  const d = new Date(t);
  const local =
    daysFromCivil(d.getFullYear(), d.getMonth() + 1, d.getDate()) * MS_DAY +
    d.getHours() * 3600000 + d.getMinutes() * 60000 + d.getSeconds() * 1000 + d.getMilliseconds();
  return local - t;
}

const pad = (n, w) => String(n).padStart(w, '0');
function fromLocal(l) {
  const days = Math.floor(l / MS_DAY);
  let ms = l - days * MS_DAY;
  const [y, m, d] = civil(days);
  const h = Math.floor(ms / 3600000);
  ms -= h * 3600000;
  const mi = Math.floor(ms / 60000);
  ms -= mi * 60000;
  const s = Math.floor(ms / 1000);
  ms -= s * 1000;
  const year = y >= 0 && y <= 9999 ? pad(y, 4) : (y < 0 ? '-' : '+') + pad(Math.abs(y), 6);
  fresh();
  const t = new Date(`${year}-${pad(m, 2)}-${pad(d, 2)}T${pad(h, 2)}:${pad(mi, 2)}:${pad(s, 2)}.${pad(ms, 3)}`).getTime();
  return Number.isNaN(t) ? null : t;
}

let seed = 1;
function rand() {
  seed ^= seed << 13;
  seed >>>= 0;
  seed ^= seed >>> 17;
  seed ^= seed << 5;
  seed >>>= 0;
  return seed / 4294967296;
}
function hash(s) {
  let h = 2166136261;
  for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 16777619) >>> 0;
  return h || 1;
}

function changesIn(years) {
  const found = [];
  for (const y of years) {
    let prev = Date.UTC(y, 0, 1) - MS_DAY;
    let prevOff = offsetAt(prev);
    for (let m = 0; m <= 12; m++) {
      const next = Date.UTC(y, m, 1) + (m === 12 ? MS_DAY : 0);
      const nextOff = offsetAt(next);
      if (nextOff !== prevOff) {
        let lo = prev;
        let hi = next;
        while (hi - lo > 1) {
          const mid = Math.floor((lo + hi) / 2);
          if (offsetAt(mid) === prevOff) lo = mid;
          else hi = mid;
        }
        found.push(hi);
      }
      prev = next;
      prevOff = nextOff;
    }
  }
  return found;
}
const range = (from, to) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
const FAR = [2100, 2200, 2400, 3000, 5000, 9999, 10000, 100000, 275000];

function probe(value, zone) {
  tz = value;
  seed = hash(value ?? '(unset)');
  const utc = new Set([0, -1, 1, MAX, -MAX, MAX - 1, -MAX + 1]);
  const local = new Set([0, -1, MAX, -MAX, MAX + 1, -MAX - 1, BEFORE_UTC, -BEFORE_UTC, BEFORE_UTC + 1, -BEFORE_UTC - 1]);
  const around = (t, before, after) => {
    utc.add(t - 1).add(t).add(t + 1);
    for (const l of [t + before - 1, t + before, t + after - 1, t + after, t + Math.round((before + after) / 2)]) {
      local.add(l);
    }
  };
  if (zone) {
    const off = i => {
      const ty = i >= 0 ? zone.types[i] : 0;
      return (zone.offsets[2 * ty] + zone.offsets[2 * ty + 1]) * 1000;
    };
    zone.trans.forEach((s, i) => around(s * 1000, off(i - 1), off(i)));
    if (zone.fin) {
      const year = zone.fin[2];
      const start = Date.UTC(year, 0, 1);
      for (const t of [start - 1, start, start + 1]) {
        utc.add(t);
        local.add(t);
      }
      for (const t of changesIn([...range(year - 1, year + 40), ...FAR])) around(t, offsetAt(t - 1), offsetAt(t));
    }
  } else {
    for (const t of changesIn([...range(1900, 2060), ...FAR])) around(t, offsetAt(t - 1), offsetAt(t));
  }
  for (let i = 0; i < 300; i++) {
    utc.add(Math.round((rand() * 2 - 1) * MAX));
    utc.add(Math.round((rand() * 2 - 1) * 5e12));
    local.add(Math.round((rand() * 2 - 1) * BEFORE_UTC));
    local.add(Math.round((rand() * 2 - 1) * 5e12));
  }
  const out = { tz: value, utc: [], local: [] };
  for (const t of [...utc].sort((a, b) => a - b)) {
    if (Math.abs(t) <= MAX) out.utc.push([t, offsetAt(t)]);
  }
  for (const l of [...local].sort((a, b) => a - b)) out.local.push([l, fromLocal(l)]);
  process.stdout.write(JSON.stringify(out) + '\n');
}

const chosen = value => !wanted.length || wanted.includes(value ?? '(unset)');
for (const [name, holder] of icu.names) if (chosen(name)) probe(name, icu.zones[holder]);
for (const value of HOST) if (chosen(value)) probe(value, null);
