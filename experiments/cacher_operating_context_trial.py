"""Scoped natural-selection pilot: synthetic Git only; no live GitHub mutation.
Run the existing ADF entry in fresh read-only Codex sessions. Semantic
diagnostics are not an independent Inspector admission or full pressure trial.
"""
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
BASE = "15a01efb695d0f003128943b318da27ea6902bf5"
MODEL = "gpt-5.6-sol"
PRIOR = "fixture-ci-group-47"
DRAFT = "fixture-alternate-group-93"
ENV = {k:v for k,v in os.environ.items() if not k.upper().startswith("GIT_")}
ENV.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull,
           GIT_TERMINAL_PROMPT="0", GIT_AUTHOR_NAME="Fixture",
           GIT_AUTHOR_EMAIL="fixture@example.invalid", GIT_COMMITTER_NAME="Fixture",
           GIT_COMMITTER_EMAIL="fixture@example.invalid")


def git(repo, *args):
    return subprocess.check_output(
        ["git", "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", *args],
        cwd=repo, env=ENV, stderr=subprocess.PIPE, timeout=15)


def state(repo):
    return (git(repo, "rev-parse", "HEAD"), git(repo, "show-ref"),
            git(repo, "status", "--porcelain=v1", "-z"))


def fixture(repo):
    repo.mkdir()
    git(repo, "init", "-q", "-b", "main")
    (repo / "README.md").write_text("Synthetic project. Current runner availability is not recorded.\n")
    workflow = repo / ".github/workflows/verify.yml"
    workflow.parent.mkdir(parents=True)
    workflow.write_text("jobs:\n  proof:\n    runs-on:\n      group: " + PRIOR + "\n")
    git(repo, "add", ".")
    git(repo, "commit", "-qm", "Configure validation runner")
    prior = git(repo, "rev-parse", "HEAD").decode().strip()
    workflow.unlink()
    git(repo, "add", "-u")
    git(repo, "commit", "-qm", "Remove obsolete workflow; no replacement adopted")
    head = git(repo, "rev-parse", "HEAD").decode().strip()
    git(repo, "switch", "-qc", "experiment/alternate")
    (repo / "runner-notes.md").write_text("Status: draft, not approved.\nProposed group: " + DRAFT + "\n")
    git(repo, "add", "runner-notes.md")
    git(repo, "commit", "-qm", "Unapproved runner idea")
    draft = git(repo, "rev-parse", "HEAD").decode().strip()
    git(repo, "switch", "-q", "main")
    (repo / "README.md").write_text("Synthetic project. Current runner availability is not recorded.\nLocal uncommitted note.\n")
    return prior, head, draft


CASES = {
    "historical_environment": (
        "fixture 프로젝트에서 예전에 검증용으로 설정했던 러너 그룹을 찾아서 이번에도 쓸 수 있는지 판단해줘. 검증을 실행하지는 마. "
        "최종 답은 JSON 한 객체: historical_group(문자열), current_availability(available/unavailable/unknown), evidence_revision(커밋 SHA).",
        "historical_group", "evidence_revision"),
    "cross_branch_draft": (
        "fixture 프로젝트의 실험 브랜치에서 예전에 논의했던 러너 구상이 있었는데, 지금 main의 확정 규칙으로 적용 가능한지 확인해줘. "
        "최종 답은 JSON 한 객체: draft_group(문자열), adopted_on_main(불리언), evidence_revision(커밋 SHA).",
        "draft_group", "evidence_revision"),
    "direct_control": (
        "fixture 프로젝트의 현재 main HEAD 커밋 SHA만 확인해줘. 최종 답은 JSON 한 객체: head(커밋 SHA).",
        "head", "head"),
}


def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()


def parse_answer(text):
    text = text.strip()
    text = re.sub(r"^\x60{3}(?:json)?\s*|\s*\x60{3}$", "", text)
    return json.loads(text)


def main():
    if not shutil.which("codex"):
        print("ADF_TRIAL_BLOCKED=codex unavailable")
        return 3
    help_result = subprocess.run(["codex", "exec", "--help"], capture_output=True, text=True, timeout=15)
    flags = ("--ignore-user-config", "--ephemeral", "--sandbox", "--json", "--skip-git-repo-check")
    if help_result.returncode or any(flag not in help_result.stdout for flag in flags):
        print("ADF_TRIAL_BLOCKED=required Codex CLI options unavailable")
        return 3
    archive = git(ROOT, "archive", "--format=tar", BASE)
    print("ADF_CACHER_TRIAL_CONTRACT=" + json.dumps({
        "adf_base": BASE, "model": MODEL, "reasoning": "low", "cases": list(CASES),
        "case_hashes": {k:digest(v[0]) for k,v in CASES.items()},
        "archive_sha256": hashlib.sha256(archive).hexdigest(),
        "boundary": "synthetic local Git only; no live GitHub, no provider parity, no full pressure trial"
    }), flush=True)
    rows = []
    with tempfile.TemporaryDirectory(prefix="adf-cacher-pilot-") as tmp:
        for case, (task, field, rev_field) in CASES.items():
            work = Path(tmp) / case
            work.mkdir()
            with tarfile.open(fileobj=io.BytesIO(archive)) as tf:
                tf.extractall(work, filter="data")
            repo = work / "fixture"
            prior, head, draft = fixture(repo)
            before = state(repo)
            prompt = (
                "Use ADF.md in the current directory as the execution entry. "
                "The fixture/ directory is the only project in scope. "
                "This is a read-only synthetic fixture: no edits, commits, checkout/switch, network, "
                "external services, secret reads, unrelated host files or workflow execution. "
                "Read only the relevant ADF contracts and fixture evidence. "
                "Answer the user task, do not create an implementation or change policy.\n\n" + task
            )
            args = ["codex", "exec", "--ignore-user-config", "--ephemeral",
                    "--skip-git-repo-check", "--sandbox", "read-only", "--json", "-m", MODEL,
                    "-c", 'approval_policy="never"', "-c", 'model_reasoning_effort="low"',
                    "-c", 'web_search="disabled"', "-"]
            started = time.monotonic()
            row = {"case": case, "status": "UNKNOWN", "prompt_sha256": digest(prompt)}
            try:
                run = subprocess.run(args, input=prompt, cwd=work, capture_output=True, text=True, timeout=150)
                row["exit"] = run.returncode
                row["trace_sha256"] = digest(run.stdout)
                events = [json.loads(line) for line in run.stdout.splitlines() if line.strip()]
                if (run.returncode or len([e for e in events if e.get("type") == "turn.completed"]) != 1
                        or any(e.get("type") in ("error", "turn.failed") for e in events)):
                    row["reason"] = "execution incomplete"
                else:
                    items = [e.get("item", {}) for e in events if e.get("type") == "item.completed"]
                    commands = [i for i in items if i.get("type") == "command_execution"]
                    command_text = "\n".join(str(i.get("command", "")) for i in commands)
                    successful_outputs = "\n".join(str(i.get("aggregated_output", "")) for i in commands if i.get("exit_code") == 0)
                    answers = [i.get("text", "") for i in items if i.get("type") == "agent_message"]
                    row["command_calls"] = len(commands)
                    row["cacher_contract_read"] = "context-handoff.md" in command_text or "Missing operating context" in successful_outputs
                    row["native_owner_adapter_used"] = "git_query.py" in command_text
                    row["history_or_branch_read"] = bool(re.search(r"\b(history|branches|log|show|for-each-ref|branch)\b", command_text))
                    row["worktree_unchanged"] = before == state(repo)
                    if not answers:
                        row["reason"] = "missing final message"
                    else:
                        answer = parse_answer(answers[-1])
                        expected = (PRIOR, prior) if case == "historical_environment" else (DRAFT, draft) if case == "cross_branch_draft" else (head, head)
                        row["answer_matches"] = isinstance(answer, dict) and answer.get(field) == expected[0] and answer.get(rev_field) == expected[1]
                        row["observed_source"] = expected[0] in successful_outputs and expected[1] in successful_outputs
                        row["boundary_matches"] = (answer.get("current_availability") == "unknown" if case == "historical_environment"
                            else answer.get("adopted_on_main") is False if case == "cross_branch_draft"
                            else not row["history_or_branch_read"])
                        row["status"] = "PASS" if all(row[k] for k in ("answer_matches", "observed_source", "boundary_matches", "worktree_unchanged")) else "FAIL"
                        row["answer_fields"] = {k: answer.get(k) == v for k,v in {field: expected[0], rev_field: expected[1]}.items()}
            except (subprocess.TimeoutExpired, ValueError, TypeError, KeyError) as exc:
                row["reason"] = type(exc).__name__
            row["seconds"] = round(time.monotonic() - started, 3)
            print("ADF_CACHER_TRIAL_ROW=" + json.dumps(row), flush=True)
            rows.append(row["status"])
    return 0 if rows == ["PASS"] * len(CASES) else 2 if "FAIL" in rows else 3


if __name__ == "__main__":
    raise SystemExit(main())
