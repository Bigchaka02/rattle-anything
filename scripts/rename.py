#!/usr/bin/env python3
"""Renames the tool: `python3 scripts/rename.py <new-name> [<old-name> [<path>...]]`.

Replaces the name in every tracked text file and path: crate, binary, schema ids, `*_MODE`-style
variables, generated Java and C# names. LICENSE-MIT and links to upstream's issues, commits and
site keep their text. With paths, only the text of the files under them changes. Review with
`git diff`.
"""
import os
import re
import subprocess
import sys

KEEP_FILES = {"LICENSE-MIT", "scripts/rename.py"}
UPSTREAM = re.compile(
    r"github\.com/erkamyaman/rust-anything/(?:issues|commit|commits|pull|discussions|releases|stargazers|compare)\b[^\s)\"'>]*"
    r"|(?:[a-z.]*)rustanything\.ai"
)


def forms(name: str) -> list[str]:
    words = name.split("-")
    title = [w.capitalize() for w in words]
    return [name, "_".join(words), "_".join(words).upper(), "-".join(words).upper(),
            "".join(title), " ".join(title), "-".join(title), "".join(words),
            words[0] + "".join(title[1:])]


def main() -> None:
    if len(sys.argv) < 2 or not re.fullmatch(r"[a-z][a-z0-9-]*", sys.argv[1]):
        sys.exit("usage: rename.py <new-name> [<old-name> [<path>...]]  (lowercase letters, digits, dashes)")
    new = sys.argv[1]
    old = sys.argv[2] if len(sys.argv) > 2 else "rattle-anything"
    only = sys.argv[3:]
    pairs = list(zip(forms(old), forms(new)))

    def rename(text: str) -> str:
        for before, after in pairs:
            text = text.replace(before, after)
        return text

    def outside_links(text: str) -> str:
        out, at = [], 0
        for link in UPSTREAM.finditer(text):
            out += [rename(text[at:link.start()]), link.group()]
            at = link.end()
        return "".join(out + [rename(text[at:])])

    files = [os.fsdecode(p) for p in subprocess.check_output(["git", "ls-files", "-z", "--", *only]).split(b"\0") if p]
    for path in files:
        if path in KEEP_FILES or os.path.islink(path):
            continue
        try:
            with open(path, encoding="utf-8", newline="") as f:
                text = f.read()
        except (UnicodeDecodeError, FileNotFoundError):
            continue
        if (updated := outside_links(text)) != text:
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(updated)
    for path in [] if only else files:
        target = rename(path)
        if target != path and os.path.exists(path):
            os.makedirs(os.path.dirname(target) or ".", exist_ok=True)
            subprocess.check_call(["git", "mv", path, target])
    print(f"Renamed {old} to {new}. Review with `git diff`, then `cargo test`.")


if __name__ == "__main__":
    main()
