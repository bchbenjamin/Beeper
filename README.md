# Beeper — unofficial native desktop client

Community-led research and development of a lightweight native desktop client for existing Beeper accounts. Our goal is to make unified messaging practical on memory-constrained computers, with native Windows 11 and Fedora KDE interfaces and no additional hosted infrastructure.

**Not affiliated with, endorsed by, or maintained by Beeper or Automattic.** Beeper is the name of the service this project aims to support; the official application remains available at https://www.beeper.com/.

## Status
Early research scaffold, not a usable messaging client. Do not replace the official app yet. Windows headless runtime support is a known blocker; feature parity, memory savings and platform builds are not yet verified.

## Architecture
WinUI 3 / C# on Windows, Qt 6 / Kirigami on Fedora, and shared Rust logic where useful. Reuse licensed components selectively from Unigram, NeoChat and official Beeper SDKs; preserve existing accounts and avoid separate cloud deployments. See [architecture](docs/architecture.md), [upstreams](docs/upstreams.md), [feature audit](docs/feature-audit.md) and [initial findings](docs/initial-findings.md).

## Contributing
Contributions, testing and upstream compatibility research are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Do not submit proprietary binaries, extracted code, private messages, credentials or unlicensed assets. Source reuse must include provenance and license review. License terms for the combined implementation are pending review before accepting copied components.

Generate the documented API inventory with `python3 tools/api_inventory.py path/to/openapi.json > docs/api-inventory.tsv`.
