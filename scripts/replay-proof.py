"""Check the public json-server replay against the current CLI and recorded HTTP cases."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import signal
import subprocess
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
DEMO = ROOT / "demo/real-world/json-server-rs"
PROOF = ROOT / "website/content/replay-proof.json"
CASE = "a004-posts"


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def build(project, name, target):
    subprocess.run(
        ["cargo", "build", "--locked", "--bin", name, "--target-dir", target],
        cwd=project, check=True,
    )
    return target / "debug" / (name + (".exe" if os.name == "nt" else ""))


def recording(cases):
    """Bind names and bytes, including the HTTP settings and starting files."""
    digest = hashlib.sha256()
    for path in sorted(cases.rglob("*"), key=lambda p: p.relative_to(cases).as_posix()):
        if path.is_file() and path != cases / "replay-report.md":
            digest.update(path.relative_to(cases).as_posix().encode() + b"\0")
            digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def run_cli(command, work, timeout=300):
    # A killed CLI cannot run the HTTP server's normal cleanup. Keep its scratch
    # files inside the temporary directory and stop the whole tree on timeout.
    env = dict(os.environ, JSON_SERVER_LOOPBACK_ONLY="1", TMPDIR=str(work), TEMP=str(work), TMP=str(work))
    with subprocess.Popen(
        command, cwd=work, env=env, stdout=subprocess.PIPE, start_new_session=os.name == "posix",
    ) as process:
        try:
            stdout, _ = process.communicate(timeout=timeout)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            if os.name == "posix":
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            elif process.poll() is None:
                subprocess.run(["taskkill", "/F", "/T", "/PID", str(process.pid)], check=False)
            if process.poll() is None:
                process.kill()
            process.wait()
            raise
        return process.returncode, stdout


def replay(work, cli, server, *, changed):
    # --build accepts a command line. The CLI parses this argument a second time.
    command = [cli, "app", "replay", ".", "--build", shlex.quote(str(server)), "--json"]
    if changed:
        command.extend(["--case", CASE])
    code, stdout = run_cli(command, work)
    check(code == (1 if changed else 0), f"Unexpected replay exit {code}")
    data = json.loads(stdout)
    # Only the machine-specific paths are omitted from the two CLI reports.
    del data["report"], data["build"]
    check(data["skipped"] == 0, "Replay skipped cases")
    return data


def run(work, cli, server):
    cases = work / "rust/app-cases"
    shutil.copytree(DEMO / "app-cases", cases)
    http = cases / "http"
    specs = {p.stem for p in http.glob("*.toml")}
    check(len(specs) == 514 and specs == {p.stem for p in http.glob("*.body")},
          "Expected 514 HTTP cases with matching response files")
    statuses = {
        path.stem: tomllib.loads(path.read_text(encoding="utf-8"))["response"]["status"]
        for path in sorted(http.glob("*.toml"))
    }
    check(statuses[CASE] == 200, "Expected a successful HTTP response for the changed title")
    original = recording(cases)
    db = http / "files/rust/fixtures/db.json"
    saved = db.read_bytes()
    check(saved.count(b'"a title"') == 1, "Expected one title to change")
    db.write_bytes(saved.replace(b'"a title"', b'"a changed title"'))
    changed = replay(work, cli, server, changed=True)
    db.write_bytes(saved)
    check(recording(cases) == original, "The negative control changed the recording")
    check(changed["passed"] == 0 and changed["total"] == 1, "Expected one failed case")
    check(changed["selection"] == {"kind": "cases", "selected": 1, "available": len(specs)},
          "Expected a single selected case against the complete recording")
    failure, = changed["failures"]
    issue, = failure["problems"]
    check(failure["case"] == CASE and failure["args"] == ["GET", "/posts"]
          and issue["field"] == "body" and issue["at"]["line"] == 4
          and issue["at"]["column"] == 17
          and '-     "title": "a title",' in issue["detail"]
          and '+     "title": "a changed title",' in issue["detail"],
          "Expected the changed title at body line 4, column 17")

    restored = replay(work, cli, server, changed=False)
    check(recording(cases) == original, "Replay changed the recording")
    check("selection" not in restored, "Expected an unfiltered replay")
    check(restored["total"] == restored["passed"] == len(specs) and not restored["failures"],
          "Expected every restored case to match")
    return {
        "recording_sha256": original,
        "expected_statuses": dict(sorted(Counter(map(str, statuses.values())).items())),
        "changed": changed,
        "restored": restored,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--update", action="store_true", help="write the reviewed result to the site")
    args = parser.parse_args()
    cli = build(ROOT, "rattle-anything", ROOT / "target")
    server = build(DEMO / "app", "json-server", ROOT / "target/replay-proof")
    with tempfile.TemporaryDirectory() as work:
        evidence = run(Path(work), cli, server)
    if args.update:
        PROOF.write_text(json.dumps(evidence, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    else:
        check(json.loads(PROOF.read_bytes()) == evidence,
              "Published replay differs. Inspect the change before updating with --update.")
    print(f"{CASE} failed at body 4:17. Restored replay matched all 514 cases, 0 skipped.")


if __name__ == "__main__":
    main()
