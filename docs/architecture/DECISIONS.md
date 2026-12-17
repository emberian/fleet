# Decisions after checking Fleet 0.1.1

**Fix the boundary between preview and execution before recommending this release.** The published Linux client submitted a real job when asked for a plan. Then address dispatch and seat admission. Both can initiate work under conditions that other parts of Fleet interpret as evidence the work never started.

The [cross-system review](CODEX_REVIEW.md) adds a released-binary comparison, traces the land preview path and identifies which duplicated decisions can be removed safely.

The reviewed runtime is `3d5defe`. Sixty earlier model reports were hypotheses about `887ae3e`. Their saved source lists include 114 of 1,510 Rust, Go and TypeScript files in rust/crates, go and rules, or 7,889,874 of 39,571,405 bytes, plus scripts/install. None of the 408 Go files at that revision were supplied. Of the 114 paths, 112 changed bytes and one disappeared in 0.1.1. File inclusion measures what a reviewer could see. It establishes neither reachability nor behavioral coverage.

## 1. A plan can run the job

**Executed on the released binaries.** In an isolated unprivileged Debian 12 x86-64 environment under emulation, the release archive matched GitHub's SHA-256. The fixture had a fresh repository, local bare remote, registered project, initialized Fab and initially empty job list.

| Request | Client result | Independent observation |
|---|---|---|
| `fab test --plan -- true` | Invalid native test preview, exit 90 | A local TEST job appeared, one attempt, SUCCEEDED |
| `fab test --plan -- echo fleet-preview-check` | Same refusal | Second TEST succeeded. Its Fab log contained the marker |
| `fab land --dry-run --ref HEAD` with explicit Fab client root | No declared trunk, exit 2 | No new job. No publication demonstrated |

The [build](../../scripts/build-kept-fleet) applies 76 ordered patches to the base Go client. The assembled cmd/fabc/main.go near 1049 and [land.go](../../go/client/cmd/fabc/land.go) near 147 send dry_run on job.submit. [The Rust server](../../rust/crates/fleetd-fab/src/server.rs) at 1705 branches on preview. It handles dry_run separately for GC. The client checks the answer shape after dispatch. A better error message at that point cannot prevent an effect.

**Decision.** During mixed-version operation, decode the intent once before dispatch. Refuse unsupported or contradictory preview forms before submission. Have the client use the existing job.preview operation for supported placement plans. LAND needs a target/range preview with its own response shape. Until available, refuse early. Validate with old/new client and daemon pairs, checking job and attempt counts, request logs and remote refs independently of exit status. Check source upload separately. The first test preview uploaded source. Decide whether the preview contract allows that.

The separate fleet land path still calls merge in its preview arm at gates/src/land/lander.rs:1431. The earlier PR fixed that path on a different base. Test diverged HEAD, index and files again on this release. Do not assume fixing either client fixes the other.

## 2. Make effect ownership explicit

| Priority | Observed behavior | Decision and retirement condition |
|---|---|---|
| Dispatch | [Rollback fixtures](DISPATCH.md) still fail on both immediate and queued paths. Running commit failure reaches execute. | Stage claims in the scheduling pass. Later selections must see tentative claims. Publish after commit, and permit execution only after successful Running registration. Retire duplicate selected-dispatch construction once both paths pass the same rollback and replacement fixtures. |
| Seat start | [Resume fixture](FAILURE_PATHS.md) starts a second pane on incomplete evidence. | Reuse the pane-aware observation in seats/src/duty/observations.rs:339 for ordinary local starts. Compare against relaunch.rs:300,313. Preserve shell launch, remote observation, CLOSED rest and intentional successor overlap. Test two callers observing Gone before either starts. |
| Publication | The bridge can return a receipt for a different requested tip. | Compare the requested commit, recorded receipt tip and live destination for exact replay, plus scope, declaration and supplied base. Separate ancestry and equal content. Retain native Carried attribution and explicit peer review policy. |
| Goals | Notification changes whether approval counts and whether a retry recovers the original card. | Keep one authoritative verdict bound to a revision. Derive notification status independently. Reuse the same eligibility rule for reads and orphan recovery, with owner, task, version and content checks. Avoid duplicating approval in a second task document. |
| Task recovery | Record::covered directs an operator to reconcile. goalcriteria.rs:761–770 returns success after syntax checking. | Restore the recovery operation at the record owner. Require the matching intent, retained bytes and cursor. Recover an exact suffix once, then re-read. Until implemented, report unavailable. |

### Two new counterexamples on 0.1.1

**Goal retry.** A concurrent next-step change makes the proposal's task revision stale. The card is filed but the binding fails. The owner approves. Without DM delivery, retry recovers the original ID and one card remains. With successful delivery, retry binds a different ID and leaves two cards. The fallback in [propose_card](../../rust/crates/fleetd-tasks/src/goalcriteria.rs) searches only open and decided. Changing approved_at alone leaves this failure intact. Add stale criteria, changed owner and two competing proposals to the migration tests.

**Publication retry.** Use two real sibling Git commits A and B with identical files. Seed a Prepared receipt for A with A live. An exact retry of A succeeds. A subsequent proposal for B returns the receipt for A with reconciled_retry true. [propose_land](../../rust/crates/fleetd-gates/src/bridge.rs) resolves the requested tip at 644 but passes only its tree into reconciliation. Comparing the stored tip with the live tip would still pass. This is a coordinator test with a supplied receipt. It does not exercise a concurrent push.

To repeat in a disposable copy from the repository root, append each test module once.

```sh
cat docs/architecture/probes/goal-retry.rs >> rust/crates/fleetd-tasks/src/goalcriteria.rs
cat docs/architecture/probes/sibling-retry.rs >> rust/crates/fleetd-gates/src/bridge.rs
(cd rust && cargo test --locked -p fleetd-tasks --lib archaeology_goal_retry -- --nocapture)
(cd rust && cargo test --locked -p fleetd-gates --lib archaeology_requested_identity -- --nocapture)
```

## 3. Structural work worth doing

* **Work custody.** Keep accountability, actual claimant and temporary worktree rights distinct. Git supplies generation and former-holder information to commitguard/rail_push.rs:264 and lander/check_guards.rs. Migrate those readers before retiring branch metadata. Test a mixed native/legacy handoff with a failure midway. A custody change after a legacy append cannot make the preceding append atomic.
* **Recall.** Start with one scoped, versioned action query for capture, CLI explanation and live matching. The bundled door-notes rule is opt-in. The alternate StoreMount facade has no demonstrated live caller. Preserve separate prompt ranking and delivery policy. Remove the TS interpreter and index watcher only once both warmup constructors, scope reads, route/entry reads and any external publishers have migrated.
* **Capacity and time.** Planner Held stores inputs. BoardCache limits stale data to three TTLs. PageCache lookup can serve stale data while filling. Share the board query before changing any caching. Keep observation time separate from display time. The planner's fractional stop comparison needs one chronology in census.rs at 229, 343 and 818.
* **Release and cleanup.** The public upgrade script selects files and asks for a restart. Running-image proof, manager handover and completed adoption remain different evidence. Retention reproof depends on the policy. gc_retain.rs:1375,1854 limits it to owner-bound policies. A directory manifest identifies a unit and does not freeze the contents of each descendant. Preserve the distinction in review copy and fixtures.
* **Continuity.** Consolidate transcript discovery first. Preserve exact human text, tool pairing, off-chain history repair, unfinished-tail handling and live composer custody. Rename preserves identity within an enrollment. Re-enrollment creates new IDs. Define the intended collaborator lifetime before moving storage to those IDs.

## 4. What this changes about the size target

The strongest evidence for contraction is the repeated implementation of decisions at boundaries. A second implementation may be compensating for information lost earlier. Test that explanation by deleting one decision path and exercising every consumer. Keep a scorecard of retired writers, independent classifiers, recovery states, compatibility adapters, resident memory and tail latency. A 200–300k forecast would require broader coverage and measured changes across several domains. None of these experiments establishes that forecast.
