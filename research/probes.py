"""Minimum refusal certificate for Theseus 49-bit words. Python 3.10+."""
from split import send, receive, PAIRS, bit

# Labels in the extended Hamming parity matrix. Labels 39..47 carry
# the rank prefix, 48 carries phase and 0 is overall parity.
FREE = set(range(39))
FIXED = list(range(39,49))
LEGAL = [i+512*p for p,t in enumerate(PAIRS) for i in range(len(t))]
ALL = (1 << 2048)-1


def toggle(bits, j):
    d = 1 << j
    low = ALL // ((1 << d) + 1)
    return ((bits & low) << d) | ((bits >> d) & low)


def row(a, x):
    return (a & (64+x)).bit_count() % 2


def earliest():
    # With <=22 probes, >=17 free columns remain. They span at
    # least six dimensions. In dimension six exactly one check remains.
    best = 23
    witness = None
    for a in range(1,128):
        free = sorted(i for i in FREE if row(a,i))
        if len(free) > best:
            continue
        mask = sum(row(a,x)<<i for i,x in enumerate(FIXED))
        # The low ten bits are observed systematic fields. Bit 10
        # is the XOR of the observed free positions selected by the row.
        clean = sum(1 << (x + 1024*((x & mask).bit_count()%2)) for x in LEGAL)
        near = clean
        for j in range(11):
            near |= toggle(clean,j)
        projections = [near]
        for j in range(10):
            projections += [s | toggle(s,j) for s in projections]
        for omitted,covered in enumerate(projections):
            cost = len(free)+10-omitted.bit_count()
            if covered != ALL and cost < best:
                best = cost
                witness = free, omitted, (ALL ^ covered).bit_length()-1
    assert witness and best <= 22
    free, omitted, pattern = witness
    labels = free + [x for j,x in enumerate(FIXED) if not omitted>>j&1]
    # Find an actual two-error reception with this certificate.
    for p in (0,1):
        for idx in range(len(PAIRS[p])):
            w=send(idx<<32,p,49)
            positions = [48 if x==0 else 49 if x==48 else x for x in labels]
            mismatch = [k for x,k in zip(labels,positions)
                        if x>=39 and bool(w&bit(k)) != bool(pattern&bit(x-38))]
            parity = sum(bool(w&bit(k)) for k in positions[:len(free)])%2
            if parity != pattern>>10:
                mismatch.append(positions[0])
            if len(mismatch)==2:
                v=w^bit(mismatch[0])^bit(mismatch[1])
                assert receive(v,p,49) is None
                print('earliest',best,'positions',positions,'phase',p,'index',idx,'flips',mismatch)
                return
    raise AssertionError('no witness')


def adaptive(w,last):
    # Independently solve both completions with the full model.
    q = w & ~bit(last)
    if (q >> 31 & 65535).bit_count()%2 == q>>48 and (q>>38 & 511)>=len(PAIRS[q>>48]):
        return None,17
    a,b=(receive(v,0,49) for v in (q,q|bit(last)))
    if a and b:
        assert a[:3]==b[:3]
        return a[:3],48
    if not a and not b:
        return None,48
    x=b if w&bit(last) else a
    return x[:3] if x else None,49


def costs():
    from collections import Counter
    from itertools import combinations
    count=Counter()
    w=send(0xe2786274,1,49)
    for n in range(3):
        for faults in combinations(range(1,50),n):
            v=w
            for j in faults:
                v ^= bit(j)
            x,k=adaptive(v,3)
            assert x==((1,1,0xe2786274) if n<2 else None)
            count[n,k]+=1
    print('first report',sorted(count.items()))
    # Actual prefix legality is checked for every generation and cursor.
    for p,t in enumerate(PAIRS):
        for i,(g,c) in enumerate(t):
            word=i*1717
            w=send(i<<32|word,p,49)
            for last in (3,17,31):
                for j in range(50):
                    x,k=adaptive(w^(bit(j) if j else 0),last)
                    assert x==(g,c,word) and k==48+int(j not in (0,last))
    print('clean and single decisions',779*3*50)
    fixed=[0]*49
    switched=0
    for hot in (3,17,31):
        frequencies=[0]*49
        frequencies[hot-1]=30
        frequencies[1]=10
        phase=[4800+sum(frequencies)-f for f in frequencies]
        switched+=min(phase)
        fixed=[x+y for x,y in zip(fixed,phase)]
        print('hot',hot,'cost by last 3 17 31',*(phase[j-1] for j in (3,17,31)))
    assert min(fixed)==14490 and switched==14430
    print('best fixed',min(fixed),'regime aware',switched)


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('Assertions required')
    earliest()
    costs()
