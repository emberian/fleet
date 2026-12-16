# Fleet refactoring investigation ledger

Based on the [system map](SYSTEM_MAP.md), source `887ae3e`, 2026-12-16.

Status describes evidence, not implementation completion. No runtime source changes are included in this study. Suggested ordering reflects confidence and leverage; it is not permission to weaken behavior to reach a line-count target.

| ID | Candidate and present status | Replacement to test | What could disappear | Principal risk / decisive check |
|---|---|---|---|---|
| F01 | Byte-cache duplication; smaller-cap violation **reproduced** | One bounded algorithm with separate budget instances | Duplicate stamp/eviction/read/accounting implementation | Warm a large read then lower the cap; preserve symlink/FIFO, concurrent edits, tail-read and budget-isolation semantics |
| F02 | Owner-door settings binding drift **reproduced** | Domain declaration generating defaults, bounds, catalog and override binding | Independently maintained field mappings and range copies | Real listener/token behavior must follow supported settings; retain authority, expiry and reload policy |
| F03 | Machine retry behavior parses English; **source-verified** | Typed internal domain outcomes, prose at presentation/external compatibility edges | Refusal-prefix lists and status/domain/status reconstruction | Change all displayed text without changing retry classification; preserve exact candidate/evidence binding |
| F04 | Partial publication information lost in adapters; **source-verified**, harm needs fault injection | Preserve existing publication/durability information and aggregate at command boundaries | Recovery logic forced to rediscover discarded knowledge | Fail before/after rename and fsync; distinguish one failed step from a partially applied multi-step command |
| F05 | Cache fill/invalidation protocols overlap and permit stale publication; **source-verified interleavings** | Reusable coordination with explicit source generation, fill claim, freshness and budgets | Independent flags, flight maps and incomplete publication guards | Block a fill, invalidate or refresh, finish out of order; preserve read-only masking and fresh mutation checks |
| F06 | In-process capacity reader serializes through CLI; **traced example** | Bind the actual domain query to both CLI and console | Word construction, stdout concatenation, reparsing and exit-code reconstruction | Compare success/unknown/denied results and effective authority, not just JSON shapes |
| F07 | Stable IDs coexist with label-keyed operational references; **source-verified** | Extend existing IDs through durable references; labels remain aliases | Key/record moves and portions of rename compensation | Rename across old clients, live processes, revocation and name reuse; retain historical addressing |
| F08 | Native transcript structure overlaps Fleet/cv; **responsibility overlap**, algorithm equivalence unknown | One versioned lossless format boundary, with Fleet retaining live continuation policy | Duplicate traversal/accounting/materialization where equivalence is demonstrated | Corpus comparison for opaque data, human text, tool pairing, lineage, concurrent append; actual native resume |
| F09 | Fab compares resident state against `Written`; **source-verified**, hot-path importance unmeasured | Transaction-scoped mutations for one operation family | Broad diffing and shadow-state synchronization for migrated entities | Differential submit/cancel/dispatch/restart and fault injection; benchmark as resident job count grows |
| F10 | Registry, route and handler availability inventories overlap; **source-verified** | Small generated operation-manifest slice | Independent availability joins and manual scaffolding | Add one read and one conditional-write operation; preserve offline help, aliases, unknown/retired distinctions and authorization |
| F11 | Planner and seats share some raw process observations; **source-verified**, overlap frequency unknown | Reuse listing/stat observations where profitable, separate interpretations | Duplicate raw scans/decoding where actually redundant | Measure fallback frequency first; preserve UID filtering, differing bounds, coverage, exec changes and access to environment data |
| F12 | Decision delivery crosses durable stores with an explicit duplicate-send window; **source-verified** | Stable recipient identity and delivery-generation-bound idempotency/outbox | Send-then-record duplicate window and some reconciliation choreography | Crash after send/before record, revoke sender, revise card, delete delivered message; distinguish intentional redelivery from retry |

## First intervention: a shared mechanism that passes stricter checks

F01 is the smallest demonstrated opportunity to cure divergence and retire an implementation. Before consolidation, establish a conformance matrix covering every difference between the two caches. Keep resource ownership separate; one shared implementation does not imply one global mutex or one pooled budget. Preserve the existing warm-read-byte test and measure CPU, contention and memory retention.

F02 is a second bounded experiment in removing independent definitions. Owner-door settings are small enough to trace from user input through catalog authority, effective resolution, startup binding and a real consumer. Generating only the catalog would miss the current failure.

Both are foundation tests, not a substitute for the larger map. If their replacements add more concepts than they remove, revise the approach before expanding it.

## Next intervention: preserve semantics through one complete operation

Use F03/F04 on one owner action or one landing qualification path. Keep the following dimensions distinguishable:

- current authorization;
- whether an effect began or became visible;
- whether its durable record is established;
- whether notification/transport delivery succeeded;
- whether a retry can join, replay, reconcile, or must refuse.

Do not turn those dimensions into an untyped bag of booleans or a new universal workflow engine. Reuse existing domain outcomes and the existing filesystem result type where they fit. A denied replay and a committed effect can both be true; a socket timeout alone cannot undo the effect.

The process-local front memo, Fab's durable authorized receipts, hook intent journal, and Git remote reconciliation remain different mechanisms. Shared contracts and contract tests should reduce their adapter burden without pretending they have identical lifetimes or guarantees.

## Larger changes require evidence before a replacement design

For F07, inventory actual durable uses of a seat name before migrating them. Existing identity IDs are the starting point. A stable ID migration is not an excuse to add a second identity service.

For F08, compare Fleet and cv on the same archived fixtures before choosing ownership. Fleet's placement, live-target proof and continuation policy must survive even if native parsing moves elsewhere. Capability declarations must be checked against effectful paths; a field in `FoldPort` is not working harness support.

For F09, first measure the cost of changing one job while resident state grows. Keep writer fencing, acceptance/receipt atomicity, cancellation generations and capacity constraints. Per-operation locking cannot replace resource arbitration by itself.

For F11, planner's process scan is a cached fallback after an empty registry lookup. Do not project a per-session full-scan cost onto it. A shared PID listing is also not an atomic snapshot of later cmdline/environment reads; process birth does not freeze exec or environment changes.

## Preservation and counterexample checklist

Every proposal should state which of these it touches and how it will be falsified:

- missing versus corrupt versus partial versus stale state;
- revocation during a queued read or replay;
- incarnation/session changes and PID reuse;
- lost reply after accepted work;
- cancellation racing completion;
- crash before publication, after publication, or before durability;
- stale background completion after invalidation;
- old clients, unknown record fields and exact serialized-byte contracts;
- cold-start and watch-overflow recovery;
- slow probes alongside fast interactive work;
- intentional redelivery versus duplicate retry;
- another consumer's budget or privileges leaking through shared state.

## Measurement and completion record

Requirements also need examination. In particular, establish which old client/record formats need ongoing compatibility, which policies are desired product behavior versus migration machinery, and which exact serialization contracts have live consumers. A comment about an old incident does not prove its workaround must remain forever. Conversely, a path absent from the public test subset is not evidence that nobody uses it. Retire an obligation explicitly, with consumer and migration evidence, rather than quietly dropping it during deduplication.

For each implemented candidate, append: baseline and resulting behavior; the independent representations removed; production and test line deltas separately; runtime costs appropriate to the path; new compatibility obligations; and remaining uncertainty. Record a failed proposal too, including why its distinctions could not be combined.

A useful contraction removes mechanisms that no longer need to exist. Moving them to another directory, generating an equally complex second model, or dropping the tests that expose failure does not complete an item.
