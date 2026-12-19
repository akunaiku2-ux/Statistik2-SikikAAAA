# PLATFORM-0006 — Repository governance bootstrap

- Status: Implemented with external settings limitations; P-003, 2026-12-18.
- Context: P-003 requires repository settings, labels, templates, and professional root files. The repository is public with Issues enabled. The initial settings allowed squash, merge, and rebase commits, but auto-merge was disabled. The assigned Arena branch must remain available for the session.
- Decision: add issue/PR templates, `.editorconfig`, `.gitignore`, `CONTRIBUTING.md`, `SECURITY.md`, and `CHANGELOG.md`; create the missing governance labels; add the new PLATFORM-owned paths to `.github/ownership.yml`.
- License boundary: the existing GPL-3.0 root license and workspace metadata are unchanged. ADR `PLATFORM-0005` and Issue #2 remain the authority for the copyright holder's election. No dependency allowlist was relaxed.
- Settings limitation: a repository PATCH requesting Issues, squash-only merges, and auto-merge returned HTTP 403 `Resource not accessible by integration`. No settings change is claimed. Automatic branch deletion was not enabled because it would remove the assigned session branch. Branch-protection GET also returned HTTP 403; protection remains unverified under BPLATFORM-0007 and Issue #3.
- Labels: `blocker`, `contract`, `oracle-failure`, `perf-regression`, and `release` were created successfully. Existing `for:core`, `for:app`, and `for:platform` labels were retained.
- Validation: label creation and file inspection are observable locally; workflow/YAML/Python validation is delegated to CI Guard. No repository settings, branch protection, runtime, Android, or release pass is inferred from this ADR.
