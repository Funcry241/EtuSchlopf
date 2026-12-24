//! Read-only candidate enumeration for two crossed original beam endings.
//! Input groups come only from the original owner. No permission to write.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub(super) struct Member {
    pub(super) source: usize,
    pub(super) measure: usize,
    pub(super) staff: u8,
    pub(super) onset: i64,
    pub(super) end: i64,
    pub(super) pitch: i32,
    pub(super) channel: usize,
}

type Bucket = (usize, u8, i64, usize, usize);

fn bucket(group: &mut [Member]) -> Option<Bucket> {
    group.sort_by_key(|row| row.onset);
    let (last, prefix) = group.split_last()?;
    let first = prefix.first()?;
    if first.channel == last.channel
        || prefix.iter().any(|row| row.channel != first.channel)
        || group.iter().any(|row| {
            row.measure != first.measure || row.staff != first.staff || row.onset >= row.end
        })
        || group.windows(2).any(|pair| pair[0].end != pair[1].onset)
    {
        return None;
    }
    Some((
        first.measure,
        first.staff,
        last.onset,
        first.channel.min(last.channel),
        first.channel.max(last.channel),
    ))
}

/// Only enumerate. The caller must retain the existing whole-plan checks.
/// Reject ambiguous sources, missing support, unison overlap and extra partners.
pub(super) fn candidates(groups: Vec<Vec<Member>>) -> Vec<BTreeMap<usize, usize>> {
    let mut by_end = BTreeMap::<Bucket, Vec<Vec<Member>>>::new();
    let mut used = BTreeSet::new();
    for mut group in groups {
        if group.iter().any(|row| !used.insert(row.source)) {
            return Vec::new();
        }
        if let Some(key) = bucket(&mut group) {
            by_end.entry(key).or_default().push(group);
        }
    }
    by_end
        .values()
        .filter_map(|rows| {
            let [a, b] = rows.as_slice() else { return None };
            if a.first()?.channel == b.first()?.channel
                || a.iter().any(|x| {
                    b.iter()
                        .any(|y| x.pitch == y.pitch && x.onset < y.end && y.onset < x.end)
                })
            {
                return None;
            }
            let mut allocation = BTreeMap::new();
            for group in [a, b] {
                let channel = group.first()?.channel;
                allocation.extend(group.iter().map(|row| (row.source, channel)));
            }
            Some(allocation)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> Vec<Vec<Member>> {
        let m = |source, onset, end, pitch, channel| Member {
            source,
            measure: 9,
            staff: 2,
            onset,
            end,
            pitch,
            channel,
        };
        vec![
            vec![m(21, 0, 3, 78, 8), m(32, 3, 4, 73, 8), m(82, 4, 6, 79, 6)],
            vec![m(54, 2, 4, 56, 6), m(40, 4, 5, 63, 8)],
        ]
    }
    #[test]
    fn distinct_unequal_endings_move_together() {
        let x = candidates(pair());
        assert_eq!(
            x,
            vec![BTreeMap::from([
                (21, 8),
                (32, 8),
                (82, 8),
                (54, 6),
                (40, 6)
            ])]
        );
    }
    #[test]
    fn order_and_channel_names_are_opaque() {
        let mut v = pair();
        v.reverse();
        for g in &mut v {
            g.reverse();
            for m in g {
                m.channel = if m.channel == 8 { 37 } else { 1 };
            }
        }
        assert_eq!(
            candidates(v),
            vec![BTreeMap::from([
                (21, 37),
                (32, 37),
                (82, 37),
                (54, 1),
                (40, 1)
            ])]
        );
    }
    #[test]
    fn lone_change_is_not_a_pair() {
        let mut v = pair();
        v.pop();
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_same_direction() {
        let mut v = pair();
        v[1][0].channel = 8;
        v[1][1].channel = 6;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn unisono_requires_a_separate_proof() {
        let mut v = pair();
        v[1][1].pitch = 79;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_hidden_gap() {
        let mut v = pair();
        v[0][0].end = 2;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_overlap() {
        let mut v = pair();
        v[0][0].end = 4;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_other_staff() {
        let mut v = pair();
        for m in &mut v[1] {
            m.staff = 1;
        }
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_other_bar() {
        let mut v = pair();
        for m in &mut v[1] {
            m.measure += 1;
        }
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_mixed_prefix() {
        let mut v = pair();
        v[0][1].channel = 6;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_duplicate_source() {
        let mut v = pair();
        v[0][1].source = 40;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_three_way_tie() {
        let mut v = pair();
        let mut other = v[1].clone();
        for m in &mut other {
            m.source += 50;
        }
        v.push(other);
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn no_zero_length() {
        let mut v = pair();
        v[0][2].end = 4;
        assert!(candidates(v).is_empty());
    }
    #[test]
    fn distinct_end_onsets() {
        let mut v = pair();
        v[1][0].end = 3;
        v[1][1].onset = 3;
        assert!(candidates(v).is_empty());
    }
}
