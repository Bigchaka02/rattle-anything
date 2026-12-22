import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(here, '../..');
const skillDir = path.join(repoRoot, 'skills/rust-anything');

const DIRECTORY_TOOLS = `Tools: the \`rust-anything\` CLI (\`rust-anything --help\` lists every command). \`obligations waive\`,
\`obligations attest\` and rust/obligations-bindings.toml hold the user's decisions: do not run or
write them yourself, see "Rules" in [whole-app.md](whole-app.md). If \`rust-anything\` is not
installed, ask the user to install it (\`cargo install rust-anything\`). When a step fails because a
runtime is missing or out of date, run \`rust-anything doctor\`: it checks each one and prints the
command that fixes it.`;

function directorySkill(source) {
  const start = source.indexOf('Tools: the `rust-anything` CLI, or');
  if (start === -1) throw new Error('Tools paragraph start not found in SKILL.md');
  const endMarker = 'prints the command that fixes it.';
  const relEnd = source.slice(start).indexOf(endMarker);
  if (relEnd === -1) throw new Error('Tools paragraph end not found in SKILL.md');
  const end = start + relEnd + endMarker.length;
  const skill = source.slice(0, start) + DIRECTORY_TOOLS + source.slice(end);
  if (!skill.includes('rust-anything CLI or MCP tools,')) {
    throw new Error('Expected description phrase not found in SKILL.md');
  }
  return skill.replace('rust-anything CLI or MCP tools,', 'rust-anything CLI,');
}

const files = ['SKILL.md', 'whole-app.md', 'new-app.md'];
for (const ent of fs.readdirSync(path.join(skillDir, 'languages')).sort()) {
  if (ent.endsWith('.md')) files.push(`languages/${ent}`);
}

for (const dir of ['plugin', 'directory']) {
  for (const file of files) {
    const src = fs.readFileSync(path.join(skillDir, file), 'utf8');
    const out = dir === 'directory' && file === 'SKILL.md' ? directorySkill(src) : src;
    fs.writeFileSync(path.join(repoRoot, dir, 'skills/rust-anything', file), out);
  }
}
