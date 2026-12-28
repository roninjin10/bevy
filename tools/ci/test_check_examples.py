from pathlib import Path
from tempfile import TemporaryDirectory
import shutil
import subprocess
import sys
import tomllib
import unittest

from check_examples import errors


class ExampleChecks(unittest.TestCase):
    def test_reports_each_registration_issue_before_build(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "demo.rs").touch()
            item = {"name": "demo", "path": "demo.rs", "required-features": ["ui"]}
            manifest = {
                "example": [item],
                "features": {"ui": []},
                "dependencies": {},
                "package": {"metadata": {"example": {"demo": {}}}},
            }
            self.assertEqual(list(errors(root, manifest)), [])
            manifest["example"].append(
                {"name": "demo", "path": "lost.rs", "required-features": ["old"]}
            )
            manifest["package"]["metadata"]["example"]["removed"] = {}
            self.assertCountEqual(list(errors(root, manifest)), [
                "demo registered 2 times",
                "demo missing source lost.rs",
                "demo unknown required feature old",
                "removed has metadata without a registered example",
            ])

    def test_getting_started_example_is_registered_without_extra_features(self):
        root = Path(__file__).resolve().parents[2]
        with (root / "Cargo.toml").open("rb") as source:
            manifest = tomllib.load(source)
        matches = [item for item in manifest["example"] if item["name"] == "breakout"]
        self.assertEqual(len(matches), 1)
        self.assertFalse(matches[0].get("required-features"))
        self.assertTrue((root / matches[0]["path"]).is_file())

    def test_cli_resolves_paths_from_script_and_rejects_missing_source(self):
        checker = Path(__file__).with_name("check_examples.py").resolve()
        with TemporaryDirectory() as directory:
            root = Path(directory)
            result = subprocess.run(
                [sys.executable, checker], cwd=root, check=True, capture_output=True, text=True
            )
            self.assertRegex(result.stdout, r"^Checked [1-9][0-9]* registered examples$")

            copy = root / "tools/ci/check_examples.py"
            copy.parent.mkdir(parents=True)
            shutil.copyfile(checker, copy)
            (root / "Cargo.toml").write_text(
                '[[example]]\nname = "demo"\n[package.metadata.example.demo]\n',
                encoding="utf8",
            )
            result = subprocess.run(
                [sys.executable, copy], cwd=root, capture_output=True, text=True
            )
            self.assertEqual(result.returncode, 1)
            self.assertEqual(result.stderr.strip(), "demo missing source examples/demo.rs")


if __name__ == "__main__":
    unittest.main()
