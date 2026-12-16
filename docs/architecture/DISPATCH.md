# Fab dispatch under rollback

The first change I would make is to give the scheduling pass ownership of tentative reservations and make successful launch registration a prerequisite for payload execution. These are two distinct commits. This study includes a failing [Linux test fixture](probes/launch-after-failed-commit.rs) and leaves the shipping code unchanged.

## The distinction the experiments forced

Take a machine with plenty of free RAM and a 3 GiB slice. Two jobs each request 1 GiB. Their estimates are 2 GiB each. Before the pass begins either can fit. Once the first has been selected, only 1 GiB remains in the slice. If the store rejects the batch, all of the original capacity must become available again.

[NodeRunnerClaims::memory_claimed](../../rust/crates/fleetd-fab/src/node_runner.rs) counts entries when claims are enabled and need exceeds ask. The control with equal request and estimate passes even if a map entry remains. A test that measures only the number of charged claims with ordinary requests misses this entire case.

| Experiment | Original | Isolated change | What the test bounds |
|---|---|---|---|
| Immediate submission, 1 GiB request and estimate | No charged claim | Same | Control for the accounting threshold |
| Immediate submission, 2 GiB estimate, rejected Dispatched commit | No durable job, still charged 2 GiB | Publish claims after acceptance while holding the store lock. Charge falls to zero | Engine plus fault store and actual admission calculation |
| Two accepted rows, 2 GiB estimates, rejected batch | Selects one, retains its 2 GiB charge | Suppressing tentative claims selects both. Saving and restoring the touched entries selects one and leaves zero charged | Synthetic queued rows, real dispatch loop |
| Running commit rejected after durable dispatch | Recording executor invoked | Returning on error prevents execute | Does not prove recovery of the remaining Dispatched row |

Both placement tests ask the same admission function to fit another 1 GiB under a 2 GiB cap before and after the fault. It answers yes before and no after the stranded charge. The test does not assert a permanent outage or submit a second real job. The injected store emulates rollback. The successful experimental variants ran in a disposable copy.

## What must move together

In [engine.rs](../../rust/crates/fleetd-fab/src/engine.rs), immediate submission records claims at 6492 before commit_admitted at 6499. Queued placement records them at 8247 inside a loop, commits at 8254 and spawns afterward. The second placement reads the first placement's charge through the admission check near 3783. That read explains why moving both writes below commit fails.

For immediate submission, compute the claim from the admitted job and publish after successful commit before releasing the store lock. For queued placement, keep a pass-local map of changes keyed by job and attempt, consulting it during subsequent placements. Apply only after commit. Replace the previous contribution of the same job when computing totals. Count a passed-over job's existing reservation only according to its actual ownership. Avoid cloning the entire resident job population.

The experiment restored touched entries to establish the behavioral difference. Shipping that undo list requires proving all early exits, other observers and concurrent updates are handled. I prefer the local overlay because abandonment is then a drop. Check every consumer that reads the maps without taking the store lock before relying on that lock for visibility. Inspect wait credit, displacement and booking updates separately. Their meanings differ from a memory reservation.

For launch, split the result of register_launch into withdrawn, failed preparation and executable. Today preparation failure also returns Run, but prepared.and_then prevents execution. Keep the failure-recording path. Only successful persistence of Running for the current attempt may produce an execution permit. Keep expect_launch synchronized with cancellation. On commit error retain the last known durable state and surface recovery debt. A failed write cannot prove that a second refund write will work.

## Which machinery could go

* Combine the two constructions of a selected dispatch in submit_job_with_gate_auth and place_queued. Keep admission receipts specific to submit and ordering policy specific to queued work.
* Replace the duplicate claim cleanup implementations clear_job_claims and unplace_job_claims with one operation conditional on the owning attempt. Review cancellation, supersession, restart, pool refusal, maintenance, placement health and terminal completion. A delayed withdrawal for attempt A must leave a replacement B's reservation intact.
* Move job and attempt mutation to explicit write sets before retiring their two Written maps in [sqlite_store.rs](../../rust/crates/fleetd-fab/src/sqlite_store.rs). The remaining collections still have independent mutators. Replacing all eleven maps at once would expand the migration beyond what the evidence supports.

## Acceptance criteria for a production change

Run the four tests with the command in [Failure paths](FAILURE_PATHS.md). On the original code one passes and three fail. Also require successful dispatch and cancellation, an early return after one tentative selection, replacement while an old worker unwinds, an unrelated existing reservation, real SQLite rollback, restart with a durable Dispatched row, and a terminal commit failure. Hold the number of changed rows constant while varying resident jobs. Compare commit preparation time, peak allocations and admission latency. No performance or line reduction was measured in this experiment.
