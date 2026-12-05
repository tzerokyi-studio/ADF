"""MergeShot: next missing effect for a bound merge-and-retire mission.

Consumes trusted normalized observations, not raw provider replies. Does not
dispatch, authenticate evidence, grant authority, or schedule background work.
"""
import copy
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "verify"))
from mission_gate import project

OWNER = "transform.github-pr-delivery:merge-shot"
GATES = ("ci", "merged", "target_contains_merge", "source_retired")


def _sha(x):
    return isinstance(x, str) and re.fullmatch(r"[0-9a-f]{40}", x) is not None


def _text(x):
    return isinstance(x, str) and bool(x.strip())


def _advance(mission, observed):
    """Select only an unmet effect; actual host operations/permissions stay external.

    mission: repository, pr, base_ref, source_ref, head, base, retire_source.
    observed: bound PR, independently scoped CI receipt, target and source
    readbacks, deletion safety/authority. A missing value is never PASS.
    """
    gates = dict.fromkeys(GATES, "UNKNOWN")

    def result(status, reason, effect=None, **payload):
        _, decision, _ = project(gates, complete=True, ready=set())
        return dict(owner=OWNER, status=status, reason=reason,
                    gates=gates.copy(), close_allowed=decision == "CLOSE",
                    next_effect=effect, payload=payload)

    if not isinstance(mission, dict) or not isinstance(observed, dict):
        return result("BLOCKED", "unusable input")
    keys = ("repository", "base_ref", "source_ref")
    if (not all(_text(mission.get(k)) for k in keys)
            or not _sha(mission.get("head")) or not _sha(mission.get("base"))
            or type(mission.get("pr")) is not int or mission["pr"] <= 0
            or mission["base_ref"] == mission["source_ref"]
            or mission.get("retire_source") is not True):
        return result("BLOCKED", "exact merge-and-retire mission required")
    repo, num = mission["repository"], mission["pr"]
    head, base = mission["head"], mission["base"]
    src, dst = mission["source_ref"], mission["base_ref"]

    def scope_match(r):
        return isinstance(r, dict) and r.get("repository") == repo and r.get("pr") == num

    pr = observed.get("pr")
    if not scope_match(pr) or not _text(pr.get("evidence")):
        return result("ADVANCE", "current PR observation missing", "observe.github-pr-state")
    if (pr.get("head_repository") != repo or pr.get("source_ref") != src
            or pr.get("base_ref") != dst or pr.get("head") != head):
        return result("BLOCKED", "PR identity or head changed; rebind authorized scope")
    merged = pr.get("merged")
    if type(merged) is not bool:
        return result("ADVANCE", "merge state unknown", "observe.github-pr-state")
    if not merged and pr.get("base") != base:
        return result("BLOCKED", "base changed; rebind and reverify")
    ci = observed.get("ci")
    if not (scope_match(ci) and ci.get("head") == head and ci.get("base") == base
            and ci.get("coverage_complete") is True and _text(ci.get("evidence"))):
        return result("ADVANCE", "missing exact-head/base complete CI proof",
                      "observe.github-actions", repository=repo, pr=num,
                      head=head, base=base, recovery_event="unknown")
    verdict = ci.get("verdict")
    if verdict == "FAIL":
        gates["ci"] = "FAIL"
        if merged:
            return result("BLOCKED", "CI failed after merge; separately authorized recovery required")
        return result("REPAIR", "CI failed; diagnose actual job and return after repair",
                      "observe.github-actions", repository=repo, pr=num,
                      head=head, base=base, recovery_event="fail")
    if verdict != "PASS":
        return result("WAIT" if ci.get("running") is True else "ADVANCE",
                      "CI not passed", "observe.github-actions", repository=repo,
                      pr=num, head=head, base=base, recovery_event="unknown")
    gates["ci"] = "PASS"
    if not merged:
        if pr.get("state") != "open" or pr.get("draft") is not False:
            return result("BLOCKED", "PR closed or draft/unknown")
        if pr.get("mergeable") is not True:
            return result("REPAIR" if pr.get("mergeable") is False else "ADVANCE",
                          "mergeability not established", "observe.github-pr-state")
        if pr.get("policy_pass") is not True or pr.get("merge_authorized") is not True:
            return result("BLOCKED", "current policy or exact merge authority missing")
        return result("ADVANCE", "merge required", "transform.github-pr-delivery",
                      repository=repo, pr=num, expected_head=head, reviewed_base=base)

    merge = pr.get("merge_commit")
    if not _sha(merge):
        return result("ADVANCE", "merged commit identity missing", "observe.github-pr-state")
    landed = observed.get("landed")
    if not (scope_match(landed) and landed.get("merge_commit") == merge
            and _text(landed.get("evidence"))
            and landed.get("method") in ("squash", "merge")
            and isinstance(landed.get("parents"), list)
            and all(_sha(p) for p in landed["parents"])):
        return result("ADVANCE", "actual landing parent proof missing", "observe.github-repository")
    parents = landed["parents"]
    expected = [base] if landed["method"] == "squash" else [base, head]
    if parents != expected:
        return result("BLOCKED", "actual landing differs from reviewed base/head; reverify integration")
    gates["merged"] = "PASS"
    target = observed.get("target")
    if not (scope_match(target) and target.get("ref") == dst
            and target.get("merge_commit") == merge and _sha(target.get("head"))
            and _text(target.get("evidence")) and target.get("contains_merge") is True):
        return result("ADVANCE", "current target containment not established", "observe.github-repository")
    gates["target_contains_merge"] = "PASS"
    source = observed.get("source")
    if not (scope_match(source) and source.get("ref") == src and _text(source.get("evidence"))):
        return result("ADVANCE", "source ref readback missing", "observe.github-repository")
    if source.get("state") == "absent":
        gates["source_retired"] = "PASS"
        return result("CLOSE", "verified CI, merge, target and source absence")
    if source.get("state") != "present" or not _sha(source.get("head")):
        return result("ADVANCE", "source ref state unknown", "observe.github-repository")
    if source["head"] != head:
        return result("BLOCKED", "source advanced; preserve branch")
    safety = observed.get("retirement")
    retirement_scope = dict(repository=repo, pr=num, ref=src, expected_head=head)
    if not (scope_match(safety) and safety.get("ref") == src and safety.get("head") == head
            and _text(safety.get("evidence")) and safety.get("policy_complete") is True
            and safety.get("open_prs_complete") is True
            and _text(safety.get("default_ref"))
            and isinstance(safety.get("protected_refs"), list)
            and isinstance(safety.get("open_pr_refs"), list)
            and all(_text(x) for x in safety["protected_refs"] + safety["open_pr_refs"])):
        return result("ADVANCE", "retirement policy/dependency observations missing",
                      "observe.github-repository", operation="retirement-preflight",
                      **retirement_scope)
    if src == safety["default_ref"] or src in safety["protected_refs"] or src in safety["open_pr_refs"]:
        return result("BLOCKED", "source protected or still used by open PR")
    if safety.get("active_work_clear") is False:
        return result("BLOCKED", "source still has active work")
    if safety.get("active_work_clear") is not True:
        return result("ADVANCE", "active-work observation missing",
                      "preset.context-handoff", operation="retirement-preflight",
                      **retirement_scope)
    if safety.get("delete_authorized") is not True:
        return result("BLOCKED", "exact deletion authority missing")

    if safety.get("coordination_bound") is True and safety.get("atomic_lease") is True:
        return result("ADVANCE", "retire exact merged source; verify absence next",
                      "transform.github-remote-change", operation="delete-branch",
                      **retirement_scope)

    routes = safety.get("routes", {})
    if not isinstance(routes, dict):
        return result("BLOCKED", "unusable retirement route observations")
    for route, owner in (
        ("connector", "observe.github-repository"),
        ("local_git", "observe.git-remotes"),
        ("owner_runner", "preset.context-handoff"),
    ):
        entry = routes.get(route)
        bound = (scope_match(entry) and entry.get("ref") == src
                 and entry.get("head") == head and _text(entry.get("evidence")))
        if bound and entry.get("state") in ("UNAVAILABLE", "ROUTE_DENIED"):
            continue
        if (bound and entry.get("state") == "READY"
                and entry.get("authorized") is True
                and entry.get("atomic_lease") is True
                and entry.get("coordination_bound") is True):
            return result("ADVANCE", "retire exact merged source on verified alternative",
                          "transform.github-remote-change", operation="delete-branch",
                          route=route, **retirement_scope)
        return result("RECOVER", "resolve missing exact deletion provider",
                      owner, operation="resolve-retirement-route", route=route,
                      required_effect="transform.github-remote-change",
                      recovery_event="external_blocker", **retirement_scope)
    return result("BLOCKED", "all scoped retirement routes observed unavailable or denied")


def advance(mission, observed, *, perform=None, max_steps=None):
    """Single transition by default; optionally follow it with a trusted host.

    perform(decision, mission, observed) executes/observes exactly the selected
    owner under actual host grants and returns fresh normalized mission and
    observed dictionaries. It may wait for the bound run within its own budget.
    It is not an arbitrary command dispatcher. An exact head/base rebind
    requires explicit trusted rebind_authorized=True on the returned state.
    The bounded host loop stops only at closure, a selected terminal blocker,
    an unresolved/no-progress return, or its explicit step budget.
    """
    if perform is None:
        return _advance(mission, observed)
    if not callable(perform) or type(max_steps) is not int or max_steps <= 0:
        raise ValueError("trusted host callback and positive step budget required")
    mission, observed = copy.deepcopy(mission), copy.deepcopy(observed)

    def partial(decision, reason, step):
        current = copy.deepcopy(observed)
        if decision["next_effect"] == "transform.github-pr-delivery":
            current.pop("pr", None)
        elif decision["payload"].get("operation") == "delete-branch":
            current.pop("source", None)
        resumed = _advance(mission, current)
        return resumed | dict(status="PARTIAL", reason=reason,
                              mission=mission, observed=current, steps=step)

    for step in range(max_steps + 1):
        decision = _advance(mission, observed)
        if decision["close_allowed"] or decision["next_effect"] is None:
            return decision | dict(mission=mission, observed=observed, steps=step)
        if step == max_steps:
            return decision | dict(status="PARTIAL", reason="host step budget exhausted",
                                   mission=mission, observed=observed, steps=step)
        try:
            updated = perform(copy.deepcopy(decision), copy.deepcopy(mission),
                              copy.deepcopy(observed))
        except Exception:
            return partial(decision, "host effect response lost; reobserve before retry", step + 1)
        if not isinstance(updated, dict) or not isinstance(updated.get("mission"), dict) or not isinstance(updated.get("observed"), dict):
            return partial(decision, "host observation unavailable", step + 1)
        m, o = updated["mission"], updated["observed"]
        fixed = ("repository", "pr", "base_ref", "source_ref", "retire_source")
        changed = any(m.get(k) != mission.get(k) for k in ("head", "base"))
        if (any(m.get(k) != mission.get(k) for k in fixed)
                or (changed and updated.get("rebind_authorized") is not True)):
            return decision | dict(status="BLOCKED", reason="unbound mission change",
                                   mission=mission, observed=observed, steps=step)
        if m == mission and o == observed:
            if decision["status"] == "WAIT":
                return decision | dict(mission=mission, observed=observed, steps=step + 1)
            return partial(decision, "no new observation; reobserve before retry", step + 1)
        mission, observed = copy.deepcopy(m), copy.deepcopy(o)


if __name__ == "__main__":
    state = json.load(sys.stdin)
    print(json.dumps(advance(state["mission"], state["observed"])))
