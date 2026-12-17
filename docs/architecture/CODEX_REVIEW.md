# Where Fleet makes the same decision twice

Fleet 0.1.1, revision `3d5defe`. Read alongside the [executed failure cases](DECISIONS.md).

**Keep Fleet as the base for a multi-project workshop. Fix the connection between what someone saw and what Fleet subsequently does.** A person reads a room, an agent reviews a tip, a scheduler consumes a record. In all three cases Fleet already has the evidence it needs. It discards that evidence at a boundary, then another component reconstructs a different answer. These are good places to remove code and improve behavior together.

For a public release I would block on preview safety and the outstanding launch and admission failures in the [decision record](DECISIONS.md). For daily use I would next fix unseen chat and disappearing review work. A quiet console is useful only when silence means nothing needs attention.

## What ran

In a disposable Debian installation with the published x86-64 binaries, same account, repository and command, starting with two jobs:

| Environment | `fab test --plan -- echo review-control` | Independent check |
|---|---|---|
| `FAB_MIN_CORE_SPEED=1` | Exit 1, unsupported preview | Two jobs |
| Variable unset | Exit 90, invalid preview | Three jobs. The new TEST succeeded and its log contained `review-control` |

A placement preference selected the parser that decided whether the request could execute. [Staging](../../scripts/stage-fleetd) ships both clients. In the tree assembled by [build-kept-fleet](../../scripts/build-kept-fleet), follow cmd/fleet/gen5compute.go:119–146 and computeclient.go:24–33,109–119. The separate [fabclient](../../go/cmd/fabclient/main.go#L613) refuses early. Assembled cmd/fabc/main.go:937,1049–58 ships source and calls job.submit with dry_run. [Rust dispatch](../../rust/crates/fleetd-fab/src/server.rs#L1705) checks preview.

**Source finding with higher potential cost.** Assembled cmd/fabc/land.go:138–179 uses this same operation for `fab land --tip T --dry-run`, then can print “no submission was made” after the call. A declared trunk, available candidate, ordinary authorization and passing gates can lead through [proposal](../../rust/crates/fleetd-fab/src/land_bridge.rs#L197) to [destination ref update](../../rust/crates/fleetd-gates/src/bridge.rs#L774). No dry-run bit reaches the proposal. The earlier undeclared-trunk trial stopped before this point. No actual dry-run ref movement was observed. The separate `fleet land` checkout path needs its own test.

1. Protect installed clients at the server. Refuse unsupported dry-run submissions before admission. Refuse locally before shipping files on older servers. Placement preview alone cannot answer a target/range question.
2. Test all staged entry points against old and new daemons. Use an admissible candidate in a disposable trunk, prove apply works, then repeat from the same starting state with preview. Compare uploads, job rows, attempts, receipts and destination ref.
3. Materialize the 76 patches once. Move help, parsing and request construction for one verb at a time into ordinary Go. Keep the binary names while agreement publication and release checks still use them. Keep the terminal LAND job decoder. The current server returns a job and outcome, even though another client branch expects an operation ID.

**A trap in step three.** Adding `--artifact PATH` can switch a plain bound feature-branch test between two default supersession keys. Assembled cmd/fabc/supersede.go:26–42 joins fields with NUL. [The other implementation](../../go/fabclient/supersede.go#L40) tags and length-prefixes them. Neither explicitly includes required outputs. [The engine](../../rust/crates/fleetd-fab/src/engine.rs#L6928) checks key, actor, repository, project, input and placement. Its comment records earlier cancellations of proofs pinned to different hosts. Sharing a hash could newly cancel a job that owes an artifact. Define equivalent work first. Test overlapping queued and running pairs with different outputs, inputs and host pins, including pre-upgrade jobs. Keep gate and LAND exclusions.

## Two acknowledgements with opposite errors

**Chat advances too far.** [The browser](../../rust/crates/fleetd-console/assets/console_chat.js#L139) deduplicates trusted gestures using a rendered count but sends only the room. [The writer](../../rust/crates/fleetd-chat/src/ownerread.rs#L122) scans to the current end and saves the last ID. Draw through A, append mention B, scroll the old page. B can be marked read unseen. Reducing the cache TTL cannot close this interval.

Send the rendered prefix with a room generation and end ID. Validate against the existing room index, advance monotonically and refresh if the room was replaced. Delete the full-room rescan. Test two tabs out of order, equal-length rotation and an incomplete trailing row. Preserve gesture and focus requirements.

**Review stands still.** [Dispatch and owed](../../rust/crates/fleetd-tasks/src/owner/mod.rs#L289) share an entry point. Send and verdict still update the ledger that [preread imports once](../../rust/crates/fleetd-tasks/src/owner/preread/store.rs#L224). The empty-import test at line 589 explicitly preserves invisibility of later rows. Snapshot behavior is documented for owed. Its reuse for operational ID resolution is consequential.

* Import an empty queue, then send a dispatch. The live list can show an ID that preread cannot resolve. Give it a FIX verdict to test owed. An open dispatch alone does not establish a debt.
* Start with an existing row. [Preparation](../../rust/crates/fleetd-tasks/src/owner/preread.rs#L449) commits the import before loading reader configuration. Even a failed configuration load can leave that snapshot in place. On a later run cancel during computation. The [publication check](../../rust/crates/fleetd-tasks/src/owner/preread.rs#L706) compares the imported row twice.

Reuse [live lookup](../../rust/crates/fleetd-tasks/src/owner/dispatch.rs#L159) already called by review at line 252 and [parent selection](../../rust/crates/fleetd-tasks/src/owner/dispatch/send.rs#L351). Pin a full ID and tip, compute outside the lock, then validate current eligibility and revision at publication. Two unlocked reads alone leave a final race. Keep historical reports immutable and label their cutoff. Test cancellation both during computation and between validation and publication, plus restart after an empty import.

## The scheduler has the same problem inside one process

[The tail](../../rust/crates/fleetd-infra/src/tail.rs#L85) advances on read. [The clock](../../rust/crates/fleetd-bones/src/clock.rs#L1244) reads all ledgers and skips the body at line 1394 if any read failed. A good delta or rotation reset from A can disappear because B was unavailable. [Pace](../../rust/crates/fleetd-planner/src/publisher/mod.rs#L1060) has another failure point before feeding its four histories. A settings retry then sees advanced offsets. A later writer lock failure happens after feed, so replay on every error can double-count.

Stage cursor changes until the fold accepts input. Retry publication separately. Replace A while B fails, restore B without touching A, then compare with a cold fold. Repeat with faults before and after feed. Require old rows gone and each new observation present once.

A smaller performance experiment can proceed independently. [The land meter](../../rust/crates/fleetd-gates/src/watch/cap.rs#L42) subscribes to ledger bytes but ignores them and rereads proof jobs on each slice. [Runs](../../rust/crates/fleetd-gates/src/watch.rs#L890) already consumes the bytes. Use file change notification for the meter with its initial and periodic deadlines. Compare calls, bytes, final report and elapsed time on 12 MiB of aligned rows with a 4 MiB limit. Check a non-landed append still wakes it. Start timing before tail reads, which the current clock budget excludes. No speedup has been measured.

## What the workshop can trust

These are source findings and proposed acceptance tests. Each row identifies a separate implementation that could go away.

| User question | Where the answer changes | Change and proof |
|---|---|---|
| Did my candidate land? | [Native push tests](../../rust/crates/fleetd-gates/src/land/pushtests/job.rs#L45) emit PUSH-BEGIN. [Project metrics](../../rust/crates/fleetd-gates/src/watch/projectlands.rs#L112) look for PUSH-START or an explicit tested pair. They can also count a successful TEST tip as landed. | Declare base/head on submission and use publication receipts for lands. Retire both argv classifiers after replaying old jobs. Test a green part of a failed union and a refused push. Check scheduling consequences of adding serves. |
| Is that all my work? | [SQLite loading](../../rust/crates/fleetd-fab/src/sqlite_store.rs#L804) retains a global suffix of finished specs. [Listing](../../rust/crates/fleetd-fab/src/server.rs#L2190) pages resident ranks. Assembled cmd/fabc/main.go:1448 discards continuation. Project metrics skip failed detail reads. | Use a stable persisted ordering for history, keep direct get, expose incomplete coverage. Insert an older-sorting ID between pages, restart under a tiny window, then compare IDs with point reads. Fixing paging alone cannot repair the one-job classification error above. |
| Who needs help? | [Mood](../../rust/crates/fleetd-seats/src/moodsub.rs#L490) lets a fresh measured level reset the stale flag for an expired human rating. Failed history reads can look like no complaints. | Select the fresh human report once. Allow measurement to supply level only. Three distinct expired low ratings plus fresh flowing measurements should yield three level-4 seats and no revived complaint. After fresh complaints open, an I/O failure must hold them open. |
| What did I enable? | [Toggles](../../rust/crates/fleetd-front/src/togglecli.rs#L204) persist the full resolved order. [Hook selection](../../rust/crates/fleetd-hooks/src/chains.rs#L415) saves startup membership while facts refresh. Default lease-expiry and lease-lost lack shipped descriptors. | Derive status and selection from one settings generation. Distinguish requested, available and active. Change one optional rule on a running front, inspect the next eligible call, restart, then add a culture rule. Preserve deliberate full replacements. |
| Will a remembered instruction reach an agent? | [CLI matching](../../rust/crates/fleetd-store/src/store_act.rs#L207) reads scoped entries. The opt-in [hook reader](../../rust/crates/fleetd-hooks/src/facts/lane_stop.rs#L1261) can return empty without a filesystem index. No native publisher was identified. | Share a bounded scoped query. Retire the separate warmer and TS route parser after testing add, explain, enable, deliver, repeat and retract on a clean installation with no seeded index. Keep delivery budgets and latches separate from ranking. |
| Which build is running? | [Door mint](../../rust/crates/fleetd-release/src/door.rs#L629) writes sha with empty extras. [Fab identity](../../rust/crates/fleetd-fab/src/server.rs#L3452) reads commit. The follower preserves metadata. | Share manifest construction. Start separate processes from staged, minted and follower trees of the same build. Compare identities. Keep selection, restart and adoption distinct. |

## What size tells us

The 15 directories under rust/crates contain 840,333 newline characters including tests, comments, assets and data. Seats, gates and hooks account for 288,893 together. Even eliminating the entire Go patch mechanism and vendor tree would leave those Rust counts unchanged. A 200–300k production-line target needs a defined feature set and a separate count of production code. This review establishes no such savings.

One tempting deletion illustrates the problem. [Verb ownership](../../rust/crates/fleetd-front/src/words.rs#L19) reads migration rows and seven ordered maps. Replaying them yields 342 Fleet names and 72 additional Fab names. Nine shared names have different duties, including dispatch and preread. Fleet wins this particular lookup. [Timer registration](../../rust/crates/fleetd-bones/src/registry.rs#L80) uses duty5 instead. Of 209 timers, 37 gap rows still register, two dropped rows keep their explanation and one deleted row disappears. Filtering migration data by a single status would change behavior. Generate compact tables and compare all verb owners, longest-prefix results, timer registrations and reasons before archiving the narrative.

For a small workshop, start with a single cross-project list of things a human can act on. Each entry should open the exact message, reviewed commit or failed attempt and show when its evidence ends. Keep native agent loops and transcript formats. Make the first usefulness test a handoff across two repositories while a review is cancelled, a new mention arrives and one reader goes offline. Success means the other agent can resume the correct work and the human sees the new mention, cancellation and incomplete reading without reconstructing them from logs.

## Scope

Ten Codex readers divided 193 file bundles, 12 cross-system traces and 18 focused follow-ups. The 223 report paths were assigned exactly once. The input inventory covers 1,732 tracked text files and 359 assembled client files. Two PNGs were excluded from text analysis. Assembled files overlap the base and patches. The follow-ups cover 18 missing numbered references. These counts describe inputs. Readers checked selected claims against callers, implementations and tests. Only the Linux differential above was executed in this pass. No runtime changes or performance benchmarks are included.
