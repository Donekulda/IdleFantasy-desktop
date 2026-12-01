#!/usr/bin/env python3
"""Check that vendored agent skills stay consistent with skills-lock.json.

- every skill in skills-lock.json is vendored in .agents/skills/<name>/SKILL.md and vice versa,
- every upstream source has its license text in .agents/licenses/<owner>_<repo>.txt,
- every agent skill folder (.claude/skills, .hermes/skills) symlinks each skill into .agents/skills.
"""

import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / ".agents" / "skills"
LICENSES = ROOT / ".agents" / "licenses"
AGENT_SKILL_DIRS = [ROOT / ".claude" / "skills", ROOT / ".hermes" / "skills"]


def main() -> int:
    errors = []
    lock = json.loads((ROOT / "skills-lock.json").read_text(encoding="utf-8"))["skills"]

    vendored = {p.name for p in SKILLS.iterdir() if p.is_dir()}
    for name in sorted(lock.keys() - vendored):
        errors.append(f"{name}: listed in skills-lock.json but missing in .agents/skills/")
    for name in sorted(vendored - lock.keys()):
        errors.append(f"{name}: vendored in .agents/skills/ but missing in skills-lock.json")
    for name in sorted(vendored & lock.keys()):
        if not (SKILLS / name / "SKILL.md").is_file():
            errors.append(f"{name}: .agents/skills/{name}/SKILL.md not found")

    for name, entry in sorted(lock.items()):
        license_file = LICENSES / (entry["source"].replace("/", "_") + ".txt")
        if not license_file.is_file():
            errors.append(f"{name}: license of {entry['source']} missing ({license_file.relative_to(ROOT)})")

    for agent_dir in AGENT_SKILL_DIRS:
        rel_dir = agent_dir.relative_to(ROOT)
        for name in sorted(lock):
            link = agent_dir / name
            expected = Path("..", "..", ".agents", "skills", name)
            if not link.is_symlink():
                errors.append(f"{name}: {rel_dir}/{name} is not a symlink into .agents/skills/")
            elif Path(os.readlink(link)) != expected:
                errors.append(f"{name}: {rel_dir}/{name} points to {os.readlink(link)}, expected {expected}")

    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
