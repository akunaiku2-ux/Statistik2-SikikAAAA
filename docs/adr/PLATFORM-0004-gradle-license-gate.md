# PLATFORM-0004 — Gradle runtime dependency license gate

- Status: Accepted as a release gate; 2026-12-18.
- Context: Charter A.9 restricts APK dependencies to MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, MPL-2.0, BSL-1.0, Zlib, ISC, and Unicode-3.0. GPL/AGPL/LGPL and bundled R/Python/PSPP/SMILE are prohibited.
- Decision: APP owns the Gradle task and dependency report. The agreed interface is `:app:generateThirdPartyLicenses`, producing machine-readable `THIRD_PARTY_LICENSES.json` and human-readable `THIRD_PARTY_LICENSES.md` under `app/build/outputs/`. PLATFORM owns a fail-closed SPDX allowlist validator and CI/release integration.
- Validation: every component must include group, name, version, and one or more SPDX license identifiers. Missing metadata, duplicate coordinates, empty reports, and any identifier outside the Charter allowlist fail the audit. No license is inferred from a dependency name.
- Tests: Python standard-library unit tests cover all allowlisted IDs, GPL rejection, unknown IDs, missing metadata, empty reports, and duplicate components.
- Dependency: APP must implement the Gradle task and report format. Issue #22 tracks this handoff. The release workflow blocks while the issue is open and still validates the report after it is closed.
- CI invocation: use `./gradlew --no-parallel --stacktrace :app:generateThirdPartyLicenses` in Android and release workflows. The APP wrapper inspected at head `1ff52ef` uses Gradle `9.9.4`, and the Gradle License Report v3.1.6 README requires `--no-parallel` for multi-project Gradle 9 setups to avoid unsafe configuration resolution. This is a concurrency mitigation, not a license-policy change or proof of an APP fix.
- Diagnostics: capture Gradle and validator output with `tee` under `set -euo pipefail`, then upload `gradle-license-report.log` for 7 days when APP is available. `pipefail` preserves Gradle/validator failure; the diagnostics artifact is evidence only and does not relax any gate.
- Scope: no APP Gradle files are modified by PLATFORM.
