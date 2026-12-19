# PLATFORM-0001 — Strategi CI dan ownership guard

- Status: Accepted for bootstrap; 2026-12-18.
- Context: main contains a Rust workspace, but no Android project, R oracle, QA harness, contract schemas, or prior Actions workflows.
- Decision: start with one Rust CI workflow and one guard workflow. Use paths filters and main-only push plus pull_request-to-main triggers to avoid duplicate push/PR work. Cancel stale CI on the same ref. Use a Cargo cache only because Cargo manifests and a workspace are present.
- Actions are pinned to full commit SHAs after checking upstream GitHub refs: checkout v7; dtolnay/rust-toolchain commit; Swatinem/rust-cache v2.9.3.
- Do not add Gradle, R, Node, Python-project, Android emulator, release, or ELF jobs until their corresponding product paths exist. YAML validation may use Python as a CI utility, not as a detected project stack.
- Guard policy maps branch prefixes to Charter A.4 ownership. Human branches without agent prefixes remain unrestricted. A branch with an agent prefix fails when a changed path is outside its allowlist.
- Security: read-only contents/PR permissions, no secrets needed, third-party actions SHA-pinned, timeout limits, no artifact uploads.
- Known issue: GPL-3.0 root/workspace metadata is inconsistent with the Charter's APK licensing restrictions. Do not weaken deny rules or alter LICENSE here; continue tracking Issue #2.
- Validation caveat: the GitHub API can write files and inspect CI, but this turn has not executed Rust compilation. The new PR's actual Actions result is the authoritative validation.

## P-001 v2 audit — 2026-12-18 UTC

- Repository: `akunaiku2-ux/Statistik2-SikikAAAA`; `isPrivate=false`, default branch `main`, `viewerPermission=ADMIN`, and `viewerCanAdminister=true`. `gh` authenticated as `akunaiku2-ux` through the configured GitHub credential; no token value is recorded.
- Detected stacks: Cargo workspaces under `rust-core/` and `qa/`; R scripts under `tools/oracle_r/`; a Gradle library manifest at `android-app/engine-bridge/build.gradle.kts`; Python validation/test scripts and JSON schemas. No root `android-app/gradlew` or `android-app/settings.gradle.kts`, `rust-core/Cargo.lock`, `qa/Cargo.lock`, `tools/oracle_r/renv.lock`, Node manifest, or Flutter manifest was present in the inspected tree. These are inventory observations, not claims about runner-installed tool versions.
- Workflow inventory: `ci-android.yml`, `ci-contract.yml`, `ci-guard.yml`, `ci-oracle.yml`, `ci-rust.yml`, `release.yml`, and `status-monitor.yml`. Pull-request/push triggers target `main`; path filters and per-job timeouts are present. Concurrency cancels stale runs except the release workflow, whose group does not cancel an active release.
- Cache inventory: Cargo caches are conditional on detected Rust/QA work; R uses `setup-r` plus `setup-r-dependencies` for `jsonlite`; Gradle setup is conditional on an available APP wrapper. No cache is added for an absent Node/Flutter stack. At audit time the release workflow restored Cargo and Gradle caches; this was a P-002 finding because B.2 requires release jobs not to restore cache.
- Quota strategy: keep the public repository on standard Linux runners, use path filters and conditional skips for absent APP/native prerequisites, run the full Oracle refresh on its schedule, and avoid heavy Android/emulator work for documentation-only changes. PR #78's Android run confirmed conditional skips; it did not produce an APK or ELF artifact.
- Open findings for later serial tasks: missing reproducible R dependency lock (P-011), missing committed CORE/QA lockfiles and live runtime gates (P-012/P-013), and unresolved license/APP blockers (P-014 and release gates). No workflow or peer-owned source was changed by this audit.
- P-002 follow-up: the release Cargo cache step was removed and Gradle setup now uses the pinned action's verified `cache-disabled: true` input. A regression test and CI documentation were added; GitHub Actions validation is pending in the P-002 PR.
