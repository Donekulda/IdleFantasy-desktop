# Agent guardrails

Safety hooks and permissions that keep AI coding agents from doing irreversible or outward-facing things in
this repository.

> Status: draft.

## Where they live

| File | Role |
|---|---|
| `.claude/settings.json` | Shared Claude Code settings: permission allow/deny lists and the hook wiring. Committed. |
| `.claude/hooks/guard-bash.py` | `PreToolUse` hook for `Bash`: blocks dangerous commands. |
| `.claude/hooks/protect-paths.py` | `PreToolUse` hook for `Edit`, `Write`, `NotebookEdit`: blocks protected paths. |
| `.claude/settings.local.json` | Personal overrides, ignored by git. |

The hooks are plain Python 3 (already required by `scripts/check-skills.py`), so they also run on Windows. They read
the hook payload from stdin and exit with code 2 to block; the reason goes to stderr and is shown to the agent.

## What is blocked

**Commands** (`guard-bash.py`):

- Git that publishes, discards work or rewrites history: `push`, `reset --hard`, `clean -f`, `branch -D`,
  `checkout .` / `restore .`, `stash drop|clear`, `commit --amend`, `filter-branch`, `update-ref -d`,
  `reflog expire`, `gc --prune`, `submodule deinit`.
- Bypassing the prek hooks: `--no-verify`, `core.hooksPath`, `prek uninstall`.
- Shell: recursive delete of `/`, `~`, `.` or a top-level project folder, `sudo`, piping a download into a shell,
  `chmod 777`, writing to disk devices.
- Publishing and remote changes: `cargo publish|yank|owner`, `gh repo delete|archive|edit`, `gh release ...`,
  `gh pr merge`, mutating `gh api` calls.
- Secrets: `.env` files (except `.env.example`) and SSH keys.

**Paths** (`protect-paths.py`):

- `.agents/skills/`, `.agents/licenses/`, `skills-lock.json` — vendored skills, updated only with the skills CLI.
- `inspiration/` — the Android app is a read-only reference.
- `.claude/settings.json`, `.claude/hooks/` — agents do not change their own guardrails.
- `.git/` anywhere, `target/`, `Cargo.lock` files, secrets and key files.

The permission lists in `settings.json` repeat the most important rules (`git push`, `sudo`, `cargo publish`,
secret reads, guardrail edits) as `deny`, and pre-approve read-only and build commands (`cargo build|check|test|
fmt|clippy`, `prek run`, `git status|diff|log|show`) so agents need fewer prompts.

## Working with them

- Pushing, merging, releasing and history rewrites are done by a human. When an agent is blocked, it says what it
  wanted to run and why; it does not look for another way to the same effect.
- Personal relaxations go to `.claude/settings.local.json`, never to the shared file.
- Changing a hook: edit it by hand, then test it by piping a payload into it, e.g.
  `echo '{"tool_input":{"command":"git status"}}' | python3 .claude/hooks/guard-bash.py; echo $?`
  (`0` allows, `2` blocks).
- Other agents (Codex, Hermes, ...) do not read these hooks. The rules in [`AGENTS.md`](../../AGENTS.md) apply to
  them unchanged.
