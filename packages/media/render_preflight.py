"""Scoped preflights for existing renderer/provider contracts, not execution."""
from fractions import Fraction
from graphlib import CycleError, TopologicalSorter


def comfy_api_graph(workflow, classes):
    """API prompt nodes and independently observed class contracts.

    classes maps class_type to {inputs: {name: "link"|"literal"|"either"},
    outputs: nonnegative int}. Unknown classes, inputs or ambiguous array
    values never pass. No credential scan, schema discovery or execution.
    """
    if not isinstance(workflow, dict) or not isinstance(classes, dict):
        raise ValueError("API graph and class contracts required")
    if not workflow:
        raise ValueError("nonempty graph required")
    if any(not isinstance(k, str) or not k.strip() for k in workflow):
        raise ValueError("unique string node IDs required")
    for name, contract in classes.items():
        if (not isinstance(name, str) or not name
                or not isinstance(contract, dict)
                or not isinstance(contract.get("inputs"), dict)
                or any(not isinstance(k, str) or v not in ("link", "literal", "either")
                       for k, v in contract["inputs"].items())
                or type(contract.get("outputs")) is not int or contract["outputs"] < 0):
            raise ValueError("invalid observed class contract")
    errors, unknown, edges = [], [], []
    deps = {k: set() for k in workflow}
    for key, node in workflow.items():
        if (not isinstance(node, dict) or not isinstance(node.get("class_type"), str)
                or not isinstance(node.get("inputs"), dict)):
            errors.append((key, "invalid_node"))
            continue
        contract = classes.get(node["class_type"])
        if contract is None:
            unknown.append((key, "class_contract"))
            continue
        for name, value in node["inputs"].items():
            mode = contract["inputs"].get(name)
            if mode not in ("link", "literal", "either"):
                unknown.append((key, name, "input_contract"))
                continue
            if mode == "literal":
                continue
            shape = (isinstance(value, list) and len(value) == 2
                     and isinstance(value[0], str) and type(value[1]) is int)
            if mode == "either" and isinstance(value, list):
                unknown.append((key, name, "ambiguous_array"))
                continue
            if mode == "either":
                continue
            if not shape or value[1] < 0:
                errors.append((key, name, "link_shape"))
                continue
            src, port = value
            if src not in workflow:
                errors.append((key, name, "dangling_link"))
                continue
            deps[key].add(src)
            edges.append((src, port, key, name))
            other = workflow[src]
            if not isinstance(other, dict):
                errors.append((key, name, "invalid_source"))
                continue
            other_class = other.get("class_type")
            outputs = classes.get(other_class, {}).get("outputs") if isinstance(other_class, str) else None
            if type(outputs) is not int or outputs < 0:
                unknown.append((key, name, "output_contract"))
            elif port >= outputs:
                errors.append((key, name, "output_index"))
    try:
        order = tuple(TopologicalSorter(deps).static_order())
    except CycleError:
        order = None
        errors.append(("", "cycle"))
    verdict = "FAIL" if errors else "UNKNOWN" if unknown else "PASS"
    return {"verdict": verdict, "errors": errors, "unknown": unknown,
            "edges": tuple(edges), "order": order if verdict == "PASS" else None}


def exact_clip_metadata(rows, fps, total_frames):
    """Accepted parser observations of timed elements in one output clock.

    Each row: unique id, start seconds, duration seconds, track, is_clip.
    None is missing observation; require track/clip where caller selected
    this scope. No HTML parsing, CSS/JS observation or nested-clock inference.
    """
    if (isinstance(fps, bool) or not isinstance(fps, (int, str, Fraction))
            or type(total_frames) is not int or total_frames <= 0):
        raise ValueError("exact frame clock required")
    rate = Fraction(fps)
    if rate <= 0:
        raise ValueError("positive frame rate required")
    errors, unknown, spans, seen = [], [], [], set()
    for key, start, duration, track, clip in rows:
        if not isinstance(key, str) or not key or key in seen:
            errors.append((str(key), "identity"))
            continue
        seen.add(key)
        if (clip is not None and clip is not True) or (track is not None and (type(track) is not int or track < 0)):
            errors.append((key, "clip_or_track"))
        elif clip is None or track is None:
            unknown.append((key, "clip_or_track"))
        if start is None or duration is None:
            unknown.append((key, "timing"))
            continue
        if any(isinstance(x, bool) or not isinstance(x, (int, str, Fraction))
               for x in (start, duration)):
            raise ValueError("exact time required")
        a, n = Fraction(start)*rate, Fraction(duration)*rate
        if a < 0 or n <= 0 or a+n > total_frames:
            errors.append((key, "extent"))
        elif a.denominator != 1 or n.denominator != 1:
            errors.append((key, "off_grid"))
        else:
            spans.append((key, int(a), int(a+n), track))
    if not seen:
        unknown.append(("", "empty_scope"))
    verdict = "FAIL" if errors else "UNKNOWN" if unknown else "PASS"
    return {"verdict": verdict, "errors": errors, "unknown": unknown,
            "spans": tuple(spans)}
