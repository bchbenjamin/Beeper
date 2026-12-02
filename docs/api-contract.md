# Shared core API routing contract

The Rust core maps the 23 documented HTTP operations in the checked-in OpenAPI inventory to relative request targets. Upstream revision inspected: [1690cc46](https://github.com/beeper/desktop-api-openapi/tree/1690cc46bb71e532e82d7da10706ea596b206f62).

The documented API server is http://localhost:23373 and requires bearer authentication. This module is transport-independent: it does not connect to that endpoint, authenticate, send messages, deserialize responses, or imply feature support. A future local transport must enforce loopback-only endpoints, bounded responses/timeouts, no credential-bearing redirects and no logging of private request data. Write retries must not silently duplicate messages. Required parameters and JSON bodies remain to be implemented; repeated query keys are preserved, with live serialization compatibility still unverified.

The synthetic route coverage test compares the Rust mapping against the checked-in inventory; remaining CLI-only capabilities and runtime compatibility are tracked separately. No live account data is required.
