# What did arbiter-synthesis establish?

**Technical prior-art review · 31 December 2026**

[Free Computation source snapshot, 265729b](https://github.com/freecomputation/arbiter-synthesis/tree/265729bd59a080f4d85cf1647f7df39e30990885) · [Published result](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/docs/milestone-7.md)

## Verdict

The main theoretical principle is classical. Two histories must remain distinguishable if the same continuation requires different responses. Kalman explicitly constructed a state space from this equivalence in lectures delivered in 1968, crediting Nerode in 1958. Moore had already given a closely related machine-reduction construction in 1956. Hardware implementations of arbitration and operating-system functions also predate this project.

The repository's strongest contribution is an unusually concrete experiment. It takes a resource model through controller synthesis, admission changes, failure, exact state minimization and circuit generation. It records enough detail to reproduce the results. The most promising mathematical claim already present is the exact state bound for a deterministic, work-conserving online arbiter in Milestone 2. I found several very close antecedents and no identical statement covering all of its hypotheses. Much of the proof follows directly from earlier results.

The review produced an additional result. The 14 states that disappear from the failure-aware machine at the published issue limit all remember a turn that can never be used. The exact count generalizes to other limits. Sections 3–5 derive and test that claim. It is specific to this protocol and was derived during this review. The public repository reports the two-issue case.

**Priority remains unverified.** The search included primary literature in automata, systems theory, scheduling, concurrency, operating systems, bus logic and reactive synthesis, plus public patent examples and technical standards. A differently worded theorem or unpublished implementation could precede this work. No claim of patentability, exhaustive coverage or world priority follows.

## 1. Comparison with earlier work

### Memory, coordination and the kernel question

[Moore, 1956, Theorem 4, pp. 142–143](https://www.cs.cmu.edu/~cdm/resources/Moore1956-gedanken-experiments.pdf#page=16) constructs a reduced machine using classes of indistinguishable states under his strong-connectivity and experimental assumptions. [Kalman, `3, definitions 3.14–3.15](https://ntrs.nasa.gov/api/citations/19700032148/downloads/19700032148.pdf#page=41) gives the particularly close input-history version. For a machine with transition outputs, [Berkeley's state minimization notes](https://people.eecs.berkeley.edu/~newton/Classes/CS150sp98/lectures/week8_1/week8_1_6up.pdf#page=2) describe equivalence, refinement and pairwise checks. These are the foundations of Milestone 7. The explicit output interface matters. A theorem about language acceptance alone would miss the distinction between grants, tickets and error codes.

[Engler, Kaashoek and O'Toole, 1995](https://pdos.csail.mit.edu/6.1810/2017/readings/engler95exokernel.pdf) separated resource protection, ownership and revocation from policy in the exokernel. Their design retains a kernel. [Bailis et al., 2014](https://www.cs.cmu.edu/afs/cs.cmu.edu/academic/class/15712-f17/www/papers/bailis14.pdf) study when specific database operations and invariants require coordination. Their replicated-data model differs from same-round scheduling. Both lines of work address parts of this project's broader question about when coordination is required.

The physical location of remembered information is a separate issue. [Anantharaman et al., 1986](https://www.cs.cmu.edu/~emc/papers/Conference%20Papers/Compiling%20path%20expressions%20into%20VLSI%20circuits.pdf) compiled synchronization rules into VLSI circuits, including readers and writers. [Oosako et al., 2018](https://ist.ksc.kwansei.ac.jp/~ishiura/publications/C2018-10.pdf) synthesized hardware for tasks and RTOS services. The project's hardware result is an implementation of its specified protocol. The circuit presupposes serialization of inputs and truthful device reports. It does not solve every job of an OS.

### Milestones 1 and 2 · When does arbitration become necessary?

Two-party priority toggles and synthesized finite arbiters have a long history. See [US 5,146,596, Tables I–II](https://patents.google.com/patent/US5146596A/en), [Finkbeiner and Klein, examples 1 and 2](https://finkbeiner.groups.cispa.de/_assets/paper.DJ2gK4rF.pdf), and [Bansal, Namjoshi and Sa’ar, `7.2.3](https://suguman.github.io/Papers/POPL20.pdf). Their timing, allowed outputs and fairness assumptions differ. In particular, conventional last-winner arbitration can change priority on a solo request. Here the turn survives every uncontested round. The enumeration of two accepted tables out of 1,679,616 is a reproducible fact about the chosen encoding. The public code does not establish priority for the one-bit arbitration idea.

A three-client conflict that escapes every pairwise test is already captured by conflict hypergraphs. [Sarkar and Sivarajan, 1998](https://repository.upenn.edu/bitstreams/81a2835f-e476-4ab5-9a11-d42dc5393490/download#page=2) treat minimal forbidden sets as hyperedges. [Li, Kim and Negi](https://users.ece.cmu.edu/~negi/publications/preprints/hypergraph.pdf) study maximal scheduling under higher-order interference. [Ganesan](https://arxiv.org/pdf/1910.01909) gives an explicit three-link example in which every pair works. The project's pool example is a direct illustration.

The closest theoretical precedents for the exact controller bound are discussed in `2.

### Milestones 3 and 4 · What survives retirement?

The [actual runtime](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/src/ownership.rs) can drop the winner-selection table immediately when admission becomes compatible. The code still holds the original catalog, ownership mask, queue, failure bits and serials. Dispatch still checks the union of live and proposed grants. The system has retired one scheduling policy while continuing to enforce safety.

| Prior work | Overlap and boundary |
| --- | --- |
| [Franke et al., 2002](https://courses.cs.vt.edu/cs5204/fall05-gback/papers/futexes-ols2002.pdf) and [Linux futex documentation](https://man7.org/linux/man-pages/man2/futex.2.html) | A user-space lock word can remain while the kernel-side waiting structure is transient. This is a close architectural analogy with a different eligibility rule. |
| [Golubcovs, Mokhov and Yakovlev, 2008, p. 3](https://apt.cs.manchester.ac.uk/async/events/ukforum20/papers/2_3_Stanislavs_Golubcovs_Arbiter_Design.pdf#page=3) | Central arbitration logic becomes available for reuse while the granted handshake is still live. The circuit retains grant masks. Reuse differs from unloading an admission-derived table. |
| [Herder, MINIX 3 dissertation, `3.3.2](https://www.minix3.org/theses/herder_phd_thesis.pdf#page=67) | A failed driver can leave DMA in progress. Memory reuse must respect the remaining device activity. |
| [Goossens et al., 2013, `6](https://www.akesson.nl/files/pdf/goossens13-codes.pdf) | Reconfiguration responds to client-set changes. Departing clients are drained before switching. This project instead changes admission immediately and keeps old holdings visible to the safety check. |
| [Cheng et al., EASY, 2019](https://cas.ee.ic.ac.uk/people/gac1/pubs/JianyiFPGA19.pdf) | Compile-time verification permits arbiters to be simplified or eliminated. This project changes policy in a live runtime. |
| [Preslan et al., 2000](https://www.usenix.org/legacy/publications/library/proceedings/als00/2000papers/papers/full_papers/preslan/preslan_html/index.html), [Burrows, 2006, `2.4](https://www.usenix.org/legacy/event/osdi06/tech/full_papers/burrows/burrows_html/index.html) and [RFC 5661, 2010, ``12.7.2–3](https://www.rfc-editor.org/rfc/rfc5661.html#section-12.7.3) | Storage fencing, generation checks and delayed I/O after loss of access rights are established design problems. A matching serial identifies work. The truth of a stop confirmation still comes from outside this model. |

### Milestones 5 and 6 · Independent controllers and hardware

Let variable yᵢ mean that client i did not receive a grant. Each minimal conflict C contributes a clause requiring at least one yᵢ in C to be true. Feasibility is exactly the conjunction of these clauses. Minimal conflicts make this a positive formula with no redundant clauses. The connected-component argument immediately preceding [Dalvi and Suciu, 2012, Corollary 8.14](https://homes.cs.washington.edu/~suciu/jacm-dichotomy.pdf#page=69) yields the factorization. A client absent from every clause is unconstrained. [Finkbeiner, Geier and Passing, 2021, `5](https://arxiv.org/pdf/2103.08459) also use dependency components to break up reactive synthesis. The exact census of 288 split profiles is useful for this catalog. Component factorization has substantial precedent.

Even the term *arbiter synthesis* was in use by [Ouaiss and Vemuri, 2000, `5](https://past.date-conference.com/proceedings-archive/2000/DATE00/PDFFILES/08A_2.PDF). [Bloem et al., 2007](https://www.cse.chalmers.se/~piterman/publications/2007/BGJPPW07.pdf) synthesized a bus arbiter from formal requirements. The [eight synchronous designs](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/results/milestone-6.md) and [one protocol circuit](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/results/milestone-7.md) document the project's own engineering contribution. Synthesis, functional simulation, routing and packing were reported. There was no physical FPGA trial.

## 2. Strongest candidate already in the repository

### Minimum controller states for live requests

Take a finite nonempty set of clients. Assume that every singleton fits, that removing clients from any feasible grant preserves feasibility, and that every subset may request in each round. The controller sees the current requests. It must grant a feasible subset of them, admit every further requester that can fit without displacing winners, and eventually serve every continuously requesting client. All scheduling history is internal to a deterministic finite controller. A direct path has one implicit state.

Let k be the least number of feasible sets covering the clients. The [Milestone 2 construction](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/docs/milestone-2.md) gives exactly k states. It also serves every continuously requesting client within k rounds and holds its phase whenever it serves all requesters.

1. **Lower bound.** Apply full demand forever. On the eventual cycle, every client has to win somewhere. The cycle's grants cover the clients, so the cycle needs at least k distinct states. Likewise no bound below k rounds can cover all clients under full demand.
2. **Upper bound.** Rotate through a minimum cover. Give the current group's requesting members priority and extend the grant greedily to an inclusion-maximal set. Every denial advances the phase. Every continuously requesting client therefore reaches a reserved turn or wins earlier. No state change is needed when all requests fit.

The covering number itself is classical. By deleting duplicate memberships, a cover becomes a partition without adding groups. This is exactly the chromatic number of an independence system in [Zhou, 2009](https://www.sciencedirect.com/science/article/pii/S1572528608000698). Equivalently, color the vertices so no minimal conflict has just one color.

Three particularly close sources narrow the priority claim.

- [Ehlers, 2010, `3.2](https://www.ruediger-ehlers.de/papers/lata2010.pdf) connects small covers with short recurrent cycles in generalized Büchi automata. For the full-demand analogy, take grants as vertices and require each client's set of winning vertices to recur. This captures the covering argument, with a possible initial prefix.
- [Gąsieniec, Smith and Wild, 2024, Proposition 13](https://drops.dagstuhl.de/storage/00lipics/lipics-vol291-fun2024/LIPIcs.FUN.2024.15/LIPIcs.FUN.2024.15.pdf#page=11) establish an exact equivalence between the service period and edge coloring in the unweighted matching case.
- [Mendoza-Cadena et al., 2026, `2.2](https://arxiv.org/pdf/2602.11826#page=9) define recurring service on arbitrary set systems. With common period k, one window must cover everyone, and repeating a cover suffices.

The specific online combination of minimum internal states, arbitrary arrivals, maximal grants, a tight continuous-service bound and retention of the phase on uncontested rounds is the interesting part. I found no source explicitly stating all of it together. The small proof gap from existing work warrants modest claims. The argument works for arbitrary finite catalogs satisfying those premises. The implemented census is limited to four clients and three resource types.

### The price of strictly local turns

[Milestone 5](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/docs/milestone-5.md) compares a centralized minimum of two states with four states for two independently turning pairs. It proves the product for the precise tables it builds. The following extension identifies the hypothesis that makes the gap unavoidable.

For independent blocks with cover sizes kᵢ, a centralized schedule needs max kᵢ states. Projecting a global cover gives the lower bound. Padding shorter local covers and combining them position by position gives the upper bound.

Suppose each deterministic block observes only its own requests, has no external time source and **retains its local state on idle input**. Its full-demand cycle must contain at least kᵢ distinct grants, since repetitions alone cannot reduce the cover size. Select a reachable local state for each of these grants. Any tuple of selected states is reachable by driving one block at a time and leaving the rest idle. A joint full request distinguishes every tuple by its output. At least ∏ kᵢ states are required, and independent copies of the cover construction attain that bound.

Remove the idle rule and two pair arbiters can both alternate priority on every clock tick, always staying aligned. They need only two joint states for continuous service, though a gap can now change the next winner. This counterexample explains why the observation and timing assumptions belong in the statement. This broader argument is a review extension. It does not establish that no earlier author proved the same lemma.

## 3. New analysis of the published 277-to-263 reduction

### Exact claim and scope

Fix the two-client exclusive-device protocol of [Milestone 7](https://github.com/freecomputation/arbiter-synthesis/blob/265729bd59a080f4d85cf1647f7df39e30990885/docs/milestone-7.md). Let m ≥ 1 be the lifetime issue limit per client. The published finite search fixes m = 2. The mathematical family below allows larger m, with completion and fence probes for every serial from 0 through m + 1. The outer values test rejection. The Rust runtime uses 64-bit serials. The companion program uses small limits that fit its encoding.

Each client can be excluded, admitted and ready, queued, or, in the failure model, failed. At most one owns the device. Its operation may survive exclusion or failure. A change in admission cancels revoked queue entries and resets the turn to B first. Unchanged admission, idles, blocked dispatches and solo grants preserve the turn. A tie toggles it. A confirmed fence requires failure and a matching last issued serial. Completion requires a matching live ticket. Commands are serialized, issued serials never reset, and a new runtime instance lies outside the experiment.

The **compact** observer sees acceptance or rejection and the grant mask. The **detailed** observer also sees errors and outgoing ticket numbers. Neither reads diagnostic state. A state count is the minimum number of behavioral classes to implement that exact response function for every input word. Alternative policies, alternative contracts and a diagnostic view of every private field are different problems.

| Protocol | Reachable configurations | Minimum compact | Minimum detailed |
| --- | ---: | ---: | ---: |
| Base | 29m² + 16m + 4 | 29m² − 10m + 5 | 29m² + 6m + 10 |
| With failures and fences | 48m² + 38m + 9 | 48m² + 28m + 15 | 48m² + 28m + 15 |

Two effects explain the table.

- Once either client has used all m issues, no future input can cause another tie. The next-winner bit loses all influence. Exactly 10m − 6 redundant configurations disappear in the detailed models and in the failure-aware compact model. At m = 2 this explains all 14 merges.
- In the base protocol, compact responses can also hide whether an exhausted client is admitted. Submission fails either way. Detailed errors expose the difference, adding 16m + 5 classes. With failure reports, that distinction becomes observable even through the compact interface. After completing any live operation, only an admitted healthy client can newly fail. That is why both failure-aware counts agree.

This concerns observability through the chosen commands. Adding failure does not, in general, reduce the memory required. The general idea of discarding state that cannot affect future behavior predates the project, including in [dead-variable reduction for concurrent specifications](https://www.sciencedirect.com/science/article/pii/S0304397505006146). The formulas and their precise explanation are the candidate contribution.

## 4. Derivation

### Counting configurations with the initial priority

Let N count possible local records for a nonholder, and H for a holder. Each record contains status and issue count. A nonholder's counter can be 0 through m, but a queued client must be below m. An owner must have a positive count and cannot be queued. With no owner there are N² possibilities. With a specified owner there are HN, giving N(N + 2H) in all.

| Initial-priority counting rule | N | H |
| --- | ---: | ---: |
| Base, before merging | 3m + 2 | 2m |
| Base, merge the two exhausted admission cases | 3m + 1 | 2m − 1 |
| With failures | 4m + 3 | 3m |

For example, in the failure model a nonholder has three nonqueued statuses at m + 1 counts and one queued status at m counts. An owner has three possible statuses at m positive counts. The base model omits failure. Every counted tuple is reachable. Use solo issues and completions to build counters, leave the required last operation in flight, apply failures and admission changes, then queue the desired clients. These actions need no tie.

### Counting configurations where A goes first

The alternative priority requires both clients admitted and at least one tie won by B. If A has never issued, it must still be queued. If B holds its first operation, A must still be queued as well. Otherwise A could not have left that queue without completing B's operation or changing admission and resetting the turn.

For nonholders, A therefore has 2m possibilities and B has 2m − 1. Either holder has m possible serials. When B holds serial 1, remove the m combinations where A is ready instead of queued. Summing the no-owner, A-owner and B-owner cases gives

**2m(2m − 1) + m(2m − 1) + 2m² − m = 8m² − 4m.**

These conditions are sufficient. If A is queued, build the counters up to B's last issue, let B win a tie and leave A waiting. Complete or retain B as needed. If A has to be ready or holding, build A to one issue short, let B win the tie, complete B and issue A alone. Retain A or finish it. If B must now hold, reserve one last solo B issue after A finishes. This is possible because B's target serial is then at least two. Add any remaining permitted queue entries.

The turn remains observable only while both counters are below m. Nonholder counts then become 2m − 1 for A and 2m − 2 for B. Each holder has m − 1 possible serials. The B-first-issue exception removes m − 1 combinations. Thus the extra distinguishable states are

**(2m − 1)(2m − 2) + (m − 1)(2m − 2) + (m − 1)(2m − 1) − (m − 1) = (m − 1)(8m − 6).**

This gives zero at m = 1. Add the raw alternative-priority count to the initial-priority count for reachability, or add the observable alternative-priority count to the corresponding row for minimization. At m = 2 the failure model has 253 initial-priority states and 24 alternative-priority states. Only ten of those 24 require separate behavior.

### Why no other states merge

To show two configurations differ, it suffices to find one input suffix that separates them. The following are alternative probes selected for the pair under consideration. They do not have to be run in sequence.

1. A completion for one live owner and serial tests that exact holding. A matching fence tests a failed status and its serial. When holdings agree, a completion can clear the common holder.
2. To test whether i is queued, configure i alone, release any common holder and dispatch. A queued i survives a configuration retaining i. Neither a new queue entry nor a new grant can appear on the other path without a submission. If i is failed in only one configuration a fence already distinguishes the pair.
3. To distinguish unequal counters in the base model, admit just i and submit if needed. An exhausted count rejects. With both counts below the cap, release the other owner if necessary and issue i. Detailed tickets now differ. In compact mode, submitting a completion with one of the two resulting serials succeeds only on the corresponding path. With failure events available, an eligible or excluded healthy nonholder can instead be admitted, reported failed and probed by a fence with one of the serials.
4. To test admission after clearing a holder, submit a nonqueued client with budget. A queued client is already admitted. At exhaustion, detailed rejection codes distinguish exclusion from a spent budget. In the failure model, report the healthy client failed after any holding ends. In compact base mode, exhausted admission is permanently irrelevant.
5. If all relevant fields agree except the turn and neither counter is exhausted, both clients are admitted. Complete any holder, submit the missing requesters in one mask if necessary and dispatch. The two grants differ.

Conversely, erasing the turn after exhaustion never affects a response because no tie can recur. In compact base mode, erasing exhausted admission cannot change a grant or make a submission succeed. It can change whether configuration resets a turn, but that turn is already irrelevant. These equivalences are preserved by every input. Together the probes and the erasures prove the minima.

### A second, testable consequence

The longest shortest input needed to separate a pair of distinguishable configurations is bounded independently of the cap once m ≥ 2.

| Model | Maximum shortest separating length |
| --- | ---: |
| Base compact | 5 events |
| Base detailed | 4 events |
| Failure model, either interface | 3 events |

The probes above give the upper bounds. For a matching lower bound, take B holding serial 1 and A excluded, with A having issued zero times in one history and once in the other. Both histories are reachable by solo requests. Both A counts are below m. In the base model the earliest differing issued ticket needs admission, submission, B's completion and dispatch. A compact observer needs one more command to test the new serial. In the failure model, admit A, fail A and test a fence through serial zero. Before the third command A cannot be made to expose its counter by failure and recovery, and B still prevents any shorter issue-based test.

## 5. Computational check and reproducibility

The accompanying Rust checker uses the published runtime through its public interface. It replays a witness prefix for each reached configuration, tries every event, and computes equivalence classes by refining output and successor signatures until stable. It checks the predicted equivalence relation in both directions for every reachable state. It also measures how many refinement rounds are needed. The checker is a separate experiment on the existing runtime. It does not independently implement the runtime or prove priority.

| m | Base reachable | Base compact | Base detailed | Failure reachable | Failure minimum, either interface |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 49 | 24 | 45 | 95 | 91 |
| 2 | 152 | 101 | 138 | 277 | 263 |
| 3 | 313 | 236 | 289 | 555 | 531 |
| 4 | 532 | 429 | 498 | 929 | 895 |
| 5 | 809 | 680 | 765 | 1,399 | 1,355 |
| 6 | 1,144 | 989 | 1,090 | 1,965 | 1,911 |
| 7 | 1,537 | 1,356 | 1,473 | 2,627 | 2,563 |
| 8 | 1,988 | 1,781 | 1,914 | 3,385 | 3,311 |

All 16 graphs matched the formulas and predicted equivalence classes across **661,340 state/event pairs**. At m = 1 the separating depth was two in all cases. The m ≥ 2 depth bounds matched at each tested cap. I also reran 17 existing tests covering the bundle plans, composition, ownership and persistence. The repository remained unchanged.

Save the companion file next to the clone directory. With Rust 1.85.1 and Cargo installed, the following uses a fresh checkout.

```sh
set -eu
git clone https://github.com/freecomputation/arbiter-synthesis.git
cd arbiter-synthesis
git checkout --detach 265729bd59a080f4d85cf1647f7df39e30990885
export CARGO_TARGET_DIR="$PWD/target"
cargo build --offline --locked --release --lib
rustc --edition=2021 -D warnings -O \
  --extern arbiter_synthesis="$CARGO_TARGET_DIR/release/libarbiter_synthesis.rlib" \
  ../arbiter_audit.rs -o "$CARGO_TARGET_DIR/arbiter_audit"
"$CARGO_TARGET_DIR/arbiter_audit"
```

## Research recommendation

Lead with a precise question. **Which facts about an earlier grant can a controller safely forget, and which commands make those facts observable again?** State the minimum-state results for the exact protocol, include the hypotheses on local observations and idle behavior, and publish the full enumeration as supporting evidence. An appropriate working title is *Minimum State for Arbitration and Outstanding Ownership Under Changing Admission*.

For a broader result, vary the issue limits independently, compare other arbitration policies and change what a failure report reveals. The central scientific test is whether the same explanation survives those variations. The present results justify a protocol-specific technical note and a reproducible benchmark. They do not establish a new universal law of operating systems.
