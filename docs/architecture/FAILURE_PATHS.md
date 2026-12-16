# What a successful operation proves in Fleet

The December 16 study examined runtime source at `887ae3e`. Five groups of Linux experiments below exercise the points where one component's output becomes the next component's authority. They are failing contract tests. The host and executor fixtures do not start real agents or remote jobs.

## Starting a seat

The same live process is present in both halves of the experiment. With a complete census, `seat resume` refuses. Add one unclassified PID. The census now says Unknown, and the real duty calls the test pane host with the old process alive. It returns success.

[process_gone](../../rust/crates/fleetd-seats/src/wake.rs) checks incompleteness before positive matches. [start_seat](../../rust/crates/fleetd-seats/src/duty/start.rs) rejects Live alone, then prepares the home, places the pane and calls start. Its later record comparison can protect metadata but cannot retract a process already launched. The separate [may_start](../../rust/crates/fleetd-seats/src/lifecycle.rs) explicitly refuses Unknown. No call to it was found in the tree.

The requirement to preserve is mode-specific. Ordinary activation needs proof that another copy won't be started. Replacing relaunch requires confirmation of the old stop. An intentional fold can prove a successor while the predecessor still exists. Make each mode consume an explicit admission result. Exercise two competing starts that both observe absence before assuming that a fresh census alone is sufficient.

## Accepting a job versus launching an attempt

[Immediate admission and queued dispatch](../../rust/crates/fleetd-fab/src/engine.rs) both persist a Dispatched attempt. Preparation may create a checkout. Under the store lock, register_launch checks current attempt, cancellation and drain state. In spawn_attempt the Running transition's commit result is discarded before expect_launch and execute.

The test injects a writer-fence failure at precisely that commit. The test store restores Dispatched like [SQLite rollback](../../rust/crates/fleetd-fab/src/sqlite_store.rs). The executor's marker is written. Recovery can interpret Dispatched as never launched and refund it. The test establishes the precondition for a repeated job, without demonstrating a second execution after a real database restart.

Both dispatch paths could share one transaction returning a launch permit only after durable success. Handle failed commit by settling local launch bookkeeping and prepared resources without executing. Preserve the separate cancellation race between successful commit and child creation. Also test the ignored completion commit before assuming resource accounting is repaired.

## An approval disappears when its DM succeeds

[The web verdict](../../rust/crates/fleetd-console/src/decisions.rs) records the owner's decision, then asks [Cards](../../rust/crates/fleetd-chat/src/owner_cards.rs) to deliver it. The card progresses from decided to delivered. [approved_at](../../rust/crates/fleetd-tasks/src/goalcriteria.rs) accepts only decided, even with the same owner, affirmative choice, timestamp and revision.

The test creates a real card and local chat store. Immediately after decide the goal reader returns the approval time. Immediately after the DM it returns None. The verdict still exists. Delivery changes what a different subsystem believes about authority.

Derive the approved revision from the standing owner verdict and separate its delivery state. Check successful and failed DM, redelivery, stale revision, and actual withdrawal. Keep the distinction between evidence a seat reports through measure and evidence a runner observed. The current measure command stores the supplied value and description.

A related recovery gap merits separate treatment. [Record::covered](../../rust/crates/fleetd-tasks/src/record.rs) tells the operator to reconcile a pending fence. The reconcile arm of goalcriteria::execute checks the cursor's hex syntax and returns success before opening the record. The inspected arm cannot establish that either the retained bytes or fence changed. This is source evidence.

## Same contents, different commit

The native [Lander](../../rust/crates/fleetd-gates/src/land/lander.rs) checks the candidate against remote history. The [Fab bridge](../../rust/crates/fleetd-gates/src/bridge.rs) can reconcile by tree. The [door publisher](../../rust/crates/fleetd-gates/src/land/door/cli.rs) writes a publish intent before the external operation. Its train simulation has a separate role.

The bridge test creates sibling commits with identical trees in Git, seeds a Prepared receipt for one and calls reconcile_landed_retry with the other as destination and no expected base. The returned new_oid names the absent sibling. This tests the reconciliation function with an existing receipt. It does not reproduce a full concurrent push.

Tree equality is sufficient for some reuse decisions. A statement that a particular reviewed commit landed needs an ancestry witness. Return separate outcomes for those facts. Also distinguish approval of the check catalog from signed participant consent. The examined Fab LAND job insertion writes a placeholder agreement reference. The walkthrough already landed a configured test-gated change without a meld. Determine the required review mode before treating a participant signature as a universal admission condition.

## Stop times use two orderings

The SubQ observation review found that the planner uses parsed instants to bound a history scan and string comparison in [Census::notified](../../rust/crates/fleetd-planner/src/census.rs). A fractional second sorts before the trailing Z of the same whole second. The existing backward-scan fixture still found the exact stop at 11:59:50.5Z, yet notified returned false against 11:59:50Z. The parser and storage fixtures were unchanged.

Keep the original timestamp for display and compare normalized instants when selecting the latest stop and testing the cutoff. Test mixed offsets and precision, invalid timestamps, and ties across history chunks. The effect on actual agent counts depends on which timestamp formats the harness produces.

## Running the witnesses

Use a disposable Linux checkout at the runtime revision with these probe files available. The commands add test modules to that copy only. The [Fab rollback study](DISPATCH.md) includes a passing control alongside the failing assertions. Run individually from the repository root.

```sh
git apply docs/architecture/probes/identity-unknown-start.patch
git apply docs/architecture/probes/fractional-stop.patch
(cd rust && cargo test --locked -p fleetd-planner --lib follow_stops_expands_backward)
cat docs/architecture/probes/launch-after-failed-commit.rs >> rust/crates/fleetd-fab/src/engine.rs
cat docs/architecture/probes/goal-delivery-probe.rs >> rust/crates/fleetd-tasks/src/goalcriteria.rs
cat docs/architecture/probes/same-tree-reconciliation.rs >> rust/crates/fleetd-gates/src/bridge.rs
(cd rust && cargo test --locked -p fleetd-seats --lib archaeology_resume_refuses_incomplete_census_before_starting)
(cd rust && cargo test --locked -p fleetd-fab --lib archaeology_launch_commit)
(cd rust && cargo test --locked -p fleetd-tasks --lib archaeology_goal_delivery_probe)
(cd rust && cargo test --locked -p fleetd-gates --lib archaeology_tree_identity)
```
