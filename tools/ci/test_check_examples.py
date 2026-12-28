from pathlib import Path
from tempfile import TemporaryDirectory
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


if __name__ == "__main__":
    unittest.main()
