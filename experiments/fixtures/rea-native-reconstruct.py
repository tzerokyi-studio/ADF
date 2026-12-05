"""Fixture-only, fail-closed translation of the observed two-function grammar.

Consumes trusted, same-run REA records; does not authenticate arbitrary Evidence.
No original source, execution samples, eval, or general C-to-Rust translation.
"""
import copy
import hashlib
import json
import re
import sys
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def records(path, selected):
    require(path.stat().st_size <= 64 * 1024 * 1024, "record log too large")
    result = {}
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            if not line.startswith("REA_NATIVE_RECORD "):
                continue
            _, label, payload = line.split(" ", 2)
            if label not in selected:
                continue
            require(label not in result, "duplicate record")
            result[label] = json.loads(payload)
    require(set(result) == set(selected), "missing selected records")
    return result


def function_body(text, name):
    require(isinstance(text, str) and len(text) <= 4096, "pseudocode size")
    match = re.fullmatch(
        r"\s*(?:uint|int|undefined4)\s+" + re.escape(name)
        + r"\s*\(\s*(?:uint|int|undefined4)\s+([A-Za-z_]\w*)\s*\)\s*"
        + r"\{\s*(.*?)\s*\}\s*", text, re.DOTALL,
    )
    require(match is not None, "unsupported function declaration")
    return match.group(1), match.group(2)


def derive(data, digest):
    require(set(data) == {"layout", "exports", "root", "helper"}, "missing evidence")
    for label, item in data.items():
        require(re.fullmatch(r"ev_[0-9a-f]{64}", item["evidence_id"]), "invalid Evidence ID")
        require(item["subject"]["identity"]["sha256"] == digest, "artifact identity mismatch")
    require(len({v["evidence_id"] for v in data.values()}) == 4, "duplicate Evidence IDs")
    layout, exports = (data[k]["normalized_result"] for k in ("layout", "exports"))
    root, helper = (data[k]["normalized_result"] for k in ("root", "helper"))
    for label in ("root", "helper"):
        e = data[label]
        require(e["operation"] == "analyze_function", "wrong dossier operation")
        require(e["provider"]["id"] == "ghidra" and e["provider"]["version"] == "12.2", "wrong provider")
    require(data["root"]["analysis_profile"]["digest"] == data["helper"]["analysis_profile"]["digest"], "different analysis profile")
    require(data["root"]["analysis_profile"]["parameters"]["function_coordinate_context"]
            == data["helper"]["analysis_profile"]["parameters"]["function_coordinate_context"], "different coordinate context")
    root_proc, helper_proc = root["procedure"], helper["procedure"]
    require(root_proc["name"] == "adf_quote", "wrong public entry")
    require(root_proc["address"] != helper_proc["address"], "same function")
    require(helper_proc["symbol"]["source"] == "default", "helper was not recovered")
    require(any(x["address"] == helper_proc["address"] and x["name"] == helper_proc["name"]
                for x in root["callees"]), "missing outgoing call")
    require(any(x["address"] == root_proc["address"] for x in helper["callers"]), "missing incoming call")
    require(layout["artifact"]["sha256"] == exports["artifact"]["sha256"] == digest, "layout identity")
    require(exports["coverage"]["status"] == "complete", "export coverage")
    named = [x for x in exports["exports"] if x["name"] == root_proc["name"]]
    require(len(named) == 1 and int(named[0]["value"], 16) == int(root_proc["address"], 16), "export address mismatch")
    require(layout["runtime_load_base"] is None, "unexpected runtime base")
    sections = [s for s in layout["sections"] if s["name"]["display"] == ".text"]
    require(len(sections) == 1, "missing text section")
    start, size = (int(sections[0][k], 16) for k in ("address", "size"))
    require(all(start <= int(p["address"], 16) < start + size for p in (root_proc, helper_proc)), "address outside text")
    number = r"(0x[0-9a-fA-F]+|[0-9]+)"
    p, body = function_body(helper["pseudocode"], helper_proc["name"])
    match = re.fullmatch(
        r"return\s+\(\s*" + re.escape(p) + r"\s*\^\s*" + number
        + r"\s*\)\s*\+\s*" + number + r"\s*;", body,
    )
    require(match is not None, "unsupported helper expression")
    first, addition = (int(x, 0) for x in match.groups())
    p, body = function_body(root["pseudocode"], root_proc["name"])
    match = re.fullmatch(
        r"uint\s+(?P<local>[A-Za-z_]\w*)\s*;\s*(?P=local)\s*=\s*"
        + re.escape(helper_proc["name"]) + r"\s*\(\s*" + re.escape(p)
        + r"\s*\)\s*;\s*return\s+(?P=local)\s*\^\s*" + number + r"\s*;",
        body,
    )
    require(match is not None, "unsupported caller expression")
    final = int(match.group(2), 0)
    require(all(0 <= x <= 255 for x in (first, addition, final)), "constants outside fixture domain")
    return first, addition, final


def reject(data, digest):
    try:
        derive(data, digest)
    except (ValueError, KeyError, TypeError):
        return
    raise AssertionError("unsupported or incomplete evidence accepted")


def main():
    static, deep, authority, source, contract = map(Path, sys.argv[1:])
    digest = hashlib.sha256(authority.read_bytes()).hexdigest()
    data = records(static, {"layout", "exports"}) | records(deep, {"root", "helper"})
    first, addition, final = derive(data, digest)
    missing = copy.deepcopy(data)
    del missing["helper"]
    reject(missing, digest)
    changed = copy.deepcopy(data)
    changed["helper"]["normalized_result"]["pseudocode"] = changed["helper"]["normalized_result"]["pseudocode"].replace("^", "/")
    reject(changed, digest)
    wrong = copy.deepcopy(data)
    wrong["root"]["subject"]["identity"]["sha256"] = "0" * 64
    reject(wrong, digest)
    disconnected = copy.deepcopy(data)
    disconnected["root"]["normalized_result"]["callees"] = []
    reject(disconnected, digest)
    code = (
        "fn quote(x: u32) -> u32 {\n"
        f"    (x ^ {first}u32).wrapping_add({addition}u32) ^ {final}u32\n"
        "}\n"
        "fn main() {\n"
        "    match std::env::args().nth(1).and_then(|s| s.parse::<u8>().ok()) {\n"
        '        Some(n) => println!("{}", quote(u32::from(n))),\n'
        "        None => std::process::exit(2),\n"
        "    }\n"
        "}\n"
    )
    with source.open("x", encoding="utf-8") as out:
        out.write(code)
    with contract.open("x", encoding="utf-8") as out:
        out.write("\t".join([digest, data["root"]["evidence_id"], data["helper"]["evidence_id"],
                             hashlib.sha256(code.encode()).hexdigest()]) + "\n")
    print("REA_NATIVE_DERIVE_PASS", json.dumps({"constants": [first, addition, final],
          "root": data["root"]["evidence_id"], "helper": data["helper"]["evidence_id"],
          "negative_controls": 4}))


if __name__ == "__main__":
    main()
