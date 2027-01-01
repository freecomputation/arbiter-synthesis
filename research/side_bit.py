"""Experiment 34. A six-byte frame plus a fallible locally supplied bit.

Independent Python 3.10+ model. No generated source, saved traces or
other experiment modules are consulted. Frame positions are one-based.
"""

from itertools import combinations

LOW = (1 << 47) - 1
CHECK = (1, 2, 4, 8, 16, 32)
DATA = [i for i in range(1, 49) if i not in CHECK]
ROWS = [sum(1 << (i - 1) for i in range(1, 49) if i & p) for p in CHECK]


def tables():
    # Enumerate the reachable generation-cursor pairs directly.
    by_phase = [[], []]
    positions = {0}
    for g in range(1, 101):
        positions = {(c + n) % 8 for c in positions for n in (1, 2)}
        for c in sorted(positions, key=lambda c: (c - g) % 8):
            base = sum(min(i + 1, 8) for i in range(1, g) if (i ^ g) % 2 == 0)
            assert base + (c - g) % 8 == len(by_phase[g % 2])
            by_phase[g % 2].append((g, c))
    assert [len(t) for t in by_phase] == [391, 388]
    return by_phase


PAIRS = tables()


def send(rank, actual):
    # The omitted systematic bit affects both body checks and overall parity.
    assert 0 <= rank < 1 << 41 and actual in (0, 1)
    value = rank | (actual << 41)
    body = syndrome = 0
    for j, i in enumerate(DATA):
        if value >> j & 1:
            body |= 1 << (i - 1)
            syndrome ^= i
    for pos in CHECK:
        if syndrome & pos:
            body |= 1 << (pos - 1)
    assert body >> 47 == actual
    return (body & LOW) | ((body.bit_count() & 1) << 47)


def receive(frame, hint):
    if not 0 <= frame < 1 << 48 or hint not in (0, 1):
        return None
    word = (frame & LOW) | (hint << 47) | ((frame >> 47) << 48)
    syndrome = 0
    for pos, mask in zip(CHECK, ROWS):
        if (word & mask).bit_count() % 2:
            syndrome |= pos
    corrected = 0
    if word.bit_count() % 2:
        if syndrome > 48:
            return None
        corrected = syndrome or 49
        word ^= 1 << (corrected - 1)
    elif syndrome:
        return None
    phase = word >> 47 & 1
    rank = sum(((word >> (pos - 1)) & 1) << j for j, pos in enumerate(DATA[:-1]))
    prefix = rank >> 32
    if prefix >= len(PAIRS[phase]):
        return None
    g, c = PAIRS[phase][prefix]
    return g, c, rank & 0xffffffff, corrected


def check_masks():
    flips = [1 << i for i in range(48)]
    doubles = [a | b for a, b in combinations(flips, 2)]
    n = 0
    for p, group in enumerate(PAIRS):
        for prefix, (g, c) in enumerate(group):
            s = (prefix * 0x9e3779b9) & 0xffffffff
            triple = g, c, s
            frame = send((prefix << 32) | s, p)
            assert receive(frame, p) == (*triple, 0)
            assert receive(frame, 1 - p) == (*triple, 48)
            for i, e in enumerate(flips, 1):
                assert receive(frame ^ e, p) == (*triple, i if i < 48 else 49)
                assert receive(frame ^ e, 1 - p) is None
            assert all(receive(frame ^ e, p) is None for e in doubles)
            n += 1
        for prefix in range(len(group), 512):
            assert receive(send(prefix << 32, p), p) is None
    assert n == 779
    print(f"clean={n} frame_singles_corrected={48*n} side_only_corrected={n}")
    print(f"frame_doubles_rejected={len(doubles)*n} side_plus_frame_rejected={48*n}")
    print(f"joint_singles_corrected={49*n} joint_doubles_rejected={1176*n}")


def check_distance_rule():
    # By translation and coordinate permutation only distance matters.
    # Test every possible decision for a pair, including mandatory rejection.
    trials = 0
    for n in range(1, 7):
        for d in range(1, n + 1):
            pair = (0, (1 << d) - 1)
            for t in range(n + 1):
                for s in range(n + 1 - t):
                    possible = True
                    for received in range(1 << n):
                        answers = set()
                        for label, sent in enumerate(pair):
                            errors = (received ^ sent).bit_count()
                            if errors <= t:
                                answers.add(label)
                            elif errors <= t + s:
                                answers.add('reject')
                        possible &= len(answers) <= 1
                    assert possible == (d >= 2*t + s + 1)
                    trials += 1
    print(f"distance_decisions={trials} joint_widths=1..6")


def check_limits():
    assert len(DATA) == 42 and DATA[-1] == 48
    full = 779 << 32
    assert full * 48 > 1 << 47 and full <= 1 << 42
    print(f"classes={full} required_joint_bits=49 required_frame_bits=48")
    even, odd = send(0, 0), send(0, 1)
    difference = (1 << 15) | (1 << 31) | (1 << 47)
    assert even == 0 and even ^ odd == difference
    assert (send(1, 0) ^ even).bit_count() == 4
    assert (odd ^ even).bit_count() == 3
    assert receive(even, 0) == (2, 2, 0, 0)
    assert receive(odd, 1) == (1, 1, 0, 0)
    # Three frame flips mimic the opposite history with a single side error.
    assert receive(even ^ difference, 0) == (1, 1, 0, 48)
    # Two frame flips and one side error mimic an overall parity fault.
    assert receive(even ^ (1 << 15) ^ (1 << 31), 1) == (1, 1, 0, 49)
    print(f"rank_zero_even_le={even.to_bytes(6, 'little').hex()} "
          f"rank_zero_odd_le={odd.to_bytes(6, 'little').hex()}")
    print("three_frame_flips=16,32,48 false_correction=side wrong_triple=(1,1,0)")
    print("two_frame_flips=16,32 plus_side=1 false_correction=overall wrong_triple=(1,1,0)")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O so assertions are active")
    check_distance_rule()
    check_limits()
    check_masks()
