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
