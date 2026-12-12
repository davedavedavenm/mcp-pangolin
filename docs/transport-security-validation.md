# Pangolin client transport validation

Validated 12 December 2026 on the `security/client-transport-gate` branch.

`cargo test --locked` passed in an isolated WSL Ubuntu 24.04 environment:

- 6 unit tests passed, including the URL gate, the loopback HTTP fixture, and a
  cross-origin redirect fixture that verifies the redirect target receives no
  request (and therefore no bearer token).
- 16 existing integration tests passed.
- No live Pangolin API was contacted.

The test toolchain, downloaded Ubuntu `libssl-dev`/`pkgconf` packages, Cargo
home, and build output were confined to a disposable user-owned directory and
removed after validation. The Windows dependency graph selects `reqwest`'s
`default-tls`/`native-tls` path, which uses Schannel on Windows. Linux test
execution used OpenSSL through `native-tls`; it verifies the local HTTP policy
and redirect behavior, not a production TLS handshake or hybrid key exchange.
