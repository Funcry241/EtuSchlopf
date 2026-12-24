//! Read both complete documents before any H3 output. Each editable scalar
//! belongs to one pitched attack (including its chord members). All other
//! bytes, including rests and coverage markers, must survive unchanged.
use super::{H3PrintDirection, H3PrintGroup};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

fn child<'a, 'b>(note: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    let mut list = note.children().filter(|n| n.has_tag_name(name));
    let first = list.next()?;
    list.next().is_none().then_some(first)
}
fn scalars(xml: &str, groups: &[H3PrintGroup]) -> Option<Vec<(usize, std::ops::Range<usize>)>> {
    let doc = Document::parse(xml).ok()?;
    let part = child(doc.root_element(), "part")?;
    let mut selected = BTreeMap::new();
    for (index, g) in groups.iter().enumerate() {
        for &ordinal in &g.pitched_ordinals {
            if selected.insert((g.measure, ordinal), index).is_some() {
                return None;
            }
        }
    }
    let mut out = Vec::new();
    for (i, m) in part
        .children()
        .filter(|n| n.has_tag_name("measure"))
        .enumerate()
    {
        let mut ordinal = 0;
        let mut attack = None;
        for note in m.children().filter(Node::is_element) {
            if !note.has_tag_name("note") || child(note, "pitch").is_none() {
                attack = None;
                continue;
            }
            let here = selected.remove(&(i + 1, ordinal));
            ordinal += 1;
            if child(note, "chord").is_none() {
                attack = here
            } else if here.is_some() {
                return None;
            }
            let Some(index) = attack else { continue };
            let staff =
                child(note, "staff").map_or(Some(1u8), |n| n.text()?.trim().parse().ok())?;
            if groups[index].staff != staff {
                return None;
            }
            let stem = child(note, "stem")?;
            let value = stem.first_child()?;
            if !value.is_text()
                || value.next_sibling().is_some()
                || !matches!(value.text()?, "up" | "down")
            {
                return None;
            }
            out.push((index, value.range()));
        }
    }
    selected.is_empty().then_some(out)
}

pub(super) fn verified(before: &str, after: &str, groups: &[H3PrintGroup]) -> Option<()> {
    let old = scalars(before, groups)?;
    let new = scalars(after, groups)?;
    if old.len() != new.len() || new.is_empty() {
        return None;
    }
    let mut changed = BTreeSet::new();
    let mut a = 0;
    let mut b = 0;
    for ((i, x), (j, y)) in old.into_iter().zip(new) {
        let expected = match groups[i].direction {
            H3PrintDirection::Up => "up",
            H3PrintDirection::Down => "down",
        };
        if i != j
            || before.get(a..x.start)? != after.get(b..y.start)?
            || after.get(y.clone())? != expected
        {
            return None;
        }
        if before.get(x.clone())? != expected {
            changed.insert(i);
        }
        a = x.end;
        b = y.end;
    }
    (changed.len() == groups.len() && before.get(a..)? == after.get(b..)?).then_some(())
}
