"""Run a Bevy simulation as durable Smithers workflow steps, offline.

Usage: python3 verify.py --smithers PATH [--work DIR] [--repeat N] [--any-smithers]

PATH is a smithers-blood source tree. Blood 0.0.19, Clang and the development
library of SQLite 3.42 or newer must be installed. Each stage fetches the YAML package that
Smithers locks unless Blood has it cached. The workflows themselves use no network.
"""
import argparse
import copy
from hashlib import sha256
import json
import math
from pathlib import Path
import re
import shutil
import sqlite3
import statistics
import subprocess
import tempfile
import time

HERE = Path(__file__).resolve().parent
PORT = HERE.parents[1]
FLOW = "ArenaCheck"
FRAMES = 33
CUT = 14  # 150 ms into a step, so a resume that drops the remainder runs one step fewer
# smithers-blood 8f5172530837a824ba751fb562eb23f871209d3a
SMITHERS_SOURCE = "24020fb9fe9629f52258258b548ccf9b16543707bc360e503f5e703d69541d96"
MISMATCH = {"_tag": "SceneRejected", "reason": "digest_mismatch"}


def source_digest(root):
    """Hash the files the stage copies, independent of checkout metadata."""
    digest = sha256()
    files = [root / "package.blood", root / "package.lock", *(root / "src").rglob("*.blood")]
    for path in sorted(files, key=lambda item: item.relative_to(root).as_posix()):
        body = path.read_bytes()
        digest.update(f"{path.relative_to(root).as_posix()}\0{len(body)}\0".encode() + body)
    return digest.hexdigest()


def stage(root, smithers, edit=None):
    """Give the integration its own workspace so the engine never depends on Smithers."""
    toolchain = re.search(r'toolchain: "([^"]+)"', (PORT / "workspace.blood").read_text())[1]
    installed = subprocess.run(["blood", "--version"], capture_output=True, text=True, check=True).stdout.split()[1]
    assert installed == toolchain, f"the port pins Blood {toolchain}, found {installed}"
    shutil.copytree(PORT / "engine", root / "engine")
    shutil.copytree(HERE, root / "integrations/smithers", ignore=shutil.ignore_patterns("*.py", "__pycache__"))
    (root / "smithers").mkdir()
    shutil.copytree(smithers / "src", root / "smithers/src")
    shutil.copy(smithers / "package.blood", root / "smithers")
    shutil.copy(smithers / "package.lock", root)
    (root / "workspace.blood").write_text(
        f'Workspace {{\n    toolchain: "{toolchain}"\n    members: ["engine", "smithers", "integrations/smithers"]\n}}\n')
    # A clean machine has no copy of the packages that package.lock pins.
    subprocess.run(["blood", "pkg", "fetch"], cwd=root, check=True)
    if edit:
        path, before, after = edit
        text = (root / path).read_text()
        assert text.count(before) == 1, f"{path} no longer contains the edited line"
        (root / path).write_text(text.replace(before, after))
    return root


def build(root, entry, output, *flags):
    subprocess.run(["blood", "build", entry, *flags, "-o", str(output)], cwd=root, check=True, stdout=subprocess.DEVNULL)
    return output


def call(args, data=None, *, error=None):
    done = subprocess.run([str(arg) for arg in args], input=None if data is None else json.dumps(data).encode(),
                          capture_output=True, timeout=60)
    if error is not None:
        assert done.returncode == 1 and not done.stdout and done.stderr.decode() == error + "\n", done
        return None
    assert done.returncode == 0 and not done.stderr, done
    return json.loads(done.stdout)


class Pair:
    """The Bevy action host next to an unmodified Smithers command."""

    def __init__(self, host, cli):
        self.host, self.cli = host, cli
        self.contracts = {row["action"]: row for row in call([host, "contracts"])}

    def database(self, folder, name="state.sqlite"):
        path = Path(folder) / name
        call([self.cli, "database", "migrate", "--state", path, "--json"])
        return path

    def run(self, db, run, definition=None, *, host=None, error=None):
        request = {"runId": run, "hostId": "arena"}
        if definition is not None:
            request["definition"] = definition
        return call([host or self.host, "workflow", db], request, error=error)

    def plan(self, contracts=None):
        """Author, compile and lower the flow with the Smithers command."""
        contracts = contracts or self.contracts

        def node(id_, action, payload, *sources):
            return {"id": id_, "kind": "step", "priority": 0,
                    "material": {"version": "flows/key-material/v2", "kind": "sealed", "layers": [], "capabilities": [],
                                 "inputs": [{"_tag": "Literal", "value": payload},
                                            *({"_tag": "Ref", "from": source, "path": []} for source in sources)],
                                 "body": {"_tag": "ActionCall", "action": action, "tier": "sealed",
                                          "declaration": contracts[action]["declaration"]}},
                    "effects": {"reads": [], "writes": [], "boundaryMode": "expected"}}

        def slot(index):
            return {"_tag": "PlannedInput", "input": index, "path": []}

        draft = {"planId": "arena", "flow": FLOW, "nodes": [
            node("whole", "bevy/advance", {"frames": FRAMES}),
            node("first", "bevy/advance", {"frames": CUT}),
            node("second", "bevy/advance", {"frames": FRAMES - CUT, "checkpoint": slot(0)}, "first"),
            node("root", "bevy/compare", {"actual": slot(0), "expected": slot(1)}, "second", "whole"),
        ]}
        return call([self.cli, "plan", "workflow"], call([self.cli, "plan", "compile"], draft))["definition"]


def outputs(result):
    return {row["id"]: row["value"] for row in result["outputs"]}


def reseal(ron):
    return {"ron": ron, "sha256": sha256(ron.encode()).hexdigest()}


def single(action, payload):
    return {"name": FLOW, "steps": [{"node": {"id": "only", "kind": "step", "priority": 0, "dependsOn": []},
                                      "action": action, "input": payload}]}


def rows(db, query, *values):
    with sqlite3.connect(db) as reader:
        return reader.execute(query, values).fetchall()


def expect_failure(result, step, error):
    """Smithers stores an action's typed error inside its Cause envelope."""
    cause = {"reasons": [{"_tag": "Fail", "error": error}]}
    assert result["status"] == "failed", result
    assert (result["failedStep"], result["cause"]) == (step, cause), (result["failedStep"], result["cause"])


def parked(plan):
    """Wait for an outside signal between the two halves of the split run."""
    definition = copy.deepcopy(plan)
    steps = {step["node"]["id"]: step for step in definition["steps"]}
    gate = {"node": {"id": "gate", "kind": "step", "priority": 0, "dependsOn": ["first"]},
            "action": "system/wait-for", "input": {"name": "resume"}}
    steps["second"]["node"]["dependsOn"].append("gate")
    definition["steps"] = [steps["whole"], steps["first"], gate, steps["second"], steps["root"]]
    return definition


def signal(pair, db, token):
    done = call([pair.cli, "deferred", "signal", "--state", db, "--json"], {"token": token, "value": None})
    assert done["_tag"] == "Completed", done


def check_success(pair, folder):
    db = pair.database(folder)
    plan = pair.plan()
    for step in plan["steps"]:
        contract = pair.contracts[step["action"]]
        assert step["importedContract"] == {"version": contract["version"], "digest": contract["digest"]}
    result = pair.run(db, "split", plan)
    assert result["status"] == "completed", result
    values = outputs(result)
    assert values["second"] == values["whole"] and values["root"] == values["whole"]["sha256"]
    assert values["whole"] == reseal(values["whole"]["ron"])
    # Recompute the world without either project: the same IEEE additions in Python.
    ticks = FRAMES * 100 // 250
    assert f"steps: {ticks}," in values["whole"]["ron"] and f"frames: {FRAMES}," in values["whole"]["ron"]
    want = []
    # A saved scene lists the highest entity ID first.
    for start, speed in ((8.0, 0.0), (1.5, -0.7), (0.0, 0.1)):
        for _ in range(ticks):
            start += speed * 0.25
        want.append(start)
    got = [float(text) for text in re.findall(r'"arena::Position": \(\s+x: ([^,]+),', values["whole"]["ron"])]
    assert got == want and all(map(math.isfinite, got)), (got, want)
    # A second process returns the recorded result and starts no new attempt.
    attempts = rows(db, "SELECT step_key_digest, attempt, state, started_at_ms FROM flows_attempts ORDER BY 1")
    assert len(attempts) == 4 and {row[1:3] for row in attempts} == {(1, "succeeded")}
    assert pair.run(db, "split") == result
    assert rows(db, "SELECT step_key_digest, attempt, state, started_at_ms FROM flows_attempts ORDER BY 1") == attempts
    print(f"success: {FRAMES} frames match {CUT}+{FRAMES - CUT}, the Python oracle and the replayed record")
    return plan, values


def check_resume(pair, folder, plan, values):
    db = pair.database(folder, "resume.sqlite")
    waiting = pair.run(db, "gated", parked(plan))
    assert waiting["status"] == "suspended" and set(outputs(waiting)) == {"whole", "first"}, waiting
    # Smithers renews a lease by starting the host's own executable, so the
    # host has to answer exactly as the Smithers command does.
    for run, reply in (("gated", "FenceLost"), ("absent", "NotFound")):
        lease = {"path": str(db), "run_id": run, "reconfirm": True, "owner": {"hostId": "arena", "pid": 1, "nonce": "other"}}
        assert call([pair.host, "workflow-pulse"], lease) == call([pair.cli, "workflow-pulse"], lease) == reply
    signal(pair, db, waiting["waitingToken"])
    result = pair.run(db, "gated")
    assert result["status"] == "completed" and outputs(result)["root"] == values["root"]
    print("resume: a new process continued from the stored checkpoint to the same world")


def check_wrong_data(pair, folder, plan, values):
    """Alter the stored first half while the run is parked, then resume."""
    good = values["first"]["ron"]
    moved = re.sub(r'("arena::Position": \(\s+x: )[^,]+', r"\g<1>0.5", good, count=1)
    alien = good.replace('"arena::Name": (', '"arena::Shield": (\n          strength: 3,\n        ),\n        "arena::Name": (', 1)
    assert moved != good and alien != good
    cases = [
        ("altered", {**values["first"], "ron": moved}, "second", MISMATCH),
        ("resealed", reseal(moved), "root", {"_tag": "SceneDiverged", "reason": "3v0 arena.Position"}),
        ("alien", reseal(alien), "second", {"_tag": "SceneRejected", "reason": "unregistered_type arena::Shield"}),
        ("truncated", reseal(good[:-1]), "second", {"_tag": "SceneRejected", "reason": "syntax"}),
        ("rewound", reseal(good.replace(f"frames: {CUT}", f"frames: {CUT + 9}")), "second",
         {"_tag": "SceneRejected", "reason": "invalid_clock"}),
    ]
    for run, stored, step, cause in cases:
        db = pair.database(folder, f"{run}.sqlite")
        token = pair.run(db, run, parked(plan))["waitingToken"]
        with sqlite3.connect(db) as writer:
            changed = writer.execute("UPDATE flows_attempts SET outcome_json = ? WHERE outcome_json = ?", (
                json.dumps(stored, ensure_ascii=False), rows(db, """SELECT outcome_json FROM flows_attempts
                    WHERE json_extract(outcome_json, '$.sha256') = ?""", values["first"]["sha256"])[0][0]))
            assert changed.rowcount == 1
        signal(pair, db, token)
        expect_failure(pair.run(db, run), step, cause)
    db = pair.database(folder, "inputs.sqlite")
    for index, (action, payload, reason) in enumerate([
        ("bevy/advance", {"frames": 10001}, "frames"), ("bevy/advance", {"frames": -1}, "shape"),
        ("bevy/advance", {"frames": 1, "speed": 2}, "shape"), ("bevy/compare", {"expected": values["whole"]}, "shape"),
        ("bevy/advance", {"frames": 1, "checkpoint": None}, "shape"),
    ]):
        expect_failure(pair.run(db, f"input-{index}", single(action, payload)), "only",
                       {"_tag": "InvalidInput", "reason": reason})
    print("wrong data: 4 changed checkpoints and 5 inputs refused, 1 resealed checkpoint caught by the comparison")


def check_plan_drift(pair, folder, plan):
    """Plans pinned to another release stop before a run exists."""
    db = pair.database(folder, "drift.sqlite")
    older = copy.deepcopy(pair.contracts)
    for row in older.values():
        row["declaration"]["implementationVersion"] = "1+scene.0000000000000000"
    pair.run(db, "older", pair.plan(older), error="action_contract_mismatch")
    reshaped = copy.deepcopy(pair.contracts)
    reshaped["bevy/advance"]["declaration"]["success"]["schema"]["required"].append("frames")
    pair.run(db, "reshaped", pair.plan(reshaped), error="action_contract_mismatch")
    # The stock Smithers command does not know the Bevy actions.
    request = {"runId": "stock", "hostId": "arena", "definition": plan}
    call([pair.cli, "workflow-example", db, folder], request, error="unknown_action")
    assert rows(db, "SELECT count(*) FROM flows_runs") == [(0,)]
    print("plan drift: older version, changed schema and a host without Bevy were refused before admission")


def check_engine_drift(pair, drifted, folder, values, plan):
    """An engine change that still compiles must not continue an old run."""
    for action, row in pair.contracts.items():
        assert drifted.contracts[action]["version"] != row["version"]
    ten = single("bevy/advance", {"frames": 10})
    db = pair.database(folder, "engine.sqlite")
    assert outputs(drifted.run(db, "edited", ten)) != outputs(pair.run(db, "original", ten))
    # A lowered plan pins the contract. A definition without one still has the
    # action version in its stored run key.
    unpinned = copy.deepcopy(plan)
    for step in unpinned["steps"]:
        del step["importedContract"]
    for run, definition, error in (("pinned", plan, "action_contract_mismatch"), ("unpinned", unpinned, "plan_changed")):
        waiting = pair.run(db, run, parked(definition))
        signal(pair, db, waiting["waitingToken"])
        before = rows(db, "SELECT * FROM flows_attempts WHERE run_id = ? ORDER BY step_key_digest", run)
        drifted.run(db, run, error=error)
        assert rows(db, "SELECT * FROM flows_attempts WHERE run_id = ? ORDER BY step_key_digest", run) == before
        assert outputs(pair.run(db, run))["root"] == values["root"]
    print("engine drift: the edited engine was refused with and without a pinned contract, then the original finished")


def measure(pair, folder, plan, count):
    """Repeat the flow from empty databases, at several concurrency limits."""
    digests, seconds = set(), []
    for index in range(count):
        definition = {**plan, "concurrency": {"steps": 1 + index % 4}}
        db = pair.database(folder, f"repeat-{index}.sqlite")
        started = time.perf_counter()
        result = pair.run(db, f"repeat-{index}", definition)
        seconds.append(time.perf_counter() - started)
        assert result["status"] == "completed", result
        digests.add(sha256(json.dumps(outputs(result), sort_keys=True).encode()).hexdigest())
    assert len(digests) == 1, digests
    print(f"reproducibility: {count} runs, 1 distinct output digest {digests.pop()}, "
          f"median {statistics.median(seconds) * 1000:.0f} ms, max {max(seconds) * 1000:.0f} ms")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--smithers", type=Path, required=True)
    parser.add_argument("--work", type=Path, help="keep the staged workspaces and binaries here")
    parser.add_argument("--repeat", type=int, default=20)
    parser.add_argument("--any-smithers", action="store_true", help="try a revision other than the pinned one")
    options = parser.parse_args()
    smithers = options.smithers.resolve()
    found = source_digest(smithers)
    if found != SMITHERS_SOURCE and not options.any_smithers:
        raise SystemExit(f"smithers-blood source changed: expected {SMITHERS_SOURCE}, found {found}")

    with tempfile.TemporaryDirectory(prefix="bevy-smithers-") as scratch:
        work = (options.work or Path(scratch) / "work").resolve()
        work.mkdir(parents=True)
        root = stage(work / "stage", smithers)
        subprocess.run(["blood", "check"], cwd=root, check=True)
        subprocess.run(["blood", "test", "integrations/smithers"], cwd=root, check=True)
        cli = build(root, "smithers.main", work / "smithers-blood")
        pair = Pair(build(root, "bevy_smithers.main", work / "bevy-smithers"), cli)
        # A one-character change to the fixed clock: an exact step no longer runs.
        edited = stage(work / "edited", smithers, ("engine/clocks.blood",
                       "if t.context.overstep < step { return false }", "if t.context.overstep <= step { return false }"))
        drifted = Pair(build(edited, "bevy_smithers.main", work / "bevy-smithers-edited"), cli)
        debug = Pair(build(root, "bevy_smithers.main", work / "bevy-smithers-debug", "--dev"), cli)
        assert debug.contracts == pair.contracts
        plan, values = check_success(pair, scratch)
        check_resume(pair, scratch, plan, values)
        check_wrong_data(pair, scratch, plan, values)
        check_plan_drift(pair, scratch, plan)
        check_engine_drift(pair, drifted, scratch, values, plan)
        measure(pair, scratch, plan, options.repeat)
        print(f"contract version {pair.contracts['bevy/advance']['version']}, identical in debug and release builds")


if __name__ == "__main__":
    main()
