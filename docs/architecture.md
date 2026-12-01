# Architecture and decision gates

- Local-only install; existing Beeper account and infrastructure; no separate server deployment or WSL dependency for the Windows release.
- WinUI 3 / C# on Windows; Qt 6 / Kirigami on Fedora; extract only appropriately licensed, protocol-independent UI components from Unigram and NeoChat. No wholesale fork of either client.
- Shared Rust core: normalized types, capability discovery, API adapter, event delivery, bounded caches, credential storage. Native bindings after backend proof.
- Prefer the official CLI and supported local runtime; CLI is not itself the messaging engine. Compare direct API and persistent CLI RPC. Verify native Windows runtime availability before committing. Do not silently launch Electron as the permanent backend.
- Alternative: existing-account Matrix access, only if it meets the feature and network coverage gates. No custom cloud backend.
- Research installed/downloaded official EXE and AppImage using hashes, package metadata, dependency inventory, and observable behavior. Review applicable licenses/terms before deeper inspection; no proprietary code, credentials, private message data, or extracted assets committed. No bypassing access restrictions or paid features.
- Benchmarks: compare entire process trees with identical accounts and workloads, idle/active/minimized, PSS on Linux and private working set on Windows; measure cold start and sync correctness. Do not remove official Beeper until tested.
