"""Check Cargo example registrations without compiling Bevy (Python 3.11+).

Run python3 tools/ci/check_examples.py from any directory.
"""

from collections import Counter
from pathlib import Path
import tomllib


def errors(root, manifest):
    examples = manifest["example"]
    if not examples:
        yield "no registered examples"
    counts = Counter(item["name"] for item in examples)
    for name, count in counts.items():
        if count > 1:
            yield f"{name} registered {count} times"
    for item in examples:
        name = item["name"]
        source = item.get("path", f"examples/{name}.rs")
        if not (root / source).is_file():
            yield f"{name} missing source {source}"
        for feature in item.get("required-features", []):
            if feature not in manifest["features"] and feature not in manifest["dependencies"]:
                yield f"{name} unknown required feature {feature}"
    for name in manifest["package"]["metadata"]["example"]:
        if name not in counts:
            yield f"{name} has metadata without a registered example"


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    with (root / "Cargo.toml").open("rb") as file:
        manifest = tomllib.load(file)
    problems = list(errors(root, manifest))
    if problems:
        raise SystemExit("\n".join(problems))
    print(f"Checked {len(manifest['example'])} registered examples")
