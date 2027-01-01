"""Experiment 35. Independent frame and observation error budgets.

Python 3.10+. No generated modules, prior checker or recorded trace is read.
Decode by eliminating the missing phase from the parity equations.
All reported bit positions are physical and numbered from one.
"""

from itertools import combinations


def prefixes():
    pairs = [[], []]
    cursors = {0}
    for g in range(1, 101):
        cursors = {(c + step) % 8 for c in cursors for step in (1, 2)}
        for c in sorted(cursors, key=lambda c: (c - g) % 8):
            pairs[g % 2].append((g, c))
    assert list(map(len, pairs)) == [391, 388]
    return pairs


PAIRS = prefixes()
CHECKS = (1, 2, 4, 8, 16, 32)
DATA = [i for i in range(1, 48) if i not in CHECKS]
LOW48 = (1 << 48) - 1


def bit(i):
    return 1 << (i - 1)


def send(rank, phase, width):
    assert 0 <= rank < 1 << 41 and phase in (0, 1) and width in (48, 49)
    body = 0
    check = 48 if phase else 0
    for j, i in enumerate(DATA):
        if (rank >> j) & 1:
            body |= bit(i)
            check ^= i
    body |= sum(bit(i) for i in CHECKS if check & i)
    parity = (body.bit_count() + phase) % 2
    return body | (parity << 47) | ((phase if width == 49 else 0) << 48)


# For clean frames, parity of bits 1..48 equals the phase. Substitute
# this in the body equations to get six checks on the first 48 bits alone.
COLUMNS = [i ^ 48 for i in range(1, 48)] + [48]
POSITION = {column: i for i, column in enumerate(COLUMNS, 1)}
ROWS = [sum(bit(i) for i, col in enumerate(COLUMNS, 1) if col & mask)
        for mask in CHECKS]


def receive(word, hint, width):
    if not 0 <= word < 1 << width:
        return None
    syndrome = 0
    for mask, row in zip(CHECKS, ROWS):
        if (word & row).bit_count() % 2:
            syndrome |= mask
    if width == 49 and word.bit_count() % 2 == 0 and syndrome:
        return None
    position = 0
    if syndrome:
        position = POSITION.get(syndrome)
        if position is None:
            return None
        word ^= bit(position)
    elif width == 49 and word.bit_count() % 2:
        position = 49
        word ^= bit(position)
    phase = (word & LOW48).bit_count() % 2
    assert width == 48 or word >> 48 == phase
    # Physical positions 39 through 47 hold the nine prefix bits.
    index = (word >> 38) & 511
    if index >= len(PAIRS[phase]):
        return None
    g, c = PAIRS[phase][index]
    stream = ((word >> 2 & 1) | ((word >> 4 & 7) << 1)
              | ((word >> 8 & 127) << 4) | ((word >> 16 & 32767) << 11)
              | ((word >> 32 & 63) << 26))
    return g, c, stream, position, hint != phase


def check_rule():
    # Translate the first sent pair to zero, permute coordinates within
    # each field and enumerate all received frames and all received hints.
    decisions = 0
    for n in range(1, 5):
        for m in range(4):
            for df in range(n + 1):
                for dh in range(m + 1):
                    sent = [(0, 0), ((1 << df) - 1, (1 << dh) - 1)]
                    for t in range(n + 1):
                        for s in range(n + 1 - t):
                            for u in range(m + 1):
                                possible = True
                                for frame in range(1 << n):
                                    for hint in range(1 << m):
                                        answers = set()
                                        for label, (a, b) in enumerate(sent):
                                            if (b ^ hint).bit_count() > u:
                                                continue
                                            k = (a ^ frame).bit_count()
                                            if k <= t:
                                                answers.add(label)
                                            elif k <= t + s:
                                                answers.add("reject")
                                        possible &= len(answers) <= 1
                                assert possible == (dh > 2*u or df > 2*t + s)
                                decisions += 1
    print(f"distance_decisions={decisions} frame_widths=1..4 hint_widths=0..3")


def check_bounds():
    total = sum(map(len, PAIRS)) << 32
    assert total * 48 > 1 << 47 and total <= 1 << 42
    assert len(DATA) == 41 and DATA[-9:] == list(range(39, 48))
    assert sorted(COLUMNS) == list(range(16, 64))
    print(f"classes={total} frame_min_correct_one=48 frame_min_correct_one_reject_two=49")
    cross = 0
    for a, b in combinations(COLUMNS, 2):
        assert ((a ^ b) in POSITION) == (a >> 4 != b >> 4)
        cross += int((a ^ b) in POSITION)
    assert cross == 768 and 1128 - cross == 360
    print(f"before_rank_check_48 cross_group={cross} same_group={1128-cross}")
    # Two errors from the odd report look exactly like a single error from
    # the even report accompanied by an incorrect phase estimate.
    odd, even = send(0, 1, 48), send(0, 0, 48)
    observed = odd ^ bit(16) ^ bit(32)
    assert even == 0 and observed == even ^ bit(48)
    assert receive(observed, 1, 48) == (2, 2, 0, 48, True)
    assert receive(send(0, 1, 49) ^ bit(16) ^ bit(32), 1, 49) is None
    assert receive(send(0, 0, 49) ^ bit(48), 1, 49) == (2, 2, 0, 48, True)
    print("collision_odd=16,32 collision_even=48 hint=1 "
          "decoded48=(2,2,0) odd49=reject even49=(2,2,0)")


def check_masks(width):
    singles = [bit(i) for i in range(1, width + 1)]
    doubles = [a | b for a, b in combinations(singles, 2)]
    counts = []
    for wrong in (False, True):
        clean = repairs = rejected = aliases = 0
        for phase, pairs in enumerate(PAIRS):
            hint = phase ^ wrong
            for index, (g, c) in enumerate(pairs):
                stream = (index * 0x9e3779b9) & 0xffffffff
                rank = index << 32 | stream
                frame = send(rank, phase, width)
                assert frame & LOW48 == send(rank, phase, 48)
                assert receive(frame, hint, width) == (g, c, stream, 0, wrong)
                clean += 1
                for i, mask in enumerate(singles, 1):
                    got = receive(frame ^ mask, hint, width)
                    assert got == (g, c, stream, i, wrong)
                    repairs += 1
                for mask in doubles:
                    got = receive(frame ^ mask, hint, width)
                    if got is None:
                        rejected += 1
                    else:
                        assert width == 48 and got[0] % 2 != phase
                        assert got[4] != wrong and not (bit(got[3]) & mask)
                        aliases += 1
            for index in range(len(pairs), 512):
                assert receive(send(index << 32, phase, width), hint, width) is None
            assert receive(send(0, phase, width) | bit(width + 1), hint, width) is None
        assert clean == 779 and repairs == clean * width
        assert aliases + rejected == clean * len(doubles)
        assert (aliases > 0) == (width == 48)
        counts.append((clean, repairs, rejected, aliases))
        print(f"width={width} hint_wrong={int(wrong)} clean_frame={clean} "
              f"singles_corrected={repairs} doubles_rejected={rejected} "
              f"doubles_accepted_wrong={aliases}")
    assert counts[0] == counts[1]
    if width == 48:
        assert rejected - 360 * clean == 768 * clean - aliases
        print(f"width=48 per_hint_syndrome_rejects={360*clean} "
              f"per_hint_prefix_rejects={rejected-360*clean}")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O so assertions are active")
    check_rule()
    check_bounds()
    check_masks(48)
    check_masks(49)
