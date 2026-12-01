# Ferrum (working title)

An unofficial native desktop client research project for existing Beeper accounts. No hosted infrastructure, Electron, or WebView-based primary UI. Windows uses WinUI 3; Fedora KDE uses Qt 6/Kirigami. A shared Rust core is planned. Preserve Beeper features before replacing the official client.

See [architecture](docs/architecture.md), [upstreams](docs/upstreams.md), and [feature audit](docs/feature-audit.md). This is a research scaffold, not a functioning messenger.

Generate an API inventory: `python3 tools/api_inventory.py path/to/openapi.json > docs/api-inventory.tsv`.

Read [initial findings](docs/initial-findings.md) for the verified Windows runtime blocker and package inspection status.
