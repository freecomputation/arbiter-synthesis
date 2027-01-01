"""Experiment 32. Independent finite checks for the protected handoff maths.

Run with Python 3.10+ from the arbiter-synthesis root. No guest, generated
source, third-party packages, network, or saved result is read.
"""

from collections import Counter
from itertools import combinations


BLOCKS = 779
M = BLOCKS << 32
POSITIONS = range(1, 49)
PARITIES = (1, 2, 4, 8, 16, 32)
DATA = tuple(i for i in POSITIONS if i not in PARITIES)


def bit(i):
    return 1 << (i - 1)


def rank(d, cursor, stream):
    if not (1 <= d <= 100 and 0 <= cursor < 8 and 0 <= stream < 1 << 32):
        return None
    offset = (cursor - d) % 8
    if offset > d:
        return None
    base = sum(min(i + 1, 8) for i in range(1, d))
    return ((base + offset) << 32) | stream


def check_reachability():
    # Enumerate reachable positions by step, independently of rank().
    current = {0}
    pairs = []
    for d in range(1, 101):
        current = {(c + n) % 8 for c in current for n in (1, 2)}
        for c in range(8):
            assert (rank(d, c, 0) is not None) == (c in current)
        for c in sorted(current, key=lambda c: (c - d) % 8):
            start = len(pairs) << 32
            assert rank(d, c, 0) == start
            assert rank(d, c, 0xffffffff) == start + 0xffffffff
            pairs.append((d, c))
    assert len(pairs) == BLOCKS and len(set(pairs)) == BLOCKS
    assert rank(1, 0, 0) is None and rank(101, 1, 0) is None
    print(f"reachable_pairs={len(pairs)} rejected_pairs={800-len(pairs)} triples={M}")


def check_bounds():
    # For these cases only, sphere packing and shortened Hamming agree.
    for size, sec in ((8, 6), (101, 11), (M, 48)):
        clean = (size - 1).bit_length()
        assert size * sec > 1 << (sec - 1)
        assert size * (sec + 1) <= 1 << sec
        assert sec - sec.bit_length() >= clean
        print(f"size={size} clean={clean} detect_one={clean+1} "
              f"correct_one={sec} correct_one_detect_two={sec+1}")
    print(f"length47_ball_demand={M*48} capacity={1 << 47}")


def syndrome(word):
    value = 0
    while word:
        low = word & -word
        value ^= low.bit_length()
        word -= low
    return value


def encode(payload):
    assert 0 <= payload < (1 << 42)
    word = sum(bit(p) for j, p in enumerate(DATA) if payload >> j & 1)
    checks = syndrome(word)
    return word | sum(bit(p) for p in PARITIES if checks & p)


def project(word):
    return sum(1 << j for j, p in enumerate(DATA) if word & bit(p))


def repair(word):
    s = syndrome(word)
    if s > 48:
        return None
    return word ^ bit(s) if s else word


def decode48(word):
    corrected = repair(word)
    if corrected is None:
        return None
    payload = project(corrected)
    return payload if payload < M else None


def decode49(word):
    body = word & ((1 << 48) - 1)
    if word.bit_count() % 2 == 0 and syndrome(body) != 0:
        return None
    return decode48(body)


def check_errors():
    assert len(DATA) == 42 and DATA[0] == 3
    for payload in [0, M - 1, M] + [1 << i for i in range(42)]:
        word = encode(payload)
        assert syndrome(word) == 0 and project(word) == payload
        assert decode48(word) == (payload if payload < M else None)
    # Translation by a codeword leaves the syndrome unchanged. For a
    # corrected pair the payload difference is the projected weight-3 word.
    for i in POSITIONS:
        assert repair(bit(i)) == 0
    print("base_single_masks=48 corrected=48")
    counts = Counter()
    wrong = [0] * BLOCKS
    for i, j in combinations(POSITIONS, 2):
        error = bit(i) | bit(j)
        assert syndrome(error) == i ^ j != 0
        residual = repair(error)
        if residual is None:
            assert i ^ j > 48
            counts["outside"] += 1
            continue
        delta = project(residual)
        assert residual.bit_count() == 3 and delta and encode(delta) == residual
        counts["miscorrected"] += 1
        # Every low 32-bit value is legal in each reachable block.
        for prefix in range(BLOCKS):
            wrong[prefix] += int((prefix ^ (delta >> 32)) < BLOCKS)
    total = 48 * 47 // 2
    assert sum(counts.values()) == total
    print(f"base_double_masks={total} outside={counts['outside']} "
          f"miscorrected_before_range_check={counts['miscorrected']}")
    print(f"base_prefix_double_cases={total*BLOCKS} "
          f"syndrome_rejections={counts['outside']*BLOCKS} "
          f"rank_rejections={counts['miscorrected']*BLOCKS-sum(wrong)} "
          f"accepted_wrong={sum(wrong)}")
    print(f"accepted_wrong_masks_per_prefix_min={min(wrong)} max={max(wrong)}")
    example = rank(1, 1, 0)
    error = bit(1) | bit(2)
    assert example == 0 and syndrome(error) == 3 and decode48(error) == 1
    assert decode49(error) is None
    print("positions=1,2 syndrome=3 corrected_position=3 rank=0 decoded48=1 decoded49=reject")
    # Exercise extended decoding around the zero word and an odd-weight body.
    singles = list(map(bit, range(1, 50)))
    for payload in (0, 1):
        word = encode(payload)
        word |= (word.bit_count() % 2) << 48
        assert decode49(word) == payload
        assert all(decode49(word ^ mask) == payload for mask in singles)
        assert all(decode49(word ^ a ^ b) is None for a, b in combinations(singles, 2))
    print("extended_single_masks=49 extended_double_masks=1176 test_payloads=0,1")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O so assertions are active")
    check_reachability()
    check_bounds()
    check_errors()
