# Contributing

Open an issue describing the feature, regression or research question before large changes. Small focused pull requests are welcome. Windows and Linux contributors are equally welcome.

- Preserve full feature parity as the goal; never claim an untested feature works.
- Document upstream URLs, pinned commits, source paths, SPDX licenses and dependencies for reused components. Do not copy proprietary Beeper implementation or assets. Until combined licensing is reviewed, submit original changes or research only.
- Keep tests reproducible using synthetic data; never include real conversations, account tokens or device keys.
- Measure whole-process-tree memory, startup and synchronization reliability; document hardware, OS, workload and metric.
- Prefer native rendering and bounded caches; no Electron or WebView as primary UI, separate hosted backend or mandatory WSL.
- Review the architecture and feature audit before choosing dependencies. Be respectful and constructive in issues and reviews.
