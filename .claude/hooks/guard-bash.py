#!/usr/bin/env python3
"""PreToolUse hook for Bash: blocks destructive, history-rewriting and outward-facing commands.

Reads the hook payload from stdin. Exit code 2 blocks the call and shows stderr to the agent.
Ask the user to run a blocked command themselves; do not work around this hook.
"""

import json
import re
import shlex
import subprocess
import sys

# (regex, reason). Matched against the whole command, so chained commands are covered too.
BLOCKED = [
    # Git: anything that publishes, discards work or rewrites history.
    (r"\bgit\b[^;&|\n]*\breset\b[^;&|\n]*--hard\b", "discards uncommitted work"),
    (r"\bgit\b[^;&|\n]*\bclean\b[^;&|\n]*\s-[a-zA-Z]*f", "deletes untracked files"),
    (r"\bgit\b[^;&|\n]*\bbranch\b[^;&|\n]*(\s-[a-zA-Z]*D\b|--delete\b[^;&|\n]*--force\b)", "force-deletes a branch"),
    (r"\bgit\b[^;&|\n]*\b(checkout|restore)\b[^;&|\n]*\s(--\s+)?\.(\s|$)", "discards changes in the whole tree"),
    (r"\bgit\b[^;&|\n]*\bstash\b\s+(drop|clear)\b", "drops stashed work"),
    (r"\bgit\b[^;&|\n]*\b(filter-branch|filter-repo|replace)\b", "rewrites history"),
    (r"\bgit\b[^;&|\n]*\bupdate-ref\b[^;&|\n]*\s-d\b", "deletes a ref"),
    (r"\bgit\b[^;&|\n]*\breflog\b\s+(expire|delete)\b", "destroys recovery data"),
    (r"\bgit\b[^;&|\n]*\bgc\b[^;&|\n]*--prune", "destroys recovery data"),
    (r"\bgit\b[^;&|\n]*\bsubmodule\b\s+deinit\b", "removes a submodule checkout"),
    (r"\bgit\b[^;&|\n]*\bcommit\b[^;&|\n]*--amend\b", "rewrites an existing commit; make a new one"),
    (r"--no-verify\b", "bypasses the prek hooks"),
    (r"\bcore\.hooksPath\b", "disables the prek hooks"),
    (r"\bprek\s+uninstall\b", "disables the prek hooks"),
    # Shell: irreversible or privileged operations.
    (r"\brm\s+(-[a-zA-Z]*\s+)*-[a-zA-Z]*([rR][a-zA-Z]*f|f[a-zA-Z]*[rR])[a-zA-Z]*\s+(\S+\s+)*"
     r"(/|~|\$HOME|\.|\.\.|\*|\.git|sdk|inspiration|src|docs|\.agents|\.claude)/?(\s|$)",
     "recursive delete of the root, home or a top-level project folder"),
    (r"(^|[;&|\s])sudo\s", "runs with elevated privileges"),
    (r"\b(curl|wget)\b[^|\n]*\|\s*(ba|z|da)?sh\b", "pipes a download into a shell"),
    (r"\bchmod\s+(-[a-zA-Z]*\s+)*-?R?\s*777\b", "makes files world-writable"),
    (r"\b(mkfs|diskutil\s+erase\w*)\b|\bdd\s+[^\n]*\bof=/dev/", "writes to a disk device"),
    # Outward-facing: publishing and remote deletion.
    (r"\bcargo\s+(publish|yank|owner)\b", "publishes to crates.io"),
    (r"\bgh\s+(repo\s+(delete|archive|edit)|release\s+(create|delete|edit|upload)|pr\s+merge)\b",
     "changes the GitHub remote"),
    (r"\bgh\s+api\b[^\n]*(-X|--method)\s*(DELETE|PUT|PATCH|POST)\b", "changes the GitHub remote"),
    # Secrets.
    (r"(^|[\s/'\"=<>])\.env(?!\.example\b)(\.[\w-]+)?\b", "touches a local secrets file"),
    (r"~/\.ssh\b|\$HOME/\.ssh\b|\bid_(rsa|ed25519|ecdsa)\b", "touches SSH keys"),
]


PROTECTED_BRANCHES = {"main", "master"}
PUSH_RE = re.compile(r"\bgit\b[^;&|\n]*\bpush\b")
FORBIDDEN_PUSH_FLAGS = {"-f", "--force", "--force-with-lease", "--delete", "-d", "--mirror", "--all", "--prune"}


def current_branch():
    try:
        return subprocess.run(
            ["git", "rev-parse", "--abbrev-ref", "HEAD"],
            capture_output=True, text=True, timeout=5,
        ).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""


def push_violation(command):
    """Return a reason if a `git push` in the command could touch a protected branch, else None."""
    for segment in re.split(r"[;&|\n]+", command):
        if not PUSH_RE.search(segment):
            continue
        try:
            tokens = shlex.split(segment)
        except ValueError:
            return "is a push command that could not be parsed"
        if "push" not in tokens:
            continue
        args = tokens[tokens.index("push") + 1:]
        flags = [a for a in args if a.startswith("-")]
        refs = [a for a in args if not a.startswith("-")][1:]  # first positional is the remote
        if any(f in FORBIDDEN_PUSH_FLAGS or f.startswith("--force-with-lease=") for f in flags):
            return "is a force, delete, mirror or all-branch push, which the user does"
        for ref in refs:
            dst = ref.lstrip("+").split(":")[-1]
            if dst.startswith("refs/heads/"):
                dst = dst[len("refs/heads/"):]
            if dst in PROTECTED_BRANCHES:
                return "pushes to a protected branch (main/master)"
            if ref in ("HEAD", "@") and current_branch() in PROTECTED_BRANCHES:
                return "pushes HEAD while on a protected branch"
        if not refs and current_branch() in PROTECTED_BRANCHES:
            return "pushes while on a protected branch"
    return None


def main() -> int:
    try:
        payload = json.load(sys.stdin)
        command = payload.get("tool_input", {}).get("command", "") or ""
    except (json.JSONDecodeError, AttributeError) as error:
        print(f"BLOCKED: guard-bash could not parse the hook payload ({error}).", file=sys.stderr)
        return 2

    reason = push_violation(command)
    if reason:
        print(
            f"BLOCKED by .claude/hooks/guard-bash.py: this command {reason}.\n"
            f"Command: {command}\n"
            "Push a topic branch and open a pull request instead; never push to main.",
            file=sys.stderr,
        )
        return 2

    for pattern, reason in BLOCKED:
        if re.search(pattern, command):
            print(
                f"BLOCKED by .claude/hooks/guard-bash.py: this command {reason}.\n"
                f"Command: {command}\n"
                "You do not have authority to run it. Ask the user to run it themselves if it is needed; "
                "do not try to achieve the same effect another way.",
                file=sys.stderr,
            )
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
