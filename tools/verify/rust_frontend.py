#!/usr/bin/env python3
"""Execute one approved native Rust frontend preview lane, then use Rust Gate.

Trusted, exclusive checkout only. No remote acquisition, privilege, promotion,
GUI launch, toolchain installation, dependency update or cache deletion.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True

from git_delta import observe_change

ROOT = Path(__file__).resolve().parent
NAME = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.-]*\Z")


def read_command(argv, cwd, env):
    return subprocess.check_output(argv, cwd=cwd, env=env, text=True).strip()


def command(argv, cwd, env, capture=False):
    print("FRONTEND_COMMAND " + shlex.join(argv), flush=True)
    start = time.monotonic()
    result = subprocess.run(argv, cwd=cwd, env=env, text=True,
                            stdout=subprocess.PIPE if capture else None,
                            stderr=subprocess.STDOUT if capture else None,
                            check=False)
    if capture and result.stdout:
        print(result.stdout, end="", flush=True)
    print(f"FRONTEND_EXIT {result.returncode} elapsed={time.monotonic()-start:.3f}s",
          flush=True)
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, required=True)
    p.add_argument("--base", required=True)
    p.add_argument("--revision", required=True)
    p.add_argument("--manifest", default="Cargo.toml")
    p.add_argument("--toolchain", required=True)
    p.add_argument("--package", required=True)
    p.add_argument("--feature", action="append", default=[])
    targets = p.add_mutually_exclusive_group(required=True)
    targets.add_argument("--example")
    targets.add_argument("--bin")
    p.add_argument("--test-filter", required=True,
                   help="approved affected library-test filter; no empty coverage")
    p.add_argument("--jobs", type=int, default=12)
    args = p.parse_args()
    repo = args.repo.resolve()
    manifest = (repo / args.manifest).resolve()
    names = [args.toolchain, args.package, *args.feature, args.example or args.bin]
    if (not manifest.is_relative_to(repo) or manifest.name != "Cargo.toml"
            or not manifest.is_file() or any(not NAME.fullmatch(n) for n in names)
            or not args.test_filter.strip() or args.test_filter.startswith("-")
            or args.jobs < 1):
        p.error("invalid approved crate, target, feature, filter or jobs")
    env = os.environ.copy()
    env["PYTHONDONTWRITEBYTECODE"] = "1"
    capacity = len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else (os.cpu_count() or 1)
    env["CARGO_BUILD_JOBS"] = str(min(args.jobs, 12, capacity,
                                    int(env.get("CARGO_BUILD_JOBS", args.jobs))))
    if int(env["CARGO_BUILD_JOBS"]) < 1:
        p.error("invalid Cargo job limit")
    env["CARGO_TERM_COLOR"] = "never"
    env["RUSTUP_TOOLCHAIN"] = args.toolchain
    env["CARGO_INCREMENTAL"] = "1"
    cwd = manifest.parent
    try:
        observe_change(repo, args.base, args.revision)
        version = read_command(["rustc", "-vV"], cwd, env)
        meta = json.loads(read_command(["cargo", "metadata", "--locked", "--no-deps",
                                        "--format-version", "1"], cwd, env))
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(f"FRONTEND_UNKNOWN preflight: {exc}", file=sys.stderr)
        subprocess.run(["git", "status", "--short", "--untracked-files=all"], cwd=repo, env=env, check=False)
        return 3
    target_dir = Path(meta["target_directory"])
    print(version, flush=True)
    print(f"FRONTEND_CACHE target={target_dir} jobs={env['CARGO_BUILD_JOBS']} "
          f"warm_debug_deps={(target_dir / 'debug' / 'deps').is_dir()}", flush=True)
    scope = json.dumps(dict(kind="native-frontend-preview", manifest=args.manifest,
                            package=args.package, features=args.feature,
                            target=args.example or args.bin,
                            target_kind="example" if args.example else "bin",
                            test_filter=args.test_filter, toolchain=version,
                            profile="dev"), sort_keys=True)
    evidence = []
    common = ["--locked", "-p", args.package]
    if args.feature:
        common += ["--features", ",".join(args.feature)]
    target = ["--example", args.example] if args.example else ["--bin", args.bin]
    binary = target_dir / "debug" / ("examples" if args.example else "") / (args.example or args.bin)
    source = ("https://github.com/" + env["GITHUB_REPOSITORY"] + "/actions/runs/"
              + env["GITHUB_RUN_ID"]) if env.get("GITHUB_REPOSITORY") and env.get("GITHUB_RUN_ID") else "trusted local execution"

    def record(gate, ok, detail):
        evidence.append(dict(gate=gate, revision=args.revision, scope=scope,
                             verdict="PASS" if ok else "FAIL", source=source + " " + detail))

    try:
        fmt = command(["cargo", "fmt", "--all", "--", "--check"], cwd, env)
        record("rust.fmt", fmt.returncode == 0, "fmt --check")
        if fmt.returncode == 0:
            lint = command(["cargo", "clippy", *common, "--lib", "--tests", *target,
                            "--", "-D", "warnings"], cwd, env)
            record("rust.clippy", lint.returncode == 0, "strict Clippy")
            tests = command(["cargo", "test", *common, "--lib", args.test_filter],
                            cwd, env, capture=True)
            counts = re.findall(r"test result: ok\. (\d+) passed", tests.stdout or "")
            test_ok = tests.returncode == 0 and any(int(n) > 0 for n in counts)
            record("rust.test", test_ok, "affected library tests; nonzero coverage")
            if lint.returncode == 0 and test_ok:
                build = command(["cargo", "build", *common, *target], cwd, env)
                ok = build.returncode == 0 and binary.is_file() and os.access(binary, os.X_OK)
                record("rust.build", ok, "linked preview and executable check")
        data = dict(schema="adf/rust-gate@1", policy_complete=True,
                    revision=args.revision, scope=scope, rust_impact="yes",
                    phase="iteration", required=["rust.build"], evidence=evidence)
        with tempfile.TemporaryDirectory(prefix="adf-rust-front-") as tmp:
            path = Path(tmp) / "record.json"
            path.write_text(json.dumps(data), encoding="utf-8")
            verdict = command([sys.executable, str(ROOT / "rust_gate.py"), str(path),
                               "--repo", str(repo), "--base", args.base], repo, env)
        if verdict.returncode == 0:
            with binary.open("rb") as f:
                digest = hashlib.file_digest(f, "sha256").hexdigest()
            print(f"FRONTEND_EXECUTABLE={binary}", flush=True)
            print(f"FRONTEND_SHA256={digest}", flush=True)
            print("FRONTEND_BOUNDARY=linked preview only; desktop, broader and promotion gates pending",
                  flush=True)
        return verdict.returncode
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(f"FRONTEND_UNKNOWN execution: {exc}", file=sys.stderr)
        return 3


if __name__ == "__main__":
    raise SystemExit(main())
