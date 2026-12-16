# Archaeology conformance probes

## Recheck on Fleet 0.1.1

Runtime source `3d5defe`, disposable Linux build with three Cargo jobs and a 6 GiB container budget. The dispatch experiment itself was excluded. The tests and examples use only the shipping implementation plus the study fixtures.

| Contract | Result |
|---|---|
| Lower file-read limit after a warm hit | Pass. The current cache checks the byte count on a hit. Retire the original failure. |
| Owner door settings binding | Fail. The two values remain 10 and 300, with max sessions correctly changed to 64. |
| Resume with incomplete census | Fail. The pane double records start while the previous process remains alive. |
| Fab placement and launch | One control passed, three fault cases failed. Both rollback paths left 2 GiB charged. A failed Running commit reached the recording executor. |
| Decision delivery | Fail. The approval time becomes absent after successful local DM delivery. |
| Git bridge retry | Fail. With a prepared receipt and sibling commits of equal tree, the result names the absent sibling. |
| Planner stop ordering | Fail. A stop half a second after the cutoff was classified as older. |

[Failure path fixtures](../FAILURE_PATHS.md) describe setup and limitations. Results concern the specific contracts under test. The full release suite and real provider lifecycle were outside this recheck.

## Original baseline

These standalone probes assert desired public-API contracts. Both **fail** at the studied source, `887ae3e`; they are evidence for F01/F02, not passing release tests. Neither requires a daemon, account credentials, or personal state. The cache probe creates and removes its own uniquely named temporary file and waits 2.1 seconds for the cache's timestamp window.

Run in a disposable Linux checkout so temporary example targets do not alter a working tree in use:

```sh
mkdir -p rust/crates/fleetd-infra/examples rust/crates/fleetd-console/examples
cp docs/architecture/probes/cache_bounds.rs rust/crates/fleetd-infra/examples/archaeology_cache_bounds.rs
cp docs/architecture/probes/settings_binding.rs rust/crates/fleetd-console/examples/archaeology_settings_binding.rs
(cd rust && cargo run --locked -p fleetd-infra --example archaeology_cache_bounds)
(cd rust && cargo run --locked -p fleetd-console --example archaeology_settings_binding)
```

Observed in the isolated Linux copy:

```text
cache returned 128 bytes for a 64-byte bounded read
```

```text
read_timeout_s=10 (requested 47), exchange_ttl_s=300 (requested 123), max_sessions=64 (requested 64)
assertion failed: advertised settings did not reach runtime fields
```

Both exit 101 on the original implementation. The settings positive control shows that the mapper ran. This tests binding to runtime fields, not elapsed network or token-expiry timing. Future refactors should turn these into passing behavioral regression tests while adding the other contract cases listed in the refactoring ledger.
