"""Experiment 36. Verify the read decision for the Experiment 35 frame."""
from itertools import combinations
from split import PAIRS, bit, receive, send, LOW48


def adaptive(w, hint):
    candidate = receive(w & LOW48, hint, 48)
    if candidate is None or candidate[3] == 0:
        return candidate, 0
    return receive(w, hint, 49), 1


def decision(answer):
    # The contract reports the continuation and estimate mismatch,
    # with no requirement to identify a fault in an unused coordinate.
    return None if answer is None else answer[:3] + answer[4:]


def verify(hint_wrong):
    # For each observed prefix, compare the decisions the two possible
    # final bits would require. A conflict forces a read.
    reads = [0, 0, 0]
    count = [0, 0, 0]
    for p, pairs in enumerate(PAIRS):
        for idx, (g, c) in enumerate(pairs):
            stream = (idx * 0x9e3779b9) & 0xffffffff
            w = send(idx << 32 | stream, p, 49)
            hint = p ^ hint_wrong
            for errors in range(3):
                for positions in combinations(range(1, 50), errors):
                    v = w
                    for pos in positions:
                        v ^= bit(pos)
                    answer, read = adaptive(v, hint)
                    expected = (g, c, stream, hint_wrong) if errors < 2 else None
                    assert decision(answer) == expected
                    count[errors] += 1
                    reads[errors] += read
                    if errors == 1 and positions[0] != 49:
                        # Same first six bytes, same hint. Bit 49 changes
                        # a required correction into a required refusal.
                        assert read and adaptive(v ^ bit(49), hint) == (None, 1)
                    if read and errors == 2:
                        # Reconstruct a competing single-fault history.
                        short = receive(v & LOW48, hint, 48)
                        other = v ^ bit(49)
                        assert decision(adaptive(other, hint)[0]) == decision(short)
                        assert short is not None
    assert count == [779, 38171, 916104]
    assert reads == [0, 37392, 608496]
    for k in range(3):
        print(f'wrong_hint={hint_wrong} flips={k} cases={count[k]} '
              f'reads={reads[k]} skipped={count[k]-reads[k]}')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Assertions required')
    for wrong in (0, 1):
        verify(wrong)
