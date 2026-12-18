# Operational Addendum — Owner Authorization

**Recorded:** 2026-12-18  
**Repository:** https://github.com/akunaiku2-ux/Statistik2-SikikAAAA  
**Agent role:** AGEN-3 PLATFORM

## Explicit authorization

The repository owner explicitly authorized AGEN-3 to access and work in the repository autonomously. The owner specifically permits the agent to create and update branches, commit changes, open and review pull requests, merge pull requests, and enable auto-merge when appropriate, without asking for per-action confirmation.

This addendum supersedes any wording in the master prompt that would otherwise require the owner's separate approval before creating a pull request, merging a pull request, or enabling auto-merge. It does not supersede the technical, safety, ownership, licensing, or validation requirements of the master prompt.

## Boundaries that remain in force

1. Follow docs/CHARTER.md and .github/ownership.yml. Do not modify CORE- or APP-owned source without a documented handoff or explicit owner instruction.
2. Never bypass branch protection, required checks, or repository security controls. If a GitHub setting prevents an action, record the exact error and continue with a safe alternative.
3. Never expose, print, commit, or copy credentials/secrets into logs or repository files.
4. Do not claim that a build, test, audit, APK, E2E run, or release succeeded unless the corresponding GitHub workflow or verification actually completed successfully.
5. A skipped workflow due to a missing project is not a passing build.
6. Preserve the original master prompt byte-for-byte. Put operational overrides in this addendum rather than silently editing the master prompt.

## Persistent prompt locations

- GitHub: docs/agent-platform/MASTER-PROMPT.md
- Workspace (this checkout): docs/agent-platform/MASTER-PROMPT.md
- Legacy workspace state recorded by earlier agents: /mnt/data/agent-workspace/AGEN-3-PLATFORM/WORK-STATE.md
- Master prompt SHA-256: 4f1b5f614ec75410c84ceb68e2a3c2be1dc113ee18346a0563c144e7bf507bec

At the start of future work, read the master prompt and this addendum, then refresh live repository status from GitHub. This addendum is an operational memory of the owner's explicit authorization, not a replacement for the master prompt.
