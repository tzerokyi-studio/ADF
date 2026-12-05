"""Test-only paired observer; native candidate receives no source verdict."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]


def canonical(rows):
    return sorted((row["state"], tuple(row["left"]), tuple(row["right"])) for row in rows)


def candidate(binary, data, elf=None):
    lines = []
    for side, name in enumerate(("left", "right")):
        for row in data[name]:
            fields = [str(side), row["identity"].encode().hex()]
            if elf is None:
                fields += [row["architecture"] or "-",
                           ",".join(map(str, row["range_lengths"])) if row["range_lengths"] is not None else "-",
                           ",".join(row["observed"]) if row["observed"] is not None else "-"]
            lines.append("\t".join(fields))
    args = [str(binary)]
    if elf is not None:
        args += ["--elf", *map(str, elf)]
    run = subprocess.run(args, input="\n".join(lines), text=True,
                         capture_output=True, check=True, timeout=30,
                         env={"PATH": os.defpath, "LC_ALL": "C"})
    result = []
    for line in run.stdout.splitlines():
        state, left, right = line.split("\t")
        def ids(value):
            return [bytes.fromhex(x).decode() for x in value.split(",")] if value else []
        result.append({"state": state, "left": ids(left), "right": ids(right)})
    return result


def compare(log, binary, elf):
    prefix = "ADF_BODY_PARITY_INPUT "
    records = [json.loads(line[len(prefix):]) for line in log.splitlines()
               if line.startswith(prefix)]
    expected_ids = {"complete-duplicates-and-differences", "missing-observations",
                    "stripped-complete-rename"}
    if len(records) != len(expected_ids) or {r["id"] for r in records} != expected_ids:
        raise ValueError("missing or duplicate original paired observations")
    for record in records:
        if not re.fullmatch(r"ev_[0-9a-f]{64}", record["source_evidence"]):
            raise ValueError("missing original evidence identity")
        actual = candidate(binary, record["input"])
        if canonical(actual) != canonical(record["expected"]):
            raise AssertionError(f'{record["id"]}: source={record["expected"]}, candidate={actual}')
        print("ADF_RUST_BODY_PARITY_PASS", record["id"], record["source_evidence"],
              json.dumps(actual, sort_keys=True))
        if record["id"] == "complete-duplicates-and-differences":
            from hashlib import sha256
            before = [sha256(path.read_bytes()).hexdigest() for path in elf]
            file_actual = candidate(binary, record["input"], elf)
            assert canonical(file_actual) == canonical(record["expected"]), file_actual
            assert before == [sha256(path.read_bytes()).hexdigest() for path in elf]
            print("ADF_DIRECT_ELF_PARITY_PASS", record["source_evidence"],
                  json.dumps({"input_sha256": before, "relations": file_actual}, sort_keys=True))


if __name__ == "__main__":
    if len(sys.argv) != 5:
        raise SystemExit("usage: parity.py LOG NATIVE_FIXTURE LEFT_ELF RIGHT_ELF")
    compare(Path(sys.argv[1]).read_text(), Path(sys.argv[2]),
            [Path(sys.argv[3]), Path(sys.argv[4])])
