# Milestone 4 · Client failure and safe release

[Runtime](../src/ownership.rs) · [Replay](../results/ownership.txt) · [Tests](../tests/ownership.rs) · [Bounded search](milestone-7.md)

**A failed computation may leave its device running.** A failure report
revokes that client's admission, cancels queued work and marks the client
failed. It does not release issued work. A revoked client with a live
operation can also fail. Repeated failure reports are rejected. Failed
clients cannot be readmitted until recovery.

## Two ways an operation can end

1. The device completes the live ticket. The resource becomes available.
   A failed client remains excluded until recovery.
2. A trusted device or supervisor confirms a fence through the failed
   client's last issued serial. This is evidence that all its older
   operations have stopped. Clear its ownership and failure marker.
   Admission still requires an explicit configuration change.

A fence for an older operation cannot release a newer one. If the client
has never issued, its last serial is zero. Two failures with no intervening
issue have the same watermark. It identifies work, not unique crash epochs.
Fences and completions assume a trustworthy source. The library models
receiving confirmation and cannot force a physical device to stop.

## Why time alone is insufficient

Compare two executions after the last observable event. In one, a device
has stopped and its reply was lost. In the other, the device is merely slow.
The same elapsed time is compatible with both. Giving X to a replacement in
the second execution may violate exclusion. Refusing forever in the first
execution sacrifices progress. An implementation that needs both guarantees
must obtain stronger evidence, such as an enforced lease expiry, a matching
completion or a device-confirmed stop. No timeout grants a resource here.

## Evidence and limits

The tests include failure after revocation, delayed completion after
fencing, a stale fence during a later failure, a healthy client's rejected
fence and a completion that precedes recovery. The bounded failure model
explores all 7,479 state and event pairs, including 5,686 rejections.
Each transition agrees with a [separate client and device model](../src/bin/persistence/reference.rs)
on acceptance, grant and successor. The same test exercises invalid
serials, zero, exhaustion and readmission.

This covers detected client failure in one live runtime. It assumes the
runtime and the reporting authority survive. Power loss, fabricating a
device report, reconstructing a lost ledger and failover between replicas
require additional contracts.

```sh
cargo test --offline --locked --release --test ownership
cargo run --offline --locked --release --bin persistence
```
