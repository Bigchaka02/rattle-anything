// tests/cli_help.rs checks the help snapshot against the binary. Use those option
// declarations here, including flattened clap arguments, without parsing Rust syntax.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (file) => readFileSync(new URL(`../../${file}`, import.meta.url), 'utf8');
const { commands } = JSON.parse(read('website/content/cli-help.json'));
const help = new Map(commands.map(({ command, help }) => [command, help]));
const skill = 'SKILL.md';
const app = 'whole-app.md';

function requiredNumber(file, pattern) {
  const match = read(file).match(pattern);
  assert.ok(match, `missing value in ${file}: ${pattern}`);
  return Number(match[1].replaceAll('_', ''));
}

export const bound = requiredNumber('src/from_tests.rs', /const PER_FUNCTION: usize = ([\d_]+);/).toLocaleString('en-US');
export const bits = requiredNumber('src/contract.rs', /Sha(\d+)::new\(\)/);
export const errorStatus = requiredNumber('src/http.rs', /spec\.status >= (\d+)/);

// The offline check validates the checked-in text. SkillUnit validates the
// replacement text before writing anything, using exactly the same rules.
export const checks = new Map();

function unit(id, file, requirements, validate) {
  assert.ok(!checks.has(id), `duplicate unit ${id}`);
  function check(markdown) {
    const text = markdown.trim().replace(/\s+/g, ' ');
    const allowed = new Set();
    for (const [command, flags] of Object.entries(requirements)) {
      assert.ok(help.has(command), `unknown command ${command}`);
      const options = new Set(Array.from(
        help.get(command).matchAll(/^(?: +-[\w], | +)(--[a-z0-9-]+)\b/gm),
        (match) => match[1],
      ));
      for (const flag of flags) {
        assert.ok(options.has(flag), `${command} missing ${flag}`);
        allowed.add(flag);
      }
    }
    // Check both directions. Bare flags in the guide (e.g. --partial) also count.
    assert.deepEqual(new Set(text.match(/--[a-z][a-z0-9-]*/g) ?? []), allowed);
    // A valid flag on the wrong command can slip through a block-wide comparison.
    for (const [, cmd, args] of text.matchAll(/`rattle-anything ((?:app )?[\w-]+)\b([^`]*)`/g)) {
      assert.ok(Object.hasOwn(requirements, cmd), `${id}: unexpected command ${cmd}`);
      for (const flag of args.match(/--[a-z][a-z0-9-]*/g) ?? []) {
        assert.ok(requirements[cmd].includes(flag), `${cmd} does not declare ${flag}`);
      }
    }
    validate(text);
  }
  checks.set(id, { file, check });
}

unit('cli-explain-topics', skill, { brief: [], explain: ['--domain'] }, (text) => {
  assert.ok(text.includes('rattle-anything brief') && text.includes('rattle-anything explain'));
  const topics = [...help.get('explain').matchAll(/^ +- ([a-z]+):/gm)].map((m) => m[1]);
  assert.deepEqual(topics, ['inputs', 'messages', 'values', 'types', 'status', 'dev', 'rust']);
  assert.match(text, /`rattle-anything explain rust E0382`/);
  for (const topic of topics) assert.ok(text.includes('`' + topic), `missing topic ${topic}`);
});

unit('cli-go-flags', skill, { go: ['--agent', '--rounds', '--stop-on-repeat'] }, (text) => {
  assert.match(text, /two identical full replay failures/);
  assert.match(read('src/main.rs'), /requires\s*=\s*"agent"\)\]\s*stop_on_repeat:/);
});

unit('cli-profile-hotpath', skill, { profile: ['--hotpath', '--lang'] }, (text) => {
  assert.match(text, /without `--lang` or a workload/);
  assert.match(read('src/main.rs'), /conflicts_with_all\s*=\s*\["lang",\s*"command"\]/);
});

unit('cli-verification', skill, {
  next: ['--json'], coverage: ['--interval'], confidence: ['--json'],
  mutate: ['--limit', '--variant', '--hunt'], equiv: ['--reference', '--base'],
}, (text) => {
  for (const name of ['next', 'coverage', 'confidence', 'mutate']) {
    assert.ok(text.includes(`rattle-anything ${name} <crate>`));
    assert.ok(read('src/mcp.rs').includes(`"name": "${name}"`));
  }
  assert.match(text, /review_required/);
  assert.match(text, /trusted JS\/TS N-API/);
  assert.match(text, /CLI also accepts `--variant/);
  assert.match(text, /equiv <crate>.*A match is with the old port only.*run `diff` and `gate` again/);
});

unit('cli-record-options', skill, {
  record: ['--from-tests', '--sandbox', '--pin-clock', '--no-pin-clock'], bridge: ['--as-json'],
}, (text) => {
  const fromTests = read('src/from_tests.rs');
  for (const language of ['Ts', 'Python', 'Ruby']) assert.ok(fromTests.includes(`Lang::${language}`));
  assert.match(fromTests, /--sandbox[\s\S]{0,120}--from-tests/);
  assert.match(fromTests, /def self\.data\?/);
  assert.ok(text.includes(`up to ${bound} calls per exported function`));
  assert.match(text, /Date\.now\(\).*Math\.random\(\)/);
  assert.match(text, /time\.time\(\).*Pass other sources.*time\.monotonic\(\)/);
});

unit('cli-error-matching', skill, { record: ['--messages', '--no-messages'] }, (text) => {
  assert.match(read('src/recording.rs'), /pub fn by_text\([^}]+Lang::Go[^}]+Lang::C\b[^}]+Lang::Swift/);
  assert.match(text, /Go, C and Swift compare error text by default/);
  assert.match(text, /--no-messages.*sentinels.*Swift.*parse/);
});

unit('cli-batch-sweep', skill, { bench: ['--batch-sweep', '--batch-sizes', '--json'] }, (text) => {
  assert.match(text, /generated batch.*only the batch parameter varies/);
  assert.match(text, /`batch_sweep` and `batch_sizes`/);
  assert.match(text, /does not replace the scalar benchmark/);
  const tool = read('src/mcp.rs').split('"name": "bench"')[1]?.split('"name": "')[0];
  assert.ok(tool, 'MCP bench tool missing');
  for (const name of ['batch_sweep', 'batch_sizes']) {
    assert.ok(tool.includes(`"${name}": { "type": "string"`), `bench missing ${name}`);
  }
});

unit('cli-batch-types', skill, { bridge: ['--batch'] }, (text) => {
  assert.match(read('src/codegen_batch.rs'), /const RESULTS:[^;]*"Vec<u16>"/);
  assert.match(text, /N-API can return `Vec<u16>`/);
});

unit('cli-enable-flags', skill, { enable: ['--only', '--partial', '--force'] }, (text) => {
  assert.match(read('src/main.rs'), /conflicts_with_all\s*=\s*\["only",\s*"force"\]/);
  assert.match(read('src/enable.rs'), /manifest\.language == Lang::Powershell && chosen\.len\(\) < manifest\.exports\.len\(\)/);
  assert.match(text, /PowerShell refuses a subset/);
});

unit('cli-contract', skill, { contract: ['--check'] }, (text) => {
  assert.ok(text.includes(`SHA-${bits}`) && text.includes(`--check <SHA${bits}>`));
  assert.match(text, /no accepted differences/);
});

unit('cli-app-record', app, {
  'app record': ['--inputs', '--no-traps', '--normalize', '--fresh', '--no-fresh', '--stderr',
    '--sandbox', '--http', '--port', '--arg', '--ready', '--ready-timeout', '--error-bodies',
    '--effects', '--effect-env', '--effect-response', '--db-reset', '--db-dump', '--dumped'],
  'app replay': [],
}, (text) => {
  assert.match(text, /On Linux, `--sandbox` cannot run with `--http` or `--effects`/);
  assert.ok(text.includes(`HTTP status ${errorStatus} and above`));
  assert.match(text, /exact.*status-only/);
  assert.match(text, /rattle-anything app replay <repo>.*original passes 100%/);
});

unit('cli-app-shadow-sampling', app, {
  'app shadow': ['--path-prefix', '--sample-every', '--requests'],
}, (text) => {
  assert.match(read('src/app_shadow.rs'), /matches!\(req\.method\.as_str\(\),\s*"GET"\s*\|\s*"HEAD"\s*\|\s*"OPTIONS"\)/);
  assert.match(text, /eligible `GET`, `HEAD` and `OPTIONS` requests/);
  assert.match(text, /parsed requests, including those excluded from comparison/);
});

unit('cli-app-capture-inspect', app, {
  'app capture': ['--upstream', '--out', '--listen', '--save-cases'],
  'app inspect': ['--method', '--status', '--min-ms', '--limit', '--show-case'],
}, (text) => {
  assert.match(read('src/app_capture.rs'), /TcpListener::bind\(\("127\.0\.0\.1",\s*opts\.listen\)\)/);
  assert.match(text, /listener address printed on stderr/);
  assert.match(text, /--show-case.*without those filters.*saved with `--save-cases`/);
});

unit('lang-php-static-classes', 'languages/php.md', { bridge: ['--keep'] }, (text) => {
  const php = read('src/lang/php.rs');
  assert.match(php, /fn is_public_static/);
  assert.match(php, /public \|\| constructor/);
  assert.match(text, /no other declarations .*top-level functions/);
  assert.match(text, /unsupported public static method keeps the entire class/);
  assert.match(text, /Private and protected helpers.*wrapper omits them/);
});

unit('lang-swift-no-messages', 'languages/swift.md', { record: ['--no-messages'] }, (text) => {
  assert.match(read('src/harness_swift.rs'), /case\(expected\)\.is_none_or/);
  assert.match(text, /enum case it can parse from the recorded description/);
});

unit('lang-ruby-from-tests', 'languages/ruby.md', { record: ['--from-tests', '--inputs'] }, (text) => {
  assert.ok(text.includes(`${bound} calls per exported function`));
  assert.match(text, /bundle exec rspec.*"kwargs"/);
  assert.match(read('src/main.rs'), /"kwargs": \{\.\.\.\}` for Python[\s\S]{0,60}and Ruby/);
});
