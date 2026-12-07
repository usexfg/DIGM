# AGENTS.md — DIGM

## Mandatory OKOC baseline

Every AI agent working in this repository MUST use the `okoc` skill. Load it FIRST, before any other skill, tool call, plan, or source edit.

- Source: https://github.com/usexfg/fyrcraft/tree/main/skills/okoc
- Install: `cp -R fyrcraft/skills/okoc ~/.agents/skills/`
- Self-contained: the context-pruning dependency, `007` security skill, Karpathy guardrails, and `ai-md` are bundled in `skills/okoc/references/`.
- If `okoc` is unavailable, stop and install it. Do not make changes without it.

### Branch and PR rule

Any pull request targeting `master` (or `main` where that is the repository default) and any direct commit to that branch requires OKOC compliance. A change is not landable unless the agent has:

1. Loaded `okoc` first and `recursive-context-pruning-token-budgeting` second.
2. Passed GATE-1: explicit approval for security patches, data migrations, irreversible changes, or production deploys.
3. Passed GATE-2: created or updated `CHANGELOG.agent.md` for every source-code change, before claiming it complete.
4. Passed GATE-3: stated assumptions for non-trivial or ambiguous work.
5. Passed GATE-4: verified the result with a check that can fail, and reported the command and actual output.

PR descriptions and commit sign-offs must name the agent/model and state that OKOC gates were applied. OKOC rules for surgical scope, minimum-viable code, security boundaries, no unauthorized deletion, and no push without permission remain in force.
