#!/usr/bin/env python3
"""Verify every advertised download and compare the install guide with the latest release."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

REPO = "Bigchaka02/rattle-anything"
GUIDE = Path(__file__).resolve().parents[1] / "docs/install.md"
START = "## Release evidence\n"
END = "## Package managers\n"


def inventory(tag):
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError("expected a stable vX.Y.Z tag")
    archives = {
        "macOS (Apple silicon)": "aarch64-apple-darwin.tar.gz",
        "macOS (Intel)": "x86_64-apple-darwin.tar.gz",
        "Linux (glibc, arm64)": "aarch64-unknown-linux-gnu.tar.gz",
        "Linux (glibc, x64)": "x86_64-unknown-linux-gnu.tar.gz",
        "Windows (x64)": "x86_64-pc-windows-msvc.zip",
    }
    names = {f"rattle-anything-{tag}-{target}": label for label, target in archives.items()}
    for arch in ("amd64", "arm64"):
        names[f"rattle-anything_{tag[1:]}-1_{arch}.deb"] = f"Debian / Ubuntu ({arch})"
    return names


def verify(release, folder):
    tag = release["tag_name"]
    expected = inventory(tag)
    assets = {asset["name"]: asset for asset in release["assets"]}
    if release["draft"] or release["prerelease"]:
        raise ValueError("expected a public stable release")
    if len(assets) != len(release["assets"]) or set(assets) != set(expected) | {"SHA256SUMS"}:
        raise ValueError(f"unexpected release inventory for {tag}: {sorted(assets)}")
    checksums = {}
    for line in (folder / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        digest, name = line.split("  ", 1)
        if not re.fullmatch(r"[0-9a-f]{64}", digest) or name in checksums:
            raise ValueError("invalid or repeated checksum")
        checksums[name] = digest
    if checksums.keys() != expected.keys():
        raise ValueError("checksum inventory differs from the advertised downloads")
    for name, asset in assets.items():
        path = folder / name
        if asset["state"] != "uploaded" or asset["size"] <= 0 or path.stat().st_size != asset["size"]:
            raise ValueError(f"incomplete asset {name}")
        with path.open("rb") as file:
            actual = hashlib.file_digest(file, "sha256").hexdigest()
        if asset["digest"] != f"sha256:{actual}" or (name in expected and checksums[name] != actual):
            raise ValueError(f"SHA-256 mismatch for {name}")
    return checksums


def section(release, checksums):
    tag = release["tag_name"]
    base = f"https://github.com/{REPO}/releases"
    downloads = f"{base}/download/{tag}"
    rows = [START, f"[{tag}]({base}/tag/{tag}) was published on {release['published_at'][:10]}. "
            f"All {len(checksums)} downloads below matched both the GitHub asset digests and "
            f"[SHA256SUMS]({downloads}/SHA256SUMS). This checks the files published for that tag. "
            "Runtime compatibility requires separate testing.\n",
            "| Platform | Download | SHA-256 prefix |",
            "| --- | --- | --- |"]
    for name, platform in inventory(tag).items():
        kind = "tar.gz" if name.endswith(".tar.gz") else name.rsplit(".", 1)[1]
        rows.append(f"| {platform} | [{kind}]({downloads}/{name}) | `{checksums[name][:12]}` |")
    rows.extend(["", "Compare the **full** SHA-256 of your download with the linked checksum file. "
                 "The prefixes above are for identification only.\n",
                 f"Checksum file SHA-256 · `{next(a['digest'][7:] for a in release['assets'] if a['name'] == 'SHA256SUMS')}`\n",
                 "From a checkout, run `python3 scripts/release-proof.py` with Python 3.11+ and the "
                 "authenticated GitHub CLI to check the latest stable release against this table. "
                 "After reviewing a new release, add `--update` to refresh the table.\n"])
    return "\n".join(rows) + "\n"


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("--update", action="store_true")
    update = args.parse_args().update
    release = json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/releases/latest"]))
    tag = release["tag_name"]
    names = inventory(tag)
    with tempfile.TemporaryDirectory() as dest:
        cmd = ["gh", "release", "download", tag, "--repo", REPO, "--dir", dest]
        for name in [*names, "SHA256SUMS"]:
            cmd.extend(["--pattern", name])
        subprocess.run(cmd, check=True)
        checksums = verify(release, Path(dest))
    guide = GUIDE.read_text(encoding="utf-8")
    if guide.count(START) != 1 or guide.count(END) != 1 or guide.index(START) >= guide.index(END):
        raise SystemExit("cannot locate release evidence in docs/install.md")
    current = guide[:guide.index(START)] + section(release, checksums) + guide[guide.index(END):]
    if guide != current:
        if not update:
            raise SystemExit(f"install guide differs from verified release {tag}. Review before --update")
        GUIDE.write_text(current, encoding="utf-8")
    print(f"{tag} verified {len(checksums)} downloads, SHA256SUMS and the install guide")


if __name__ == "__main__":
    main()
