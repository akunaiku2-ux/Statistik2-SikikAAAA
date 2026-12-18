# PLATFORM-0002 — Contract schema bootstrap

- Status: Accepted; 2026-12-18.
- Context: Charter A.7.3–A.7.6 defines stable JSON envelopes for dataset metadata, row windows, requests, results, method catalog, validation findings, errors, and asynchronous Job polling. CORE runtime is present on a PR, but the Android project, R oracle, QA harness, and a merged runtime output contract are not yet available on `main`.
- Decision: publish a Draft 2020-12 JSON Schema in `contracts/v1/statforge.schema.json`, preserving forward compatibility with `additionalProperties: true`. Validate the schema meta-structure and representative valid/invalid request, error, and Job-poll examples in a lightweight GitHub Actions job.
- Scope boundary: this job proves that the schema is valid and that representative examples behave as expected. It does **not** prove that Rust runtime output conforms; that requires the runtime harness once the CORE contract implementation is merged.
- Compatibility: the schema is derived from Charter, not a replacement for it. Any mismatch is resolved in favor of Charter A.7, with the schema updated accordingly.
- Security/CI: use the existing SHA-pinned checkout action, read-only token permissions, short timeout, and path-filtered triggers. JSON Schema validation is a dev-time tool and is not linked into the APK.
