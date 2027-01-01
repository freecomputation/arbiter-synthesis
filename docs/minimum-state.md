# Minimum state for two clients sharing one device

[Milestone 7](milestone-7.md) found 277 reachable configurations and 263
distinguishable states with two issues per client and failure reports.
Where did the other 14 go? Each remembers who would win the next tie
after one client has already used its last issue. No such tie can occur.

This proof gives the exact minimum for arbitrary positive lifetime limits
$p$ for A and $q$ for B. It also explains when an observer can still tell
whether a client at its limit is admitted.

## Contract and observations

Initially both clients are healthy, excluded and idle, with zero issues.
The device is free. B has priority. Commands run one at a time. Rejection
leaves the entire configuration unchanged.

- **Configure** replaces the admitted set. It rejects any set containing a
  failed client. Removing a client cancels its queued request and preserves
  any live grant. A change of admitted set resets priority to B.
- **Submit** queues a nonempty set atomically. Check the whole set for
  each error in order. An empty set or any client outside admission gives
  OutsideDomain, a waiter or holder gives Busy, and a client at its
  limit gives SerialLimit.
- **Dispatch** grants nothing if the device is held or the queue is empty.
  Otherwise it takes the sole waiter or the preferred waiter on a tie.
  The winner holds the device and receives its next consecutive serial,
  starting at 1. Rotating priority flips only on a granted tie. Fixed
  priority always favors B.
- **Complete** releases the device exactly on a matching holder and serial,
  even after exclusion or failure. Other tickets give StaleCompletion.
- The **base** protocol has no failure commands. Under **Standard**,
  **Fail** accepts a healthy client that is admitted or holding. Under
  **HolderOnly**, it accepts a healthy holder, even if excluded. Other
  reports give OutsideDomain. Success removes admission, cancels queued
  work and marks the client failed. Any live grant survives.
- In either failure protocol a trusted **Fence** requires failure, then an
  exact match to the last serial, including zero where possible. Errors
  are NotFailed and StaleFence. Success clears failure and any grant for
  that client, leaving it excluded. Issue counters never reset.

**Detailed** replies expose acceptance, error kind and any granted ticket.
**Compact** replies expose acceptance and the granted client, if any.
Both observers may submit arbitrary commands, including stale tickets.
For a client with limit $x$, completion and fence probes include every
serial from $0$ through $x+1$. All four masks are available on Configure
and Submit, including the invalid empty submission.
Internal fields and diagnostic getters are outside this boundary.

## Theorem

Two histories are equivalent when every common continuation produces
identical future replies. Record access (excluded, admitted or failed),
work (idle, queued or holding) and issue count for each client, plus
priority. Apply these two rules.

1. If either client has reached its limit, set priority to B.
2. For compact base and compact HolderOnly, record a healthy client at its
   limit as excluded, preserving ownership.

**Histories are equivalent exactly when the resulting records agree.**
Consequently their number is the minimum deterministic state count.
Different records need different states, and the records themselves
support a deterministic transition table.

### Why erasure is safe

A client at its limit can never queue again, so no future tie can use
priority. Its admission cannot change the success of any submission
containing it. A detailed error may change. A compact observer sees a
rejection either way. HolderOnly tests ownership and health independently
of admission. A configuration change can reset priority differently, but
priority is already irrelevant. Completion and fencing never restore
budget. Thus each command preserves agreement of the reduced records and
replies. Induction gives agreement for every continuation.

### Why everything else is observable

Compare two configurations by the first difference below. Each probe
starts from the original pair.

1. **Owner and live serial.** Complete a ticket valid on only one side.
2. **Failure and failed serial.** In either failure protocol, fence a
   client at a serial accepted on only one side.
3. **Queue.** For a client waiting on just one side, configure only that
   client, complete any common holder and dispatch. Only one side grants.
   With a holder, the other client is the sole possible waiter, so omit
   configuration.
4. **Healthy nonholder count.** Under Standard, admit the client, fail it
   and fence through one of the counts. Otherwise configure only that
   client and submit if unqueued. Exhaustion on one side separates the
   replies immediately on submission. With budget on both sides, complete
   any common holder and dispatch. The serials differ. In compact mode,
   complete one of those tickets to expose the difference.
5. **Admission.** A queued client is already admitted. For a healthy
   client, complete its grant first if necessary. Under Standard, Fail now
   tests admission. Otherwise submit that client. With budget only the
   admitted side accepts. At exhaustion detailed errors distinguish
   OutsideDomain from SerialLimit.
6. **Priority.** If priorities still differ, both clients are admitted and
   below their limits. Complete any holder, submit all missing waiters
   together if needed and dispatch. The winners differ.

### Exact distinguishing depth

Depth is the maximum, over inequivalent pairs, of the shortest
distinguishing continuation length. Both priority policies give the same
depths.

| Limits and reports | Compact | Detailed |
| --- | ---: | ---: |
| Both limits 1, any reports | 2 | 2 |
| At least one limit above 1, Standard | 3 | 3 |
| At least one limit above 1, base or HolderOnly | 5 | 4 |

The probes give the upper bounds. With both limits 1, unequal healthy
nonholder counts are 0 and 1, so configuration and submission suffice
once queues agree. No priority difference survives.

For sharpness, leave one client holding serial 1. The other is healthy,
excluded and idle with count 0 in one history and 1 in the other. Give
this second client a limit above 1 whenever possible. Both histories use
only solo issues. With both limits 1 no single command separates them,
but admission followed by submission does. Otherwise both counts have
budget. Standard needs admission, failure and a fence to reveal the
counter through failure. In the other protocols the first exposure
requires an issue, which needs admission, submission, the holder's
completion and dispatch. Compact replies hide that serial until a fifth
command can test it. HolderOnly cannot fail the excluded client before
it obtains a grant.

## Counting the records

### B preferred

Let $N_x$ and $H_x$ count nonholder and holder records for limit $x$.

| Reports | $N_x$ | $H_x$ |
| --- | ---: | ---: |
| Base | $3x+2$ | $2x$ |
| Standard | $4x+3$ | $3x$ |
| HolderOnly | $4x+2$ | $3x$ |

Healthy idle clients have two admission choices at counts 0 through $x$.
Queued clients have $x$ possible counts. Holders have positive counts.
Standard permits failure at zero. HolderOnly requires a prior grant, so
a failed nonholder has positive count too.

For compact base and compact HolderOnly, subtract one from each column
to merge the two healthy admission choices at exhaustion. Denote the
following sum by $D$ using the original table, and by $C$ using the
compact table.

$$
N_pN_q + H_pN_q + N_pH_q.
$$

The three terms correspond to no owner, A holding and B holding. Every
choice is reachable. Build counts by solo grants. For a failed nonholder
fail on its last grant and then complete it, or fail at zero under
Standard. Arrange the final holder last, failing it if required.
Configure the desired admissions and queue the desired waiters. This
construction needs no ties.

### A preferred

Fixed priority contributes zero extra records. With rotation, both
clients must be admitted and B must have won a tie since the last
admission change. A must still be queued if its count is zero or if B
holds its first grant. In either case A could not have issued since
that tie.

These conditions suffice. If A ends queued, build its full count and
all but B's last issue by solo grants. Let B win the tie. Complete B
unless it ends holding, and requeue it if needed. If A ends unqueued,
reserve one A issue and one B issue for the final sequence, plus another
B issue if B ends holding. Build the remaining counts solo. Let B win
the tie, complete B and dispatch A alone. Complete A if required, then
queue or issue B as required.

Thus A has $2p$ nonholder choices ($p$ queued and $p$ idle) and $p$
holder choices. B has $2q-1$ nonholder and $q$ holder choices. Exclude
the $p$ idle A choices when B holds serial 1. The extra reachable count is

$$
R=(2p+p)(2q-1)+2pq-p=8pq-4p.
$$

For distinguishable records restrict both counts to lie below their
limits. A now has $2p-1$ nonholder choices and B has $2q-2$. Their holder
counts become $p-1$ and $q-1$. The first-grant exception applies only
when $q>1$. Hence the extra minimum is

$$
L =
\begin{cases}
0 & q=1,\\
(3p-2)(2q-2)+(2p-1)(q-1)-(p-1) & q>1.
\end{cases}
$$

When $q=1$, any tie won by B spends its only issue. A second tie is
impossible. Fixed and rotating policies then have identical observable
behavior for every $p$.

## Results

| Priority | Reachable | Compact minimum | Detailed minimum |
| --- | ---: | ---: | ---: |
| Fixed | $D$ | $C$ | $D$ |
| Rotating | $D+R$ | $C+L$ | $D+L$ |

The detailed minimum exceeds the compact one by $8(p+q)+5$ in the base
protocol and $11(p+q)+5$ in HolderOnly. Both gaps follow by subtracting
the two B-preferred sums. Standard has zero gap because Fail can test
admission after the last grant ends.

For the original rotating protocols with $p=q=m$, substitution gives

| Reports | Reachable | Compact minimum | Detailed minimum |
| --- | ---: | ---: | ---: |
| Base | $29m^2+16m+4$ | $29m^2-10m+5$ | $29m^2+6m+10$ |
| Standard | $48m^2+38m+9$ | $48m^2+28m+15$ | $48m^2+28m+15$ |

At $m=2$, $R=24$ and $L=10$. Their difference accounts for all 14
Standard merges.

## Reproduction and scope

The [runtime checker](../src/bin/arbiter_audit.rs) exercises the
[ownership API](../src/ownership.rs) for the
[16 original cases](../results/arbiter-audit.csv). The
[independent implementation](../src/bin/audit_reference.rs) also explores
[384 variants](../results/variants.csv) with both limits from 1 through 8,
both priorities and all three report policies. The additional variants
are research models. The [tests](../src/bin/audit_reference/predictions.rs)
check both directions of record equivalence against partition refinement,
the counts and the depths. The proofs above cover all positive limits.
See the [research record](../research/README.md) for the original review
and transition comparisons.

~~~sh
cargo test --offline --locked --release --test audit --bin audit_reference
cargo run --offline --locked --release --bin audit_reference -- --variants
~~~
