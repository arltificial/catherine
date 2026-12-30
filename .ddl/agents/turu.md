# Whisper knowledge workspace (managed by turu — regenerate with `turu sync`)

- Workspace root: `/var/home/sasha/.whisper`
- Repo key: `at/arltificial/catherine` · Branch slug: `main` · Worktree slot: `.git`
- Deterministic routing (resolve, never guess):
- global → `/var/home/sasha/.whisper/rules.md`
- repo → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/env.md`
- branch → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/branches/main/notes.md`
- worktree → `/var/home/sasha/.whisper/repos/at/arltificial/catherine/worktrees/.git/env.md`
  - append/resolve default: repo → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/env.md`, branch → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/branches/main/notes.md`
  - `--global` escape hatch: repo → `/var/home/sasha/.whisper/repos/at/arltificial/catherine/env.md`, branch → `/var/home/sasha/.whisper/repos/at/arltificial/catherine/branches/main/notes.md`
  - `--private` zone (never pushed): repo → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/private/env.md`, branch → `/var/home/sasha/para/areas/dev/gh/at/catherine/.whisper/private/branches/main/notes.md`
- Commands: `turu resolve <scope>` · `turu append <scope> [--global] --text ... [--topic k] [--supersedes id]` · `turu recall <scope> [--topic k] [--budget bytes]` · `turu distill <scope> --begin|--commit` · `turu bundle pack|unpack` · `turu status` · `turu doctor` · `turu feedback <kind>`

---

<!-- ddl-guide-provenance
generator=ddl agents sync
tool=turu
source=captured
sha=318d073bc7401f267a9c53cce68c75fdb7fff915b4bc06947df893503dd0e6d4
-->
