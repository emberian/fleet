# Fleet system map and recovered constraints

Start with the [0.1.1 system map and Fleet 0.2 development plan](v02/README.md) for the current source, searchable explorer and decision register. This page preserves the original study.

> **0.1.1 checkout** — These findings and measurements refer to the earlier source. The runtime here matches upstream v0.1.1 (3d5defe). Both patch fixtures pass git apply --check on that release. The fractional timestamp fixture has updated context. See the [0.1.1 probe results](probes/README.md) for the current evidence. Upstream now uses a bounded worker pool for both web listeners and conditions the Fab unit on an existing state directory.

Source archaeology, 2026-12-16, based on `887ae3e7101efbc6910b1019d87e8103a386cd17`.

This map follows four overlapping investigations: identity/continuity, effects/persistence, representations, and runtime/observation. Findings were cross-checked against callers and consumers. Two small conformance failures were reproduced in an isolated Linux copy. This is a map of the examined architecture, not a claim of exhaustive behavioral coverage.

Labels used throughout:

- **Executed:** a named probe or prior walkthrough observed the behavior.
- **Source:** the implementation or a concrete interleaving supports the finding; production frequency and consequences may remain unmeasured.
- **Hypothesis:** a proposed replacement needs a discriminating experiment.

The companion [refactoring ledger](REFACTORING.md) records candidates, constraints, and falsifiers. [Standalone probes](probes/README.md) preserve the two executed witnesses. No runtime refactor is included with this map.

## Corrections from tracing actual operations

[Five failing contract tests](FAILURE_PATHS.md) qualify several statements below. A fresh process walk can still produce Unknown and allow a resume. Fab can invoke execution after a rejected Running commit. A delivered approval becomes invisible to the goal reader. Exact candidate ancestry is a requirement to examine per landing driver, since one bridge can reconcile by tree alone. The remainder of this document describes the initial source survey.

## 1. Boundaries that actually exist

```mermaid
flowchart TB
    Person[Person in console] --> Web[Console and owner door]
    Agent[Native harness and hooks] --> CLI[Go fleet and fab clients]
    CLI --> Front[fleetd front: proof, routes, deadlines, attempts]
    Web --> Domains[Domain duties and bound readers]
    Front --> Domains
    Domains --> Seats[Seats: identity, lifecycle, continuity]
    Domains --> Chat[Chat: messages, owed responses, melds, decisions]
    Domains --> Tasks[Tasks, lanes and follow-through]
    Domains --> Policy[Settings, rules, quota and admission]
    Domains --> Land[Landing and gate qualification]
    Clock[Bones clock and planner residents] --> Domains
    Sources[Processes, files, transcripts, pane hosts] --> Observe[Observation, folds and caches]
    Observe --> Domains
    Observe --> Web
    CLI --> Fab[fabd: independent authority, durable jobs and receipts]
    Land --> Fab
    Fab --> Exec[Local or SSH execution]
    Land --> Git[Git destination]
    Seats --> Native[Native sessions and terminal hosts]
```

An arrow denotes a dependency or flow, not necessarily an RPC, thread, or independently deployed service.

### The 15 crates by responsibility

This table maps ownership; it is not a claim that each crate is an isolated service or a clean architectural layer.

| Crate suffix (`fleetd-*`) | Primary responsibility | Important connections |
|---|---|---|
| `front` | Protocol, caller proof, routing and composition | Links all duties and binds their cross-domain readers |
| `infra` | Filesystem, process, time, transport and common duty primitives | Shared beneath the domain crates |
| `seats` | Agent identity, lifecycle, hosts and continuation | Native processes, panes, histories, chat identity |
| `chat` | Messaging, delivery, melds and decision cards | Seat identity, wake, review and owner interaction |
| `tasks` | Work, lanes, goals and follow-through | Chat, seats, store policy and background checks |
| `gates` | Qualification, evidence, landing and reconciliation | Git, store policy, Fab execution and maintenance |
| `fab` | Durable job authority, scheduling and execution | Gate machinery, local/remote node processes, SQLite |
| `hooks` | Rule host, admission and effect handling | Seats, chat, tasks, settings and housekeeping |
| `store` | Settings, saved facts, recall and indexes | Supplies configuration and retained knowledge to other domains |
| `planner` | Accounts, usage, quota and capacity | Seats/tasks, provider observations, resident input projections |
| `bones` | Dependency clock and background maintenance infrastructure | Common primitives; domain bodies are mounted by composition |
| `console` | Browser admission, readers and presentation | Seat/chat readers and front-bound domain operations |
| `release` | Artifact installation, handover and release management | Settings, seats and background checks |
| `housekeeping` | Retention, cleanup, health and recovery checks | Seat/task/chat evidence and store policy |
| `actuators` | Notifications, secrets-related actions and automatic responses | Seats, store and background execution |

The Cargo graph is acyclic but does not capture every runtime relationship: the front injects closures and trait objects across domains that cannot depend on one another directly. A factoring change must inspect those bindings as well as Cargo edges.

### Control and presentation

`fleetd-front` composes the other duties and admits calls. `fleetd-infra::Duty` is the shared boundary for operations, request-sensitive write classification, startup/shutdown, and post-response settlement. The front handles caller proof, routing, waiting, and transport bounds; domain bodies return their results. See `rust/crates/fleetd-infra/src/duty.rs:70` and `rust/crates/fleetd-front/src/server.rs:1620`.

The Go client supplies local command parsing/help and protocol handling. Command spellings, wire operations, aliases, and build availability are related but distinct inventories. They currently meet through tables, compiled registrations, and cross-language checks. A single count of “commands” obscures those distinctions.

The console already shares `PageData` across HTML, fragment, and JSON rendering. It is not a second full browser copy of the workspace. Some internal reads still call `cli.run`, receive line-oriented CLI output, concatenate it, and parse JSON: capacity is a traced example at `fleetd-console/src/live.rs:355`.

### Collaboration and continuity

Seats combine durable identity, native harness/session identity, user-facing labels, process/pane control, and retained context. These identities have different lifetimes. The identity store already distinguishes principals, seats, incarnations, sessions, and keys; a PID additionally needs its process birth to distinguish reuse.

Operating seat records and several paths remain keyed by labels. Rename therefore coordinates chat, record/lineage, key paths, and pane title, with compensations and a store lease. This is a dependency problem worth investigating, not proof that the compensations can safely be removed today. See `fleetd-seats/src/rename.rs:342`.

Family descriptors and `FoldPort` already exist. Metadata does not establish that every capability is actuated: the 0.1 folding path explicitly refuses some vendor-family operations. Fleet performs its own Claude history transformation and uses cv for other history work. Their responsibilities overlap, but the algorithms have not been demonstrated interchangeable.

### Execution and external effects

Fab is a separate service and authority boundary, not merely an asynchronous function inside fleetd. It accepts jobs, persists state and receipts, authorizes receipt replay, places attempts, and observes execution. Its dispatch loop and slow-observation watchdog are deliberately separate.

Landing binds a candidate and destination to qualification evidence, then operates on an external Git remote. A SQLite transaction cannot make a remote push atomic. An ambiguous push must be reconciled against the actual remote and exact candidate.

### Observation and background work

Fleet already has a kernel-backed waiter, a dependency-driven maintenance clock, a shared seat census, resident domain projections, and bounded subprocess execution. Planner additionally maintains its own input projections and a cached `/proc` resume index used when its registry lookup is empty. This is not a new scan for every session.

Several cache layers answer different questions: cached bytes, interpreted process observations, coalesced seat walks, page data, and a capacity board. Their data should not all become one global cache. Their coordination protocols have enough overlap to investigate sharing an implementation with explicit per-consumer policy.

## 2. Authority and state ownership

| State or evidence | Current owner/mechanism | Constraint on consolidation |
|---|---|---|
| Principal, seat, incarnation, session, key authority | Identity store and front proof/revalidation | A cached successful request must not preserve revoked authority |
| Seat configuration and addressing | Seat records, label/path conventions, identity bindings | Existing launched processes and older clients may still address old names/paths |
| Native conversation and continuation | Harness stores; Fleet transform/placement; cv interfaces | Preserve opaque native data, exact source identity, retained human text and resumability |
| Chat, owed work and decision history | Chat/decision ledgers and their resident readers | Domain decision, notification delivery, and transport acknowledgment are separate facts |
| Tasks and follow-through | Task domain folds and ledgers | Reuse canonical readers; presentation should not invent a second task state |
| Settings | Shipped catalog, layered products, host/project overrides, domain bindings | Authority, expiry, reload timing, and effective source must survive generated bindings |
| Fab jobs, attempts, bookings and receipts | Fab resident snapshot plus SQLite transactions | Acceptance and its receipt must commit together; writer fencing and capacity constraints remain |
| Hook claims and after-effects | Effect journal and idempotent sinks | Ordered recovery and durable claims differ from best-effort work after answering |
| Landing evidence and remote result | Gate records plus Git observation | No silent upgrade between reviewed-tip and reviewed-delta consent; no invented success after a lost reply |
| Process, pane and transcript observations | OS/native sources, Gatherer, census and projections | Unknown/incomplete/stale observations are not proof of absence |

## 3. Recovered requirements worth preserving

These requirements are grounded in current code, tests, and explicit contracts. Comments that refer to past incidents are historical leads, not independent runtime evidence.

1. **An unanswered operation may have acted.** Front attempts can continue after a caller's wait expires. Publication, durability, response transmission, and consumer receipt are different stages. `front/server.rs:1791`; `infra/fs.rs:644`.
2. **Replay does not renew authority.** Front scope mutations bypass its attempt memo; Fab reauthorizes durable receipt replay. `front/server.rs:1647`; `fab/server.rs:485`.
3. **Process absence needs evidence.** Failed or incomplete scans, remote placement, and PID reuse must not become permission to start another copy or stop an unrelated process. `seats/lifecycle.rs:133`; `seats/census.rs:900`.
4. **Manual harness activity remains possible.** A person can resume outside Fleet's original launch path. A central event log cannot wholly replace observation of external processes. `seats/lifecycle.rs:795`.
5. **Cancellation races completion.** Fab's `CancelRequested` can end in success, failure, cancellation, or unknown. Its stop must not target a later generation. `fab/store.rs:64`; `fab/server.rs:2370`.
6. **Slow work must not block unrelated work.** Separate Fab watchdog/dispatch execution and bounded fold children protect responsiveness. Unifying registration need not unify execution. `fab/engine.rs:7872`; `seats/foldjob.rs`.
7. **Continuation needs an exact way back.** A fold must bind the source, target, family, home and native session, while retaining recoverable context. `seats/foldprocess.rs:166`; `seats/foldresume.rs:1078`.
8. **Mixed versions must preserve unknown fields and exact bytes where meaningful.** Some serialized bytes participate in signatures, identifiers or compatibility. Replacing Python-compatible codecs with ordinary JSON is not automatically semantics-preserving. `seats/lib.rs:239`; `store/settings/val.rs:1`.
9. **Deployment and source changes are distinct.** Handover must account for live mutations, compensation, successor identity and compatible fallback. `front/handover.rs:50`.
10. **Performance has several budgets.** CPU, allocations, memory retention, filesystem reads, tail latency, and desktop responsiveness can move in opposite directions. A reduced source count establishes none of them.

Paths abbreviated above are under `rust/crates/fleetd-*`.

## 4. Concrete fault lines

### Duplicate byte caches disagree about a caller's bound — executed

`fleetd-console/src/backing.rs:802` and `fleetd-infra/src/filecache.rs:25` separately implement stat-keyed whole/tail byte caches, LRU accounting, timestamp rules, and shared byte buffers. Their budgets and some reading semantics differ.

The console checks the current caller's whole-file bound before a cache hit. The infrastructure cache can return the hit before checking that bound. A probe cached a settled 128-byte file with limit 256, then requested limit 64; the second call returned 128 bytes. This was reproduced against the current crate in an isolated Linux copy.

The cure should retain separate budget instances and all no-follow/race semantics while sharing the algorithm. It is a small, definite consolidation candidate, not an explanation for hundreds of thousands of lines.

### Declared settings do not reach runtime fields — executed

The owner-door catalog, defaults, override mapper, and consumers are independently maintained. `OwnerDoorSettings::apply_overrides` omits several advertised settings, although the live startup path uses that mapper. A public-API probe requested read timeout 47 and exchange TTL 123; the fields remained 10 and 300. A max-sessions override to 64 succeeded as a positive control.

This establishes binding drift. It does not yet test wall-clock token expiry or network timeout behavior. See `console/settings.rs:637–678` and `front/server.rs:438–451`.

### Internal outcomes are reconstructed from prose or lose information — source

Landing's effect-cell retry classifier matches English refusal prefixes (`gates/land/lander/effectcell.rs:24–65`). Several adapters collapse `NotPublished` and `PublishedButNotSynced`, despite infra already distinguishing them (`console/owner_writes.rs:79`). Other consumers preserve the distinction.

A filesystem step's `NotPublished` does not establish that a whole command was unapplied: previous steps or failed compensation can remain. Shared outcome types must preserve both levels.

### Observation caches implement different publication rules — source

Census cache fills unlock for work and publish without a generation check. A fill started before invalidation can republish afterward. BoardCache can likewise let an older background result overwrite a newer foreground result. PageCache already rejects obsolete background fills through claims, but its cold foreground path differs.

The inspected destructive seat consumers take fresh walks. A stale-authority kill/start bug is **not** established by these cache races. Nor does a fill claim prove that the underlying source stayed unchanged. See `seats/census_cache.rs:111–132`, `console/live.rs:42–113`, and `console/cache.rs:168–175`.

### Fab discovers changes by comparing mutable snapshots — source; cost unmeasured

Fab exposes a mutable resident snapshot and retains a second `Written` representation. Each commit discovers deltas across several maps before its SQL transaction, then synchronizes the second representation. This supports flexible atomic domain updates, but requires broad comparison and recovery machinery. Explicit mutation batches might remove some of it; benchmarking and differential tests must establish the benefit. `fab/sqlite_store.rs:1829–1915`.

## 5. Size and the 200–300k hypothesis

The tracked baseline contains 772,957 physical lines of first-party Rust in 1,050 files. Go contains 88,568 physical lines, of which 40,976 are in `_test.go` files. The patched third-party subtree contains 91,134 text lines separately. Fleet and Fab catalogs contain 3,468 and 538 setting definitions respectively.

An AST query identified 106,175 physical lines inside directly `#[cfg(test)]`-annotated Rust modules. This is a lower bound, not a complete test census: external test modules, compound cfg expressions, and macro-generated tests are not fully classified. Therefore subtracting it does **not** produce a reliable production-SLOC total.

These measurements identify where to investigate. The current evidence supports removal of specific duplicate mechanisms and inconsistent representations. It does not support a forecast that the complete system fits 200–300k production lines. Count generated and hand-maintained code separately, but do not claim a capability became simpler merely because its source moved into generated output or a second service.

## 6. Direction supported by this map

Strengthen and consistently consume the foundations Fleet already has. Make outcomes, observation generations, settings bindings, and stable identity survive across adapters. Keep genuinely different authority, persistence, and scheduling contracts distinct.

For each proposed change, ask: which independently maintained representation or recovery case disappears, who now owns its guarantee, and what experiment could show the replacement is wrong? The refactoring ledger turns that question into bounded work.
