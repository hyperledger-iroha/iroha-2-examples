"""Run Iroha Rust example binaries and report all failures to CI."""

import argparse
import json
import subprocess
import sys
from pathlib import Path

RUST = Path(__file__).resolve().parents[1] / "Rust"
OFFLINE = {"client_account_definition", "client_json_config", "client_explicit_config"}
STRESS = "million_accounts_genesis"


def discover():
    """Use Cargo's target names so new examples run without a manifest of paths."""
    output = subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version=1"],
        cwd=RUST,
        text=True,
    )
    package = next(
        p for p in json.loads(output)["packages"] if p["name"] == "iroha_2_examples"
    )
    return {t["name"] for t in package["targets"] if "example" in t["kind"]}


def select(available, requested, group):
    """Reject typos and avoid running the self-hosted stress experiment in CI."""
    available = available - {STRESS}
    if group == "offline":
        available &= OFFLINE
    elif group == "network":
        available -= OFFLINE
    missing = set(requested) - available
    if missing:
        raise ValueError(f"Unavailable in this group: {', '.join(sorted(missing))}")
    if not available:
        raise ValueError("No runnable Rust examples found")
    return list(dict.fromkeys(requested)) if requested else sorted(available)


def run_examples(names):
    """Continue after a failed binary so CI reports every affected example."""
    failures = []
    for name in names:
        print(f"Running Rust example {name}", flush=True)
        result = subprocess.run(
            ["cargo", "run", "--locked", "--example", name], cwd=RUST, check=False
        )
        if result.returncode:
            failures.append(name)
            print(f"FAIL {name} (exit {result.returncode})", flush=True)
        else:
            print(f"PASS {name}", flush=True)
    print(f"Rust examples passed {len(names) - len(failures)}/{len(names)}")
    if failures:
        print("Failed examples:", ", ".join(failures), file=sys.stderr)
    return int(bool(failures))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--group",
        choices=["offline", "network", "all"],
        default="offline",
        help="network and all submit transactions to a disposable Iroha 2 network",
    )
    parser.add_argument(
        "--list", action="store_true", help="print names without execution"
    )
    parser.add_argument(
        "examples", nargs="*", help="optional subset in the desired order"
    )
    args = parser.parse_args(argv)
    try:
        names = select(discover(), args.examples, args.group)
        if args.list:
            print(*names, sep="\n")
            return 0
        return run_examples(names)
    except (ValueError, OSError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    sys.exit(main())
