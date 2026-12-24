//! A frozen, per-head assignment may exchange two rhythmic streams for
//! only part of a measure. Prove the reverse exchange over the same time
//! and the actual unchanged rest on both surfaces. Never guess a rest owner.
use super::*;

fn overlaps(a: &Event, b: &Event) -> bool {
    before(a.at, b.end) && before(b.at, a.end)
}

fn adjacent_rest(score: &Score, rest: &Event) -> bool {
    let mut lane = score.events.iter().filter(|e| {
        e.bar == rest.bar
            && e.staff == rest.staff
            && e.voice == rest.voice
            && before(e.at, e.end)
            && overlaps(e, rest)
    });
    let Some(actual) = lane.next() else {
        return false;
    };
    lane.next().is_none()
        && actual.kind == EventKind::Rest
        && actual.visible
        && actual.grace.is_none()
        && actual.chord.is_none()
        && actual.at == rest.at
        && actual.end == rest.end
}

// Compare half-open spans as exact rationals. A tied subdivision in one
// stream may face a single longer note in the other.
fn union(mut spans: Vec<(Time, Time)>) -> Option<Vec<(Time, Time)>> {
    spans.sort_by(|x, y| {
        (i128::from(x.0.num) * i128::from(y.0.den))
            .cmp(&(i128::from(y.0.num) * i128::from(x.0.den)))
    });
    let mut result = Vec::<(Time, Time)>::new();
    for (at, end) in spans {
        if !before(at, end) {
            return None;
        }
        if let Some((_, last)) = result.last_mut() {
            if before(at, *last) {
                return None;
            }
            if at == *last {
                *last = end;
                continue;
            }
        }
        result.push((at, end));
    }
    Some(result)
}

pub(super) fn stationary_rest(
    a: &Score,
    b: &Score,
    paired: &[(Id, Id)],
    rest: &Event,
    other: &str,
) -> bool {
    if rest.voice == other || !adjacent_rest(a, rest) || !adjacent_rest(b, rest) {
        return false;
    }
    let mut forward = Vec::new();
    let mut reverse = Vec::new();
    let mut holds = false;
    let involved = |e: &Event| e.voice == rest.voice || e.voice == other;
    for &(x, y) in paired {
        let p = a.event(x);
        let q = b.event(y);
        if p.bar != rest.bar || p.staff != rest.staff || !(involved(p) || involved(q)) {
            continue;
        }
        if !involved(p) || !involved(q) || p.chord.is_some() != q.chord.is_some() {
            return false;
        }
        if p.voice == q.voice {
            if p.voice == other
                && p.visible
                && q.visible
                && p.chord.is_none()
                && p.grace.is_none()
                && q.grace.is_none()
                && p.at == rest.at
                && p.end == rest.end
            {
                holds = true
            }
            continue;
        }
        if p.grace.is_some() || q.grace.is_some() || !p.visible || !q.visible || overlaps(p, rest) {
            return false;
        }
        if p.chord.is_some() {
            continue;
        }
        if p.voice == rest.voice {
            forward.push((p.at, p.end))
        } else {
            reverse.push((p.at, p.end))
        }
    }
    let Some(windows) = union(forward) else {
        return false;
    };
    holds
        && windows.iter().any(|&(_, end)| end == rest.at)
        && union(reverse).as_ref() == Some(&windows)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn streams(bar: Id, after: bool) -> Score {
        let mut events = vec![];
        for (i, (start, end, from, to)) in [
            (0, 2, "A", "B"),
            (0, 1, "B", "A"),
            (1, 2, "B", "A"),
            (2, 3, "A", "A"),
            (2, 3, "B", "B"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = i as Id + 1;
            let rest = i == 4;
            events.push(Event {
                id,
                bar,
                at: Time::new(start, 3).unwrap(),
                end: Time::new(end, 3).unwrap(),
                staff: 2,
                voice: if after { to } else { from }.into(),
                chord: None,
                grace: None,
                visible: true,
                kind: if rest {
                    EventKind::Rest
                } else {
                    EventKind::Head {
                        midi: 60,
                        written: "C4".into(),
                    }
                },
                heads: if rest { vec![] } else { vec![id] },
                print_note: Some(i),
            });
        }
        Score {
            events,
            ..Score::default()
        }
    }

    #[test]
    fn exact_exchange_ends_before_a_stationary_rest() {
        for bar in [2, 17, 630] {
            let mut a = streams(bar, false);
            let b = streams(bar, true);
            bind_silent_members(&mut a, &b).unwrap();
            assert_eq!(a.events[4].voice, "B");
            assert_eq!(a.events, streams(bar, false).events);
        }
    }

    #[test]
    fn missing_reverse_or_changed_rest_cannot_explain_merge() {
        for change in 0..8 {
            let mut a = streams(7, false);
            let mut b = streams(7, true);
            match change {
                0 => b.events[0].voice = "A".into(),
                1 => b.events[4].at = Time::new(1, 3).unwrap(),
                2 => b.events[4].voice = "A".into(),
                3 => b.events[4].visible = false,
                4 => b.events[4].staff = 1,
                5 => {
                    b.events[0].end = Time::new(1, 3).unwrap();
                    a.events[0].end = b.events[0].end
                }
                6 => {
                    b.events[2].at = Time::new(0, 1).unwrap();
                    a.events[2].at = b.events[2].at
                }
                _ => {
                    b.events[3].end = Time::new(5, 6).unwrap();
                    a.events[3].end = b.events[3].end
                }
            }
            let before = a.events.clone();
            assert!(bind_silent_members(&mut a, &b).is_err(), "change {change}");
            assert_eq!(a.events, before);
        }
    }

    #[test]
    fn unequal_subdivision_is_not_a_gap_but_a_hole_is() {
        let t = |n| Time::new(n, 7).unwrap();
        assert_eq!(
            union(vec![(t(2), t(3)), (t(0), t(2))]),
            Some(vec![(t(0), t(3))])
        );
        assert_ne!(
            union(vec![(t(0), t(1)), (t(2), t(3))]),
            Some(vec![(t(0), t(3))])
        );
        assert_eq!(union(vec![(t(0), t(2)), (t(1), t(3))]), None);
    }
}
