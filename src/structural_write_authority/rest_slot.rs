//! Only distinguish a real collision of identical time spans. No new gap,
//! staff, voice or duration is proposed here. Candidate selection and the
//! protected-boundary projection retain their existing vetoes.
use super::{
    RenderXmlMissingRestInsertCandidate as Candidate,
    collect_forward_spans_for_missing_rest_insert as spans,
};
use roxmltree::{Document, Node};
use std::collections::{BTreeMap, BTreeSet};

type Range = (usize, usize);
fn lane<'a>(node: Node<'a, '_>) -> Option<(&'a str, &'a str)> {
    let get = |tag: &str| {
        let mut children = node.children().filter(|n| n.has_tag_name(tag));
        let v = children.next()?.text()?.trim();
        (children.next().is_none() && !v.is_empty()).then_some(v)
    };
    Some((get("staff")?, get("voice")?))
}

// A run begins at the measure start or a backup. Every other note must
// corroborate its lane. A run with no independent note cannot identify itself.
fn select(xml: &str, options: &[Range], staff: &str, voice: &str) -> Option<Range> {
    let doc = Document::parse(xml).ok()?;
    let mut matched = None;
    let mut seen = BTreeSet::new();
    for bar in doc.descendants().filter(|n| n.has_tag_name("measure")) {
        let nodes = bar.children().filter(Node::is_element).collect::<Vec<_>>();
        for run in nodes.split(|n| n.has_tag_name("backup")) {
            for slot in run.iter().filter(|n| n.has_tag_name("forward")) {
                let key = (slot.range().start, slot.range().end);
                if !options.contains(&key) {
                    continue;
                }
                if !seen.insert(key) {
                    return None;
                }
                let mut notes = run.iter().filter(|n| n.has_tag_name("note"));
                let bound = lane(*notes.next()?)?;
                if !notes.all(|n| lane(*n) == Some(bound)) {
                    return None;
                }
                if slot
                    .children()
                    .any(|n| n.has_tag_name("staff") || n.has_tag_name("voice"))
                    && lane(*slot) != Some(bound)
                {
                    return None;
                }
                if bound == (staff, voice) && matched.replace(key).is_some() {
                    return None;
                }
            }
        }
    }
    (seen.len() == options.len()).then_some(matched).flatten()
}

pub(super) fn bind(
    xml: &str,
    candidates: &mut Vec<Candidate>,
    protected: impl Fn(usize, usize) -> bool,
) {
    if candidates.is_empty() {
        return;
    }
    let mut choices = BTreeMap::<_, Vec<_>>::new();
    for f in spans(xml) {
        choices
            .entry((f.scope, f.onset, f.duration))
            .or_default()
            .push((f.start, f.end));
    }
    candidates.retain_mut(|c|{
        let Some(options)=choices.get(&(c.scope,c.onset,c.duration)) else{return false};
        if options.len()==1{return options[0]==(c.forward_start,c.forward_end)}
        // Keep a protected placeholder in its original selection position.
        // The projection will withhold it before any writing takes place.
        if protected(c.forward_start,c.forward_end){return true}
        let picked=select(xml,options,&c.staff,&c.voice);
        if crate::pipeline::render::render_performance_trace_enabled(){
            eprintln!("RestSlot: bar={} at={} duration={} staff={} voice={} options={} approved={} relocated={}",
                c.scope,c.onset,c.duration,c.staff,c.voice,options.len(),picked.is_some(),picked.is_some_and(|r|r!=(c.forward_start,c.forward_end)));
        }
        let Some((start,end))=picked else{return false};
        c.forward_start=start;
        c.forward_end=end;
        true
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    const ADVANCE: &str = "<forward><duration>12</duration></forward>";
    fn choose(a: &str, b: &str, staff: &str, voice: &str) -> Option<usize> {
        let xml = format!(
            "<part><measure>{a}{ADVANCE}<backup><duration>24</duration></backup>{b}{ADVANCE}</measure></part>"
        );
        let options = xml
            .match_indices(ADVANCE)
            .map(|(i, _)| (i, i + ADVANCE.len()))
            .collect::<Vec<_>>();
        let hit = select(&xml, &options, staff, voice)?;
        options.iter().position(|v| *v == hit)
    }
    fn note(staff: &str, voice: &str) -> String {
        format!(
            "<note><rest/><duration>12</duration><voice>{voice}</voice><staff>{staff}</staff></note>"
        )
    }
    #[test]
    fn correct_lane_in_both_orders_and_on_either_staff() {
        for staff in ["1", "2"] {
            let (a, b) = (note(staff, "alto"), note(staff, "inner"));
            assert_eq!(choose(&a, &b, staff, "inner"), Some(1));
            assert_eq!(choose(&b, &a, staff, "inner"), Some(0));
            assert_eq!(choose(&a, &b, staff, "alto"), Some(0));
            assert_eq!(choose(&a, &b, staff, "unknown"), None);
        }
    }
    #[test]
    fn ambiguous_unbound_or_mixed_runs_stay_open() {
        let a = note("2", "A");
        let b = note("1", "A");
        assert_eq!(choose(&a, &b, "1", "A"), Some(1));
        assert_eq!(choose(&a, &a, "2", "A"), None);
        assert_eq!(choose("", &a, "2", "A"), None);
        assert_eq!(choose(&format!("{a}{b}"), &b, "1", "A"), None);
    }
}
