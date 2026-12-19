# APP Traceability

Maps master-prompt requirements to current deliverables and observable evidence. `DONE` requires executed evidence; source presence alone is partial.

| Requirement | Deliverable | Status | Evidence / gap |
|---|---|---|---|
| A.0 prompt retained exactly | `docs/agents/app/MASTER_PROMPT.md`; workspace `MASTER_PROMPT_APP.md` | Partial | Byte-identical to current attachment SHA-256 `6d314443…d5a5f`; repo persistence is included in PR #53 pending merge. |
| B.9 serial ledger, journal, traceability | `docs/progress/app/{LEDGER,JOURNAL,TRACEABILITY}.md` | Partial | Initialized; A-001 only active. Will be tracked through current PR. |
| A-001 environment/version/ADR | `docs/adr/APP-0001-arsitektur-dan-versi.md`, `docs/progress/app.md` | Partial | Hosted runner previously passed JDK/SDK/Gradle wrapper setup; AGP 9 Kotlin plugin correction applied. Current report step fails before unit tests/lint/APK; Compose APIs and compileSdk need build proof. |
| A-002–A-007 design research | `docs/design/references/*.md` | Not re-audited | Existing studies are in the earlier `docs/design` tree; must be checked against the new prompt before marking done. |
| A-008 synthesized design language | `docs/design/design-language.md` | Partial | File exists, but current status/consistency with all references needs audit. |
| A-009 Gradle skeleton and build | `android-app/**` | Partial | Project/wrapper are present on PR #53; CI Android has not completed `assembleDebug`. |
| A-010 engine API and parser | `android-app/engine-api/**`, `core-common/**` | Partial | Interfaces/parser/test sources present; Kotlin execution/build not verified in CI. |
| A-011 design system | `android-app/core-designsystem/**` | TODO | Expressive Material APIs and theme remain unverified by actual compilation. |
| A-012 common utilities | `android-app/core-common/**` | Partial | Helpers/parser exist; complete behavior and executed Kotlin tests not evidenced. |
| A-013 app shell | `android-app/app/**` | Partial | Four navigation entries and engine-unavailable/sample entry skeleton exist; adaptive nav, predictive back, and full behavior not proven. |
| A-014 E2E walking skeleton | `android-app/app/src/**` | Partial | Fake gateway/sample test source exists but CI hasn't run Android unit tests; method-run-result flow incomplete. |
| A-015–A-018 Data Studio | `android-app/feature-data-studio/**` | TODO | Full grid, inspector, operations, SAF I/O not evidenced. |
| A-019–A-022 Analyze | `android-app/feature-analyze/**` | TODO | Generic catalog/request/guard/script flow not evidenced end to end. |
| A-023–A-027 Output Studio | `android-app/feature-output/**` | TODO | Result cards, citations, chart renderers, and export not evidenced. |
| A-028–A-030 Model Canvas | `android-app/feature-canvas/**` | TODO | Canvas and persistence feature requirements not evidenced. |
| A-031–A-035 UX/accessibility/adaptive/performance/UI tests | Android UI and test source sets | TODO | No full Android/Kotlin CI pass or UX-law tests established. |
| A-036 dependency license and cleanliness | Gradle task + SPDX formatter + CI validator | Partial | Formatter sample-test passed; latest CI #50242721759 failed at composite license step; exact cause is unavailable. |
| A-037 real engine integration | `android-app/engine-bridge/**` boundary | TODO | Must inspect current main at A-037; no real integration evidence yet. |
| A-038–A-040 completion audits/report | `docs/progress/app/FINAL_REPORT.md` | TODO | Not started; must follow completed work. |
