const DAY = 86400000;
const MINUTE = 60000;

const tz = process.env.TZ;
const fresh = () => {
  if (tz === undefined) delete process.env.TZ;
  else process.env.TZ = tz;
};
const exactOffsetAt = t => {
  fresh();
  const d = new Date(t);
  const wall = Date.UTC(d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds(), d.getMilliseconds());
  return wall - t;
};

function changes(from, to) {
  const found = [];
  const end = Date.UTC(to + 1, 0, 1);
  let prev = Date.UTC(from, 0, 1);
  let prevOffset = exactOffsetAt(prev);
  while (prev < end) {
    const next = prev + DAY;
    const nextOffset = exactOffsetAt(next);
    if (nextOffset !== prevOffset) {
      let lo = prev;
      let hi = next;
      while (hi - lo > 1) {
        const mid = Math.floor((lo + hi) / 2);
        if (exactOffsetAt(mid) === prevOffset) lo = mid;
        else hi = mid;
      }
      found.push(hi);
    }
    prev = next;
    prevOffset = nextOffset;
  }
  return found;
}

const pad = (n, w = 2) => String(n).padStart(w, '0');
const wallOf = l => {
  const d = new Date(l);
  return {
    y: d.getUTCFullYear(),
    mo: d.getUTCMonth() + 1,
    d: d.getUTCDate(),
    h: d.getUTCHours(),
    mi: d.getUTCMinutes(),
    s: d.getUTCSeconds(),
  };
};
const dateText = w => `${pad(w.d)}.${pad(w.mo)}.${pad(w.y, 4)}`;
const timeText = w => `${pad(w.h)}:${pad(w.mi)}:${pad(w.s)}`;
const iso = t => ({ $date: new Date(t).toISOString() });

const lines = new Set();
const out = (fn, ...args) => lines.add(JSON.stringify({ fn, args }));

for (const t of changes(1900, 2040)) {
  const before = exactOffsetAt(t - 1);
  const after = exactOffsetAt(t);
  const walls = [t + before - MINUTE, t + before, t + after - MINUTE, t + after, t + after + MINUTE];
  walls.push(Math.floor((t + (before + after) / 2) / MINUTE) * MINUTE);
  const days = new Set();
  for (const l of walls) {
    const w = wallOf(l);
    days.add(dateText(w));
    days.add(dateText(wallOf(l - DAY)));
    days.add(dateText(wallOf(l + DAY)));
    const value = `${dateText(w)}, ${timeText(w)}`;
    out('parseDateTime', value, { dateMode: 'dd/mm/yyyy', timeMode: 'HH:MM:SS' });
    out('transform', { kind: 'dateTime', params: { dateMode: 'dd/mm/yyyy', timeMode: 'HH:MM:SS' } }, value);
    out('transform', { kind: 'dateTime', params: { dateMode: 'dd/mm/yyyy', timeMode: 'HH:MM:SS', min: iso(t), max: iso(t + DAY) } }, value);
  }
  for (const day of days) {
    out('parseDate', day, { mode: 'dd/mm/yyyy', separator: '.' });
    out('parseDate', day, { mode: 'dd/mm/yyyy', separator: '.', min: iso(t), max: iso(t + DAY) });
    out('transform', { kind: 'date', params: { mode: 'dd/mm/yyyy', separator: '.', min: iso(t) } }, day);
    out('transform', { kind: 'date', params: { mode: 'dd/mm/yyyy', separator: '.', max: iso(t - 1) } }, day);
  }
  for (const i of [t - DAY, t - 3600000, t - 1, t, t + 1, t + MINUTE, t + 3600000, t + DAY]) {
    out('stringifyDate', iso(i), { mode: 'dd/mm/yyyy', separator: '.' });
    out('stringifyDate', iso(i), { mode: 'dd/mm/yyyy', separator: '.', min: iso(t), max: iso(t + DAY) });
    out('stringifyDateTime', iso(i), { dateMode: 'dd/mm/yyyy', timeMode: 'HH:MM:SS.MSS' });
    out('stringifyDateTime', iso(i), { dateMode: 'dd/mm/yyyy', timeMode: 'HH:MM', min: iso(t), max: iso(t + DAY) });
  }
}
process.stdout.write([...lines].join('\n') + (lines.size ? '\n' : ''));
