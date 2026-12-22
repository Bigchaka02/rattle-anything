// Run with node --test scripts/skillunit/cli-proof.test.mjs. No installs or network.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { checks } from './checks.mjs';

for (const [id, { file, check }] of checks) {
  test(id, () => {
    const source = readFileSync(new URL(`../../skills/rattle-anything/${file}`, import.meta.url), 'utf8');
    const start = `<!-- skillunit:start ${id} -->`;
    const end = `<!-- skillunit:end ${id} -->`;
    assert.equal(source.split(start).length, 2, `${file}: expected one ${start}`);
    assert.equal(source.split(end).length, 2, `${file}: expected one ${end}`);
    const from = source.indexOf(start) + start.length;
    const to = source.indexOf(end);
    const text = source.slice(from, to).trim();
    assert.ok(text && !text.includes('<!-- skillunit:'), `${file}: invalid block ${id}`);
    check(text);
  });
}

test('rejects valid flags assigned to the wrong command, even if the block lists both', () => {
  for (const [id, left, right] of [
    ['cli-verification', '--interval', '--limit'],
    ['cli-app-capture-inspect', '--upstream', '--method'],
  ]) {
    const { file, check } = checks.get(id);
    const guide = readFileSync(new URL(`../../skills/rattle-anything/${file}`, import.meta.url), 'utf8');
    const block = guide.split(`<!-- skillunit:start ${id} -->`)[1].split('<!-- skillunit:end')[0];
    const swapped = block.replace(left, 'PLACEHOLDER').replace(right, left).replace('PLACEHOLDER', right);
    assert.throws(() => check(swapped), /does not declare/);
  }
});
