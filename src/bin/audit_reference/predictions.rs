//! Test-only predictions. The enumerator has no access to these formulas
//! in either normal or release execution of the command-line program.
use super::*;

type Observations<'a> = (&'a [usize], usize, usize);

fn default_turn(protocol: Protocol, compact: bool) -> usize {
    let records = |x: usize| {
        let (n, h) = match protocol.reports {
            Reports::None => (3 * x + 2, 2 * x),
            Reports::Standard => (4 * x + 3, 3 * x),
            Reports::HolderOnly => (4 * x + 2, 3 * x),
        };
        let erase = usize::from(compact && protocol.reports != Reports::Standard);
        (n - erase, h - erase)
    };
    let [(a, ha), (b, hb)] = protocol.limit.map(|x| records(x.into()));
    a * b + ha * b + a * hb
}

pub(super) fn check(protocol: Protocol, states: &[State], small: Observations, full: Observations) {
    let [p, q] = protocol.limit.map(usize::from);
    let raw = if protocol.rotate {
        8 * p * q - 4 * p
    } else {
        0
    };
    // No first B ticket can be live below a B limit of one.
    let live = if protocol.rotate && q > 1 {
        (2 * p - 1) * (2 * q - 2) + (p - 1) * (2 * q - 2) + (2 * p - 1) * (q - 1) - (p - 1)
    } else {
        0
    };
    assert_eq!(
        states.len(),
        default_turn(protocol, false) + raw,
        "{protocol:?}"
    );
    let depths = if p == 1 && q == 1 {
        (2, 2)
    } else if protocol.reports == Reports::Standard {
        (3, 3)
    } else {
        (5, 4)
    };
    assert_eq!((small.2, full.2), depths, "{protocol:?}");
    for (compact, (ids, count, _)) in [(true, small), (false, full)] {
        assert_eq!(
            count,
            default_turn(protocol, compact) + live,
            "{protocol:?}"
        );
        assert_eq!(states.len(), ids.len());
        let mut to_class = HashMap::new();
        let mut to_key = HashMap::new();
        for (&s, &class) in states.iter().zip(ids) {
            let mut key = s;
            for i in 0..2 {
                if s.last[i] == protocol.limit[i] {
                    key.preferred = 1;
                    if compact
                        && protocol.reports != Reports::Standard
                        && s.access[i] == Access::Admitted
                    {
                        key.access[i] = Access::Excluded;
                    }
                }
            }
            assert_eq!(
                *to_class.entry(key).or_insert(class),
                class,
                "{protocol:?} {s:?}"
            );
            assert_eq!(
                *to_key.entry(class).or_insert(key),
                key,
                "{protocol:?} {s:?}"
            );
        }
        assert_eq!(to_key.len(), count);
    }
}

#[test]
fn every_variant_has_exactly_the_predicted_partition_and_depth() {
    let mut csv = Vec::new();
    variants(&mut csv).unwrap();
    let output = String::from_utf8(csv).unwrap();
    assert_eq!(output.lines().count(), 385);
    assert_eq!(output, include_str!("../../../results/variants.csv"));
}

#[test]
fn only_standard_failure_probes_reveal_spent_admission() {
    for reports in [Reports::HolderOnly, Reports::Standard] {
        let protocol = Protocol {
            limit: [1, 2],
            rotate: true,
            reports,
        };
        let mut s = State::START;
        for e in [Command::Configure(1), Command::Submit(1), Command::Dispatch] {
            s.step(e, protocol).unwrap();
        }
        let mut revoked = s;
        revoked.step(Command::Configure(0), protocol).unwrap();
        // Both accept a failure while holding, irrespective of admission.
        for mut owner in [s, revoked] {
            owner.step(Command::Fail(0), protocol).unwrap();
            owner.step(Command::Complete(0, 1), protocol).unwrap();
            owner.step(Command::Fence(0, 1), protocol).unwrap();
        }
        for state in [&mut s, &mut revoked] {
            state.step(Command::Complete(0, 1), protocol).unwrap();
        }
        assert!(revoked.step(Command::Fail(0), protocol).is_err());
        assert_eq!(
            s.step(Command::Fail(0), protocol).is_ok(),
            reports == Reports::Standard
        );
    }
}
