# Initial findings — 2026-12-01

- The official CLI `packages/cli/src/lib/installations.ts` rejects `process.platform === 'win32'` in `installServer`: `Beeper Server install is not available on Windows.` This rules out assuming the official headless runtime works on Windows. Investigate documented Windows alternatives and existing-account Matrix compatibility; do not patch away the platform check without a supported binary.
- Upstream OpenAPI `openapi.json` yielded 23 HTTP operations. This is a baseline, not a comprehensive feature inventory; compare CLI commands and live API capabilities before defining parity.
- Official download metadata (HTTP HEAD): Linux x64 AppImage 246,880,863 bytes, Windows x64 installer 198,681,264 bytes. Box reported 261 MB available; downloading both or extracting either is unsafe for its storage. No binaries downloaded or unpacked. Use a suitable isolated workspace for package metadata and observable behavior analysis.
- Unigram has WinUI build scripts and solution; this verifies a candidate source, not successful compilation or backend decoupling. NeoChat uses per-file licensing. UI reuse still pending.
- Rust compiler not found in the Box; Rust scaffold not compiled. Python inventory generation ran successfully. No Beeper account login or messaging actions performed.
