# Milestone 7 · What must persist?

The [general proof](minimum-state.md) now explains the 14 merges below
and gives exact counts for independent issue limits, two tie policies
and three rules for failure reports.

**Computation alone does not require an operating system.** In this
model, certain histories require different future decisions. The system
must preserve enough information to distinguish those histories until
the difference stops mattering. The proof does not dictate where to
keep that information or require a permanently executing software kernel.

[Retirement trace](../results/ownership.txt) · [Finite search](../src/bin/persistence.rs) · [Measured counts](../results/persistence.txt) · [Circuit](../results/milestone-7.md)

## A pair of histories

A and B can each use X. Both ask. B starts, A waits. B's admission is
revoked. The scheduling table disappears. Now consider two possible fifth
events, followed by the very same dispatch request.

| Observation | History 1 | History 2 |
| --- | --- | --- |
| Fifth event | Reassert A's admission | B's operation finishes |
| Admitted / queued | A / A | A / A |
| Last issued serials for A and B | 0, 1 | 0, 1 |
| Scheduling table | Absent | Absent |
| Owner | B | None |
| Required dispatch result | Wait | Issue A |

If both histories leave identical information available to the decision
maker, it must give the same answer to the same input. Issuing A in the
first history violates exclusion. Waiting in the second violates the
specified immediate issue rule. Even equal-length histories therefore
require at least one binary distinction. Consulting a busy flag on X
supplies that distinction at the device. A record of B's grant supplies
it in software. Dropping the scheduler is safe in both cases.

This argument relies on the service contract. With no progress requirement
a system could always refuse. With an external source of ownership facts,
the lower bound applies to the combined system and cannot be charged to
the local controller alone.

## General criterion

Fix a deterministic, total input/output contract and all observations
available at the boundary. Regard rejection as an output. Call two finite
histories equivalent if every common future input sequence produces the
same output sequence from that point on.

* Necessity follows by contradiction. Equal machine states with equal
  future inputs produce equal future outputs. Inequivalent histories
  must therefore map to different states.
* Sufficiency follows by construction. Store the equivalence class. For
  each input, emit its specified response and move to the class of the
  extended history. Equivalent histories have the same first response
  and equivalent extensions or a distinguishing suffix would separate
  them. This gives a well-defined machine.

For a finite number of classes, their count is the exact minimum state
count of a deterministic implementation of **those responses**. More
than one class means some information must cross an event boundary.
A reset to a single state is sound at a boundary only if every history
being merged has the same remaining behavior, given any information
retained elsewhere. This is the standard finite-state distinguishability
argument. It does not minimize across all possible scheduling policies
that might meet a weaker safety or fairness specification.

## Exhaustive instance

The production [runtime](../src/ownership.rs) supports four-client catalogs.
The history search fixes catalog 13, two clients using one exclusive X,
one queued or live operation per client and two lifetime issues per client.
Start with no admissions. Every step presents one event. Tickets are
scoped to this runtime.

| Event code | Input |
| --- | --- |
| 0–3 | Configure admission mask equal to the code |
| 4–7 | Submit mask equal to the code minus 4, including the invalid empty submission |
| 8 | Attempt dispatch |
| 9–12 and 13–16 | Complete A or B respectively with serial 0 through 3 |
| 17–18 | Report A or B failed |
| 19–22 and 23–26 | Confirm a fence for A or B respectively through serial 0 through 3 |

The first 17 events define the base machine. All 27 define the failure
model. Breadth-first exploration records one path to each reachable
state, then tests every event from that state. The key records admission,
queue, owners, failures, phase and both issue counters. Catalog and limit
are fixed. The current table is a deterministic function of admission,
so this key determines the entire transition behavior. Repeated visits
can be merged. Exhaustion covers arbitrary finite input histories, even
though issue counters have been bounded.

A [separate Rust model](../src/bin/persistence/reference.rs) uses explicit
client statuses and a single device owner. The two implementations agree
on every grant, rejection and successor, including rejected self-loops.
The detailed error category and outgoing ticket are taken from production.
Diagnostics that inspect the runtime's private history are excluded from
both response interfaces.

| Check | Base | With client failure |
| --- | ---: | ---: |
| Reachable states | 152 | 277 |
| State and event pairs | 2,584 | 7,479 |
| Rejected events | 1,685 | 5,686 |
| Minimum states for acceptance and grant mask | 101 | 263 |
| Minimum logical bits for that interface | 7 | 9 |
| Minimum states including error categories and issued tickets | 138 | 263 |
| Minimum logical bits for detailed responses | 8 | 9 |

Partition refinement groups states by their response and successor class
for every input until the grouping stops changing. A second test marks
pairs separated by an immediate response, then propagates distinctions
backwards. Both methods agree on every pair for both interfaces.

Even after every client has left, every operation has ended and every
failure has cleared, the example retains nine distinguishable classes.
Each client has independently consumed zero, one or two issues. Those
limits affect later admissions and submissions. Changing the ticket
namespace or lifetime rules changes the answer. The nine classes are a
consequence of this contract.

## What this says about a kernel

* Four readers can proceed independently. Mere multiplicity does not
  force winner selection.
* Three clients competing for two slots force coordination even though
  every pair is compatible. A requirement for bounded turns can force
  scheduling history.
* An unfinished grant can outlive that scheduling history. Revocation
  changes who may start work. It cannot by itself stop a device.
* Independent conflict groups can maintain separate state. The
  [composition experiment](milestone-5.md) gives 288 concrete profiles.
* The [compiled protocol](../results/milestone-7.md) implements every
  bounded failure-model response in a clocked circuit. It assumes an
  ordered event source and trustworthy device reports. It needs no
  software scheduler to compute the next response.

A persistent **software** supervisor becomes a design requirement if the
contract demands enforcement across client failures and the architecture
assigns the only surviving, authorized enforcement path to that software.
The requirement follows from those architectural premises. Other designs
can assign the task to device logic or divide it among independent
controllers. Neither a universal kernel nor a complete operating system
follows from the resource constraints alone.

These results concern deterministic arbitration and ownership. They
do not establish how to implement protection domains, virtual memory,
untrusted device access, distributed agreement or crash recovery of the
supervisor itself.
