//! Carry the original scope of a pre-emission placement proof. A layout
//! proof can survive serialization changes only while the complete renderer
//! input and every covered original occurrence are preserved.

use roxmltree::{Document, Node, NodeType};
use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Clone, Debug)]
pub(super) struct FrozenNativeScope(Vec<Range<usize>>);

impl FrozenNativeScope {
    pub(super) fn new(mut spans: Vec<Range<usize>>) -> Option<Self> {
        spans.sort_by_key(|span| span.start);
        (!spans.is_empty()
            && spans.iter().all(|span| !span.is_empty())
            && spans.windows(2).all(|pair| pair[0].end <= pair[1].start))
            .then_some(Self(spans))
    }

    pub(super) fn carry_operations(
        &self,
        before: &str,
        after: &str,
        edits: &[(Range<usize>, &str)],
    ) -> Option<Self> {
        if !same_native_score_inputs(before, after) {
            return None;
        }
        let mut edits = edits.iter().peekable();
        let mut removed = 0;
        let mut inserted = 0;
        let mut successors = Vec::with_capacity(self.0.len());
        for span in &self.0 {
            while let Some((edit, replacement)) = edits.peek() {
                if edit.end > span.start {
                    break;
                }
                removed += edit.len();
                inserted += replacement.len();
                edits.next();
            }
            if edits.peek().is_some_and(|(edit, _)| edit.start < span.end) {
                return None;
            }
            let successor = span.start - removed + inserted..span.end - removed + inserted;
            if before.get(span.clone())? != after.get(successor.clone())? {
                return None;
            }
            successors.push(successor);
        }
        Some(Self(successors))
    }

    pub(super) fn carry_copies(
        &self,
        before: &str,
        after: &str,
        copies: &BTreeMap<(usize, usize), &Range<usize>>,
    ) -> Option<Self> {
        self.carry_projected(before, after, |span| {
            copies.get(&(span.start, span.end)).map(|&span| span.clone())
        })
    }

    pub(super) fn contains(&self, span: &Range<usize>) -> bool {
        self.0.iter().any(|original| original == span)
    }

    pub(super) fn carry_projected(
        &self,
        before: &str,
        after: &str,
        carry: impl Fn(Range<usize>) -> Option<Range<usize>>,
    ) -> Option<Self> {
        if !same_native_score_inputs(before, after) {
            return None;
        }
        Self::new(self.0.iter().cloned().map(carry).collect::<Option<_>>()?)
    }
}

pub(super) fn original_journal_preserves_scope(
    spans: Vec<Range<usize>>,
    journal: &crate::arrangement::representation_transport::RhythmicRepresentationTransport,
) -> bool {
    if journal.interior_role_steps().is_empty() {
        return false;
    }
    let Some(mut scope) = FrozenNativeScope::new(spans) else {
        return false;
    };
    for step in journal.interior_role_steps() {
        let (before, after) = step.original_documents();
        let edits = step.original_operations().iter()
            .map(|(span, replacement)| (span.clone(), replacement.as_str())).collect::<Vec<_>>();
        let Some(continued) = scope.carry_operations(before, after, &edits) else {
            return false;
        };
        scope = continued;
    }
    true
}

/// Compare the complete parsed score while retaining every text-bearing node
/// and all attributes. Only inter-element indentation is immaterial. A score
/// with an explicit XML whitespace override or unsupported parse stays open.
pub(super) fn same_native_score_inputs(before: &str, after: &str) -> bool {
    if before == after {
        return true;
    }
    let (Ok(before), Ok(after)) = (Document::parse(before), Document::parse(after)) else {
        return false;
    };
    let any_whitespace_override = [&before, &after].iter().any(|document| {
        document.descendants().any(|node| {
            node.attribute(("http://www.w3.org/XML/1998/namespace", "space"))
                .is_some()
        })
    });
    !any_whitespace_override && same_node(before.root(), after.root())
}

fn same_node(before: Node<'_, '_>, after: Node<'_, '_>) -> bool {
    if before.node_type() != after.node_type()
        || before.tag_name() != after.tag_name()
        || before.text() != after.text() && !before.is_element() && !before.is_root()
        || before.pi() != after.pi()
        || !before.attributes().eq(after.attributes())
        || !before.namespaces().eq(after.namespaces())
    {
        return false;
    }
    let mut old = meaningful_children(before);
    let mut new = meaningful_children(after);
    loop {
        match (old.next(), new.next()) {
            (None, None) => return true,
            (Some(left), Some(right)) if same_node(left, right) => {}
            _ => return false,
        }
    }
}

fn meaningful_children<'a, 'input>(node: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    let element_content = (node.is_root()
        || node.tag_name().namespace().is_none()
            && matches!(node.tag_name().name(), "score-partwise" | "part" | "measure" | "note"))
        && node.children().any(|child| child.is_element())
        && node.children().filter(|child| child.is_text()).all(xml_whitespace);
    node.children().filter(move |child| {
        !(element_content && child.node_type() == NodeType::Text && xml_whitespace(*child))
    })
}

fn xml_whitespace(node: Node<'_, '_>) -> bool {
    node.text().is_some_and(|text| text.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')))
}

#[cfg(test)]
#[path = "../tests/unit/native_rest_scope.rs"]
mod tests;
