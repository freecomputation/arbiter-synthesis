"""Experiment 33. Independent parity groups and six-byte SECDED checks.

Run with Python 3.10+ and assertions enabled. No generated code or guest
measurement is read. Frame positions start at one, least significant first.
"""

from itertools import combinations

MASK32 = (1 << 32) - 1
LIMIT = 1 << 48
SIZES = {1: 388, 0: 391}
CHECKS = (1, 2, 4, 8, 16, 32)
DATA = tuple(i for i in range(1, 48) if i not in CHECKS)
ROWS = tuple(sum(1 << (i - 1) for i in range(1, 48) if i & p) for p in CHECKS)


def rank(g, cursor, stream):
    if not (1 <= g <= 100 and 0 <= cursor < 8 and 0 <= stream <= MASK32):
        return None
    offset = (cursor - g) % 8
    if offset >= min(g + 1, 8):
        return None
    prefix = sum(min(i + 1, 8) for i in range(1, g) if (i ^ g) % 2 == 0)
    return ((prefix + offset) << 32) + stream


def unrank(phase, value):
    if phase not in SIZES or not 0 <= value < (SIZES[phase] << 32):
        return None
    p = value >> 32
    for g in range(2 - phase, 101, 2):
        width = min(g + 1, 8)
        if p < width:
            return g, (g + p) % 8, value & MASK32
        p -= width
    raise AssertionError("bad phase capacity")


def encode(value):
    # Compute check bits using XOR of occupied data position numbers.
    assert 0 <= value < 1 << 41
    word = parity = 0
    for j, i in enumerate(DATA):
        if value >> j & 1:
            word |= 1 << (i - 1)
            parity ^= i
    for p in CHECKS:
        if p & parity:
            word |= 1 << (p - 1)
    return word | (word.bit_count() % 2 << 47)


def decode(phase, word):
    # Read each row of the parity-check matrix separately.
    if not 0 <= word < LIMIT:
        return None
    syndrome = 0
    for p, row in zip(CHECKS, ROWS):
        if (row & word).bit_count() % 2:
            syndrome |= p
    if word.bit_count() % 2:
        if syndrome > 47:
            return None
        word ^= 1 << ((syndrome or 48) - 1)
    elif syndrome:
        return None
    value = sum(((word >> (i - 1)) & 1) << j for j, i in enumerate(DATA))
    return unrank(phase, value)


def reachability():
    pairs = {parity: [] for parity in SIZES}
    cursors = {0}
    for g in range(1, 101):
        cursors = {(p + n) % 8 for p in cursors for n in (1, 2)}
        parity = g % 2
        for first in (0, 1):
            receiver = first
            for _ in range(g):
                receiver = 1 - receiver
            assert (first ^ receiver) == parity
        for c in range(8):
            assert (rank(g, c, 0) is not None) == (c in cursors)
        for c in sorted(cursors, key=lambda c: (c - g) % 8):
            prefix = len(pairs[parity])
            for s in (0, MASK32):
                value = rank(g, c, s)
                assert value == (prefix << 32) + s
                assert unrank(parity, value) == (g, c, s)
            pairs[parity].append((g, c))
    assert {p: len(v) for p, v in pairs.items()} == SIZES
    assert len(DATA) == 41
    for j in range(41):
        for phase in SIZES:
            assert decode(phase, encode(1 << j)) == unrank(phase, 1 << j)
    for p, size in SIZES.items():
        for prefix in range(size, 512):
            assert decode(p, encode(prefix << 32)) is None
    return pairs


def bounds():
    for phase, size in SIZES.items():
        count = size << 32
        assert 1 << 40 < count <= 1 << 41
        assert count * 47 > 1 << 46
        print(f"phase={phase} prefixes={size} triples={count} "
              f"demand46={count * 47} capacity46={1 << 46}")
    print("clean=41 detect_one=42 correct_one=47 correct_one_detect_two=48")
    lower = 1 << 41
    upper = (1 << 47) // 48
    assert (391 << 32) <= lower <= upper < (779 << 32)
    assert (upper >> 32) == 682
    assert (779 << 32) * 49 <= 1 << 48
    assert (779 << 32) <= 1 << 42
    print(f"classes48_constructed={lower} classes48_upper={upper} "
          f"whole_blocks_lower={lower >> 32} whole_blocks_upper={upper >> 32}")


def check_frames(pairs):
    single = [1 << i for i in range(48)]
    double = [a | b for a, b in combinations(single, 2)]
    assert len(double) == 1128
    wrong = rejected = 0
    for phase, positions in pairs.items():
        for prefix, (g, c) in enumerate(positions):
            # One deterministic stream per reachable prefix.
            s = (prefix * 0x9e3779b9) & MASK32
            triple = g, c, s
            word = encode(rank(*triple))
            assert decode(phase, word) == triple
            assert all(decode(phase, word ^ e) == triple for e in single)
            assert all(decode(phase, word ^ e) is None for e in double)
            other = decode(phase ^ 1, word)
            if other is None:
                rejected += 1
                assert phase == 0 and prefix >= SIZES[1]
            else:
                wrong += 1
                assert other != triple
        n = len(positions)
        print(f"phase={phase} clean_roundtrips={n} "
              f"singles_corrected={n*len(single)} doubles_rejected={n*len(double)}")
    assert rank(1, 1, 0) == rank(2, 2, 0) == encode(0) == 0
    assert decode(1, 0) == (1, 1, 0) and decode(0, 0) == (2, 2, 0)
    assert (wrong, rejected) == (776, 3)
    print(f"wrong_phase_accepted_wrong={wrong} wrong_phase_rejected={rejected}")
    print("zero_frame_odd=(1,1,0) zero_frame_even=(2,2,0)")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run without -O so assertions are active")
    bounds()
    check_frames(reachability())
