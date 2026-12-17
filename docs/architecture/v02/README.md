# Fleet 0.2 · system map and development plan

**Proposed release promise** — A person and several native agents can carry work across projects, interruptions and upgrades. They can see which work is theirs, whether an action actually happened, what remains unknown, and which evidence permits a retry. A fresh single-user Linux installation is the first target. The same release must preserve existing work on upgrade.

**[Download the interactive map](https://raw.githubusercontent.com/emberian/fleet/study/system-archaeology-v0.1.1/docs/architecture/v02/fleet-map.html)** and open the saved HTML in a browser. This offline snapshot includes excerpts from the 0.1.1 source.

Use [the overview](system.tsv), [21 journeys](journeys.tsv) and [18 change packages](changes.tsv) together. The offline explorer joins them to the decisions, real source excerpts and interface inventories. Build from the checkout root with Python 3.11+ and Git. No provider, installed Fleet or running daemon is needed.

```sh
python3 docs/architecture/v02/build.py --output /tmp/fleet-map.html --json /tmp/fleet-map.json
```

Open the HTML locally. Start with **Prove and publish → Preview a test → Preview**. Expand a source excerpt to see the code after the build patches. Switch to **Decisions** and select **separate** for the behavior that should survive a refactor. Run the script without output options to check the map. The generated HTML embeds source and belongs with the checkout.

## The system in one picture

Arrows show work and evidence flowing through the running system. A Cargo dependency is a different edge. In particular, the front connects services through callbacks that their crates never import directly.

```mermaid
flowchart TD
  person[Person] --> web[Console]
  person --> cli[Staged Go clients]
  agent[Native agent] --> cli
  agent --> hook[Hook event]
  cli --> front[fleetd front]
  web --> front
  cli --> fab[fabd]
  hook --> policy[Rule host]
  store[Settings, culture and memory] --> policy
  front --> seats[Seats and sessions]
  front --> work[Tasks, custody and lanes]
  front --> chat[Rooms, reviews and cards]
  seats -->|holder evidence| work
  work -->|review selection| chat
  chat -->|verdict and delivery| work
  work -->|owner push| acts[Actuators]
  acts --> person
  seats -->|observations| plan[Planner]
  work -->|task union| plan
  policy -->|served events| plan
  plan -->|spawn guidance| policy
  policy -->|notes and decisions| agent
  clock[Bones clock] --> plan
  clock --> gc[Housekeeping]
  clock --> watch[Land monitoring]
  fab -->|job and attempt| runner[Worker and retained output]
  fab -->|LAND proposal| gates[Gates and publication]
  front -->|checkout land| gates
  work -->|claims| gates
  gates --> git[Destination Git ref]
  gates -->|conflict notice| chat
  runner -->|proof records| watch
  git -.->|proposed publication check| watch
  watch -->|report and observed tasks| work
  release[Stage, channel and follower] --> front
  release --> fab
```

The diagram collapses multiple transports and several asynchronous steps. A gate can refuse, a notification can be held, and a reader can miss a publication. The tested-tip metric in E13 in particular lacks the proof needed to count actual lands. The proposed boundary is to obtain that evidence directly.

### Where to change a decision

| Responsibility | Authority and lifetime | Other consumers and likely mistake |
|---|---|---|
| Invocation | Local parser owns argv and stdin. A front attempt joins concurrent requests. A domain receipt can survive the process. | [Verb ownership](../../../rust/crates/fleetd-front/src/words.rs#L40) is filtered through [mounted claims](../../../rust/crates/fleetd-front/src/duty.rs#L507). Nine names have conflicting Fleet and Fab duties. Neither lookup decides which local Go client ran. |
| Identity | Enrollment, current process, pane, session and lease each have different ends. | [Handoff and stale release](../../../rust/crates/fleetd-front/src/lib.rs#L635) both consult seats. Only the latter can free a lease and needs fresh holder evidence. A transcript filename cannot establish liveness. |
| Work | The task fold describes accountability. The custody book records time-bounded grants and a fence. Git readers also consume generation evidence. | [Handoff](../../../rust/crates/fleetd-tasks/src/handoff.rs#L87) spans representations. Stop creating new legacy mutations before converting old ones. Compare both projections before changing the authoritative writer. |
| Review | Live dispatch ledger for current IDs, immutable tip for computation, snapshot for historical debt. | [Chat reviewer selection](../../../rust/crates/fleetd-front/src/lib.rs#L746) and preread can see different revisions. A second lookup still needs coordination with publication. |
| Human decisions | Cards own the verdict and revision. Chat owns visible message IDs and read prefixes. Actuators own attempts at external delivery. | [One notifier already serves file and retry](../../../rust/crates/fleetd-front/src/lib.rs#L643). Unify queue binding, preserve separate outcome fields. |
| Guidance | The settings product resolves layers. Hook chains select executable rules. Store ranks entries. Hooks spend delivery allowances. | [The event observer](../../../rust/crates/fleetd-front/src/lib.rs#L963) feeds the planner. Explaining a rank or toggling a name establishes neither delivery nor active membership. |
| Resource use | Planner estimates demand and width. Fab admits jobs and reserves resources per attempt. Bones drives refresh and retained folds. | The [planner inputs](../../../rust/crates/fleetd-front/src/lib.rs#L924) join sessions and tasks. User capacity guidance cannot substitute for a committed worker allocation. |
| Proof and publication | Jobs record attempts. Gates evaluate a candidate. Git establishes reachability in a particular destination. | [Land composition](../../../rust/crates/fleetd-front/src/lib.rs#L1006) binds repository, claims, receipts, notifications and tasks. A green part, an accepted proposal and an observed commit are distinct. |
| Feedback | Land monitoring can create tasks, hooks can report friction, chat can wake a seat. | [Task adapter](../../../rust/crates/fleetd-front/src/landtasks.rs#L1) and [machine messages](../../../rust/crates/fleetd-front/src/landtell.rs#L1) close the loop. Replaying observations must not create new work every time. |
| Operations | Release owns selected files and activation. Running services report their own identities. Cleanup policy determines which resources need fresh reproof. | [Startup and GC](../../../rust/crates/fleetd-front/src/lib.rs#L704) coexist with follower and worker ownership. A fresh metric alone cannot release a resource. |
| Storage | Infra provides file replacement, locking, tails and bounded reads. The writer defines the meaning of replacement, append, trim and restart. | Reuse mechanisms when failure semantics match. A read cursor, accepted fold, published file and synced file are different milestones. |

## Why the apparent redundancy exists

The following incidents are recorded in source comments. They explain intent, independently of whether the present fix is sufficient.

* [Custody](../../../rust/crates/fleetd-tasks/src/custody.rs#L1) writes two expiries. A reboot invalidated monotonic timestamps. An older writer still sweeps grants with that field. Keep both until the last old writer is gone. Two lock names also point to one inode. Replacing them with two regular files would break mutual exclusion.
* [The clock](../../../rust/crates/fleetd-bones/src/clock.rs#L440) distinguishes ready from warm after hooks failed during a long opening pass. Reduce the work before warm. Preserve the observable distinction and measure first successful hook response.
* [Client staging](../../../scripts/build-kept-fleet#L30) describes concurrent edits colliding on a hand-maintained patch list. Moving to ordinary Go should preserve independent edits and provenance. A single manually edited mega-registry recreates that bottleneck.
* [Supersession](../../../rust/crates/fleetd-fab/src/engine.rs#L6930) compares placement after jobs on different hosts cancelled each other. Include required outputs in the equivalence fixtures before sharing the key encoder.
* [Seat launch](../../../rust/crates/fleetd-seats/src/duty/start.rs#L1209) records a previous duplicate process. Today a partial census can still let another one start. Move admission to the actual effect, then retire the disconnected prediction.

## What can contract

The 117 rows cover **decisions**, including both sides of some contracts. For instance C01, C02, E01 and X02 form one preview package. They do not imply four independent bugs. IDs here are local to this directory and supersede the earlier study's numbering.

| Disposition | Rows | Meaning |
|---|---:|---|
| Share | 34 | Choose one owner for a repeated rule or mechanism and migrate its readers. |
| Repair | 32 | Fix a contradiction or missing connection before consolidation. |
| Separate | 21 | Preserve different semantics. Share only lower-level operations with matching tests. |
| Retire | 19 | Candidate for removal after consumer and compatibility checks. |
| Investigate | 11 | Evidence is insufficient to choose a surviving implementation. |

The [observations](observations.tsv) distinguish existing 0.1.1 experiments from proposed checks, including the passing cache control and the limited landing trial.

The editable registers are [client and staging](client.tsv), [execution, gates and planning](execution.tsv), [clock, front, storage, release and cleanup](fabric.tsv), [people and work](people.tsv), [policy and recall](policy.tsv) and [cross-domain questions](cross.tsv). Columns are ID, domain, decision, source references, disposition, proposed change and discriminating test. Short paths expand under rust/crates/fleetd-NAME/src. The assembled prefix is the temporary patched Go tree.

## Development order

See the [implementation campaign](IMPLEMENTATION.md) for the first product demo, code changes, parallel assignments and integration tests.

The [change list](changes.tsv) assigns every row once. Its columns are stage, package, decision IDs, prerequisite packages and acceptance intent. A package is a coordination boundary. Ship individual fixes separately with regression tests. These are suggested engineering priorities, not claims of completed work.

1. **Contain incorrect effects on the current release.** Start Preview at the daemon because installed clients already send the wrong flag. Refuse locally on old peers. In parallel fix Launch, Resume and Publication using [the Linux probes](../probes/README.md). Keep any failed recovery visibly pending. Each fix should be backportable without a data migration.
2. **Make interrupted work recoverable.** Run Obligations, Ingestion and Claims against fault fixtures. Preserve a verdict after a DM, keep an unseen mention unread, reject a cancelled review, replay a rotated ledger exactly once, and show the actual build after restart. Record the head, observed effect and retained state independently of the command exit.
3. **Consolidate for 0.2.** Client precedes Commands. Work can proceed after Obligations. Policy follows Claims. Observations follows Resume. Cost follows Ingestion. Evidence needs both Ingestion and Publication. Start with one ordinary test command, one owner decision and one Work view. Diff old and new reads against the same captured input. Never run both writers for comparison. Migrate one caller set and delete its old route before expanding.
4. **Defer the expensive bets.** Recall, Persistence, Retirement and Retention each need a specific proof before deletion. A dormant public API, an unobserved external publisher and a dead private helper are different cases. Keep old records readable. For on-disk changes prove restore from a disposable pre-upgrade copy, document the last compatible reader, and refuse unsupported downgrades before writes.

**First integrated trial.** On fresh single-user Linux, install without Fab, open the local console, initialize local Fab, and register two disposable repositories. Have two native seats hand off one task. While reviewing a pinned tip, cancel it, append a mention behind an open tab, and restart the front after recording a verdict. Run a preview and apply as separate controls. Refuse one push after a green test and land another. Compare the CLI, console HTML, JSON, job store and destination ref. Repeat after upgrading a populated 0.1.1 fixture with an outstanding claim, incomplete dispatch and a pending delivery. The human should see only genuine unresolved work, along with an explicit unavailable state for any failed reading.

**Performance and size.** Hold inputs fixed across builds. Measure cold start to usable hook, idle CPU and resident memory, p50/p95/p99 response times, bytes read per clock turn, time waiting for the store and number of touched versus scanned jobs. Repeat with a growing finished history at constant live load. For Work compare cold, warm and two simultaneous filters. Track retired independent writers, duplicate classifiers and compatibility branches alongside production lines, test lines, vendor and generated code separately. Exclude the assembled copy from source totals. There is no defensible 200–300k forecast or measured speedup yet.

## Coverage and blind spots

At 3d5defe the explorer indexes 1,734 tracked release files including two images, plus 359 assembled files. The study directory is excluded. It extracts 58 direct local Cargo edges, 414 effective verb names, 102 front route rows, 106 Fab dispatch names, 209 timer declarations, 36 static pages, 4,030 shipped setting entries and 52 rule-manifest files. The two Go tables contribute overlapping declarations. The schema list is declaration evidence only.

**Counterexample to treating the index as a call graph.** The socket ledger labels hook unavailable. [The server](../../../rust/crates/fleetd-front/src/server.rs#L1833) selects it before generic handling. Whether an engine is available is a runtime question. Similarly a timer can be registered without a mounted body. Pure source scanning cannot resolve an externally supplied rule or a downstream Rust caller.

The generator replays patches, checks references and line bounds, links every journey to the overview, and checks unique decision allocation and dependency order. It cannot verify that an edited line retains its meaning. Refresh anchors and review extracted registry formats on upstream changes. The [released-binary comparison](../CODEX_REVIEW.md) and [probe results](../probes/README.md) identify executed evidence. Other failure cases here are source traces and proposed tests. Remaining work includes command-by-command runtime coverage, external consumers, real process-manager handover, actual multi-host recovery, upgrade trials and workload measurements.
