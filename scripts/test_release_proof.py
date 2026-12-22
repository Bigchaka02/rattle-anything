"""Offline negative controls for the published download check."""

import hashlib
from pathlib import Path
import runpy
import tempfile
import unittest

proof = runpy.run_path(str(Path(__file__).with_name("release-proof.py")))


class ReleaseProof(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.folder = Path(directory.name)
        tag = "v1.2.3"
        self.assets = []
        self.release = dict(assets=self.assets, tag_name=tag, draft=False, prerelease=False)
        files = list(proof["inventory"](tag))
        sums = []
        for name in files:
            data = name.encode()
            (self.folder / name).write_bytes(data)
            sums.append(f"{hashlib.sha256(data).hexdigest()}  {name}\n")
        self.sums = self.folder / "SHA256SUMS"
        self.sums.write_bytes("".join(sums).encode())
        for name in files + ["SHA256SUMS"]:
            data = (self.folder / name).read_bytes()
            digest = hashlib.sha256(data).hexdigest()
            self.assets.append(dict(name=name, state="uploaded", size=len(data), digest=f"sha256:{digest}"))
        self.assertEqual(len(proof["verify"](self.release, self.folder)), 7)

    def test_replaced_bytes_even_at_the_same_length(self):
        file = self.folder / self.assets[0]["name"]
        file.write_bytes(b"x" * file.stat().st_size)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            proof["verify"](self.release, self.folder)

    def test_repeated_manifest_line(self):
        with self.sums.open("ab") as file:
            file.write(self.sums.read_bytes().splitlines(keepends=True)[0])
        with self.assertRaisesRegex(ValueError, "repeated"):
            proof["verify"](self.release, self.folder)

    def test_missing_archive(self):
        self.assets.pop(0)
        with self.assertRaisesRegex(ValueError, "inventory"):
            proof["verify"](self.release, self.folder)

    def test_wrong_archive_digest_in_an_otherwise_valid_manifest(self):
        archive = self.assets[0]
        contents = self.sums.read_bytes().replace(
            archive["digest"][7:].encode(), b"0" * 64, 1
        )
        self.sums.write_bytes(contents)
        self.assets[-1].update(
            size=len(contents), digest="sha256:" + hashlib.sha256(contents).hexdigest()
        )
        with self.assertRaises(ValueError) as error:
            proof["verify"](self.release, self.folder)
        self.assertEqual(str(error.exception), f"SHA-256 mismatch for {archive['name']}")

    def test_replaced_manifest_digest(self):
        self.assets[-1]["digest"] = "sha256:" + "0" * 64
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            proof["verify"](self.release, self.folder)


if __name__ == "__main__":
    unittest.main()
