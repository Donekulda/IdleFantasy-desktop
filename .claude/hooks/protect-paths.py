#!/usr/bin/env python3
"""PreToolUse hook for Edit, Write and NotebookEdit: keeps agents out of files they must not change.

Reads the hook payload from stdin. Exit code 2 blocks the call and shows stderr to the agent.
"""

from __future__ import annotations

import fnmatch
import json
import os
import sys
from pathlib import PurePosixPath

# (glob relative to the project root, reason). Globs use fnmatch, so `*` also matches `/`.
PROTECTED = [
    (".agents/skills/*", "vendored skills are pinned by hash in skills-lock.json; update them with the skills CLI"),
    (".agents/licenses/*", "vendored skill licenses are managed with the skills CLI"),
    ("skills-lock.json", "managed by the skills CLI"),
    ("inspiration/*", "the Android app is a read-only reference; propose changes in its own repository"),
    (".claude/settings.json", "agents must not change their own guardrails"),
    (".claude/hooks/*", "agents must not change their own guardrails"),
    ("target/*", "build output"),
    ("sdk/target/*", "build output"),
    ("Cargo.lock", "managed by cargo"),
    ("sdk/Cargo.lock", "managed by cargo"),
]

SECRET_NAMES = [".env", ".env.*", "*.pem", "*.key", "*.p12", "*.keystore", "*.jks", "id_rsa*", "id_ed25519*"]
SECRET_ALLOWED = [".env.example"]


def blocked_reason(rel: str) -> str | None:
    parts = PurePosixPath(rel).parts
    if ".git" in parts:
        return "git internals"
    name = parts[-1] if parts else rel
    if name not in SECRET_ALLOWED and any(fnmatch.fnmatch(name, glob) for glob in SECRET_NAMES):
        return "secrets and keys stay out of agent hands"
    for glob, reason in PROTECTED:
        if fnmatch.fnmatch(rel, glob):
            return reason
    return None


def main() -> int:
    try:
        payload = json.load(sys.stdin)
        tool_input = payload.get("tool_input", {})
        path = tool_input.get("file_path") or tool_input.get("notebook_path") or ""
    except (json.JSONDecodeError, AttributeError) as error:
        print(f"BLOCKED: protect-paths could not parse the hook payload ({error}).", file=sys.stderr)
        return 2
    if not path:
        return 0

    root = os.path.realpath(os.environ.get("CLAUDE_PROJECT_DIR") or payload.get("cwd") or os.getcwd())
    target = os.path.realpath(os.path.join(root, path))
    if os.path.commonpath([root, target]) != root:
        return 0  # Outside the project: left to the permission system and the sandbox.
    rel = PurePosixPath(*os.path.relpath(target, root).split(os.sep)).as_posix()

    reason = blocked_reason(rel)
    if reason:
        print(
            f"BLOCKED by .claude/hooks/protect-paths.py: {rel} is protected ({reason}).\n"
            "Do not edit it another way. If a change is really needed, tell the user what and why.",
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
