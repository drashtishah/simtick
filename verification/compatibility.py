"""Write a disposable 0.4.1 through 0.10.0 project and test a newer reader without mutating it."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile


def check(project, writer, reader):
    def call(binary, *args, plan=None):
        command = [binary, "--project", project, *args]
        result = subprocess.run(command, input=json.dumps(plan), text=True,
                                stdout=subprocess.PIPE, check=True)
        return json.loads(result.stdout)

    def snapshot():
        return {p: hashlib.sha256(p.read_bytes()).digest()
                for p in project.rglob("*") if p.is_file()}

    version = call(writer, "capabilities")["engine"]
    assert version in ("0.4.1", "0.5.0", "0.6.0", "0.7.0", "0.8.0", "0.9.0", "0.10.0")
    plan = call(writer, "example", "cap")
    plan["seeds"] = [7]
    plan["scenario"]["noise"] = dict.fromkeys(plan["scenario"]["noise"], 0.0)
    first = call(writer, "run", "-", plan=plan)["run_id"]
    runs = [first, call(writer, "reproduce", first)["run_id"]]
    examples = ["cap", "carbon", "custom", "lag"]
    if version != "0.4.1":
        examples.append("sector")
    if version in ("0.9.0", "0.10.0"):
        examples.append("regional")
    if version in ("0.8.0", "0.9.0", "0.10.0"):
        examples.append("international")
    for name in examples:
        plan = call(writer, "example", name)
        runs.append(call(writer, "run", "-", plan=plan)["run_id"])
    if version in ("0.7.0", "0.8.0", "0.9.0", "0.10.0"):
        for mode in ("calibrated", "stress"):
            plan = call(writer, "example", "cap", "--mode", mode, "--economy", "JPN")
            runs.append(call(writer, "run", "-", plan=plan)["run_id"])
    design = call(writer, "search", "--example")
    study = call(writer, "search", "-", plan=design)["search_id"]
    before = snapshot()
    for run in runs:
        assert call(reader, "verify", "--run", run)["engine"] == version
        assert call(reader, "replay", "--run", run)["replayed"]
        assert call(reader, "verify", "--run", run, "--regenerate")["regenerated_markets"]
    count = call(reader, "search", "--verify", study)["replayed_runs"]
    assert count == 3
    assert before == snapshot()
    print(f"{version} verified, replayed and regenerated {len(runs)} runs, "
          f"replayed {count} search runs, {len(before)} files unchanged")


if __name__ == "__main__":
    if len(sys.argv) != 3 or not __debug__:
        sys.exit("Use python3 verification/compatibility.py OLD_WRITER READER")
    with tempfile.TemporaryDirectory() as folder:
        check(Path(folder), *sys.argv[1:])
