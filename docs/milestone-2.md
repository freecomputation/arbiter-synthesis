# Milestone 2 · Multiple clients and heterogeneous resources

Free Computation · Arbiter Synthesis

## Experiment and acceptance criteria

Four clients A–D request combinations of three resources in synchronous
rounds. An exclusive device X accepts one user, a pool P has two
interchangeable slots and object Y allows concurrent readers or one
exclusive writer. A client takes its entire bundle or takes nothing.
Each grant finishes before the next round. There is no lock held across
rounds and no partial acquisition.

A bundle has twelve possible codes. Add 1 for X, 2 for a slot, and
either 0, 4 (read) or 8 (write) for Y. Zero disables the client. The
profile ID is A + 12 B + 144 C + 1728 D using the four codes. A request
mask has one bit per client starting at bit zero. Every subset of the
active clients can request, including all at once.

1. Decide direct access from the actual bundle constraints and reject invalid
   requests without changing state. Check all 20,736 admission profiles.
2. Generate an atomic, inclusion-maximal grant table only where necessary.
   Every winner must be a requester. No additional requester can fit.
3. Prove the minimum deterministic controller state count and check bounded
   service under arbitrary arrivals, including gaps and changing contention.
4. Deploy, replace and retire at round boundaries while preserving client
   work. Reject premature retirement. Reasserting an identical contract must
   preserve the current phase.
5. Independently reproduce feasibility, direct-policy counts and minimum
   state counts. Test unsafe and unfair controllers, check the original
   milestone, and publish deterministic measurements and replay instructions.

This extends the finite synchronous model. Outstanding I/O, processor
failures and physical resource control belong to separate experiments.
