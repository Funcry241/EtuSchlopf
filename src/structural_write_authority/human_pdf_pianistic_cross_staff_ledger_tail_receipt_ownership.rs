// Canonical structural mutation ownership.
// Included in the pipeline lexical namespace to retain private selection facts.
// The complete preparation and mutation implementations live here; no forwarding facade.

#[path="rest_slot.rs"]
mod rest_slot;

type PreparedMissingRestInsertion = (
    String,
    Vec<RenderXmlPianisticMissingRestInsertAction>,
    usize,
    usize,
    Option<crate::master_state_identity::ExactTransformationReceipt>,
);

struct BoundaryForwardProjection<'a> {
    actual: &'a str,
    selection_xml: String,
    virtual_forwards: Vec<(std::ops::Range<usize>, usize)>,
}

impl<'a> BoundaryForwardProjection<'a> {
    fn from_custody(
        actual: &'a str,
        owned: &crate::arrangement::InteriorRestReadSet,
        retained: &BTreeSet<crate::midi_seed::RhythmicCreationIdentity>,
    ) -> anyhow::Result<Option<Self>> {
        if retained.is_empty() {
            return Ok(None);
        }
        let mut matched = BTreeSet::new();
        let mut spans = Vec::with_capacity(retained.len());
        for (span, root) in owned.boundary_carriers().filter(|(_, root)| retained.contains(root)) {
            anyhow::ensure!(matched.insert(root), "Retained IR16 root has duplicate current carriers");
            spans.push(span);
        }
        anyhow::ensure!(&matched == retained, "Retained IR16 root has no continued IR17 carrier");
        Self::bind(actual, spans).map(Some)
    }

    // The caller supplies the exact, continued rest spans withheld by a
    // verified legacy IR16 proposal in the actual epoch.
    fn bind(
        actual: &'a str,
        mut withheld: Vec<std::ops::Range<usize>>,
    ) -> anyhow::Result<Self> {
        withheld.sort_unstable_by_key(|span| span.start);
        let mut selection_xml = String::with_capacity(actual.len());
        let mut virtual_forwards = Vec::with_capacity(withheld.len());
        let mut cursor = 0;
        for span in withheld {
            let prefix = actual.get(cursor..span.start)
                .ok_or_else(|| anyhow::anyhow!("Overlapping retained rests"))?;
            let fragment = actual.get(span.clone())
                .ok_or_else(|| anyhow::anyhow!("Invalid retained rest range"))?;
            let document = roxmltree::Document::parse(fragment)?;
            let note = document.root_element();
            anyhow::ensure!(note.has_tag_name("note") && note.range() == (0..fragment.len())
                && note.attribute("print-object") != Some("no")
                && note.children().any(|node| node.has_tag_name("rest")),
                "Retained carrier is not an exact visible note range");
            let duration = extract_first_text_from_fragment(fragment, "duration")
                .and_then(|duration| duration.trim().parse::<i32>().ok())
                .filter(|duration| *duration > 0)
                .ok_or_else(|| anyhow::anyhow!("Retained rest has no positive duration"))?;
            let forward = render_forward_fragment(duration);
            selection_xml.push_str(prefix);
            let start = selection_xml.len() + forward.len() - forward.trim_start().len();
            selection_xml.push_str(&forward);
            virtual_forwards.push((start..selection_xml.len(), span.end));
            cursor = span.end;
        }
        selection_xml.push_str(&actual[cursor..]);
        Ok(Self { actual, selection_xml, virtual_forwards })
    }

    fn actual_range(
        &self,
        forward: std::ops::Range<usize>,
    ) -> anyhow::Result<Option<std::ops::Range<usize>>> {
        let (mut shadow_base, mut actual_base) = (0, 0);
        for (virtual_forward, actual_end) in &self.virtual_forwards {
            if forward.end <= virtual_forward.start {
                break;
            }
            if forward == *virtual_forward {
                return Ok(None);
            }
            anyhow::ensure!(forward.start >= virtual_forward.end,
                "Selected span straddles a virtual forward");
            (shadow_base, actual_base) = (virtual_forward.end, *actual_end);
        }
        let actual = actual_base + (forward.start - shadow_base)..
            actual_base + (forward.end - shadow_base);
        let selected = self.selection_xml.get(forward);
        anyhow::ensure!(selected.is_some() && self.actual.get(actual.clone()) == selected,
            "Selected span cannot be read back in the actual document");
        Ok(Some(actual))
    }
}

fn apply_pianistic_missing_rest_insert_with_receipt(
    xml: &str,
    max_actions: usize,
    blocked_examples: &mut Vec<String>,
) -> PreparedMissingRestInsertion {
    apply_pianistic_missing_rest_insert_in_view(xml, None, max_actions, blocked_examples)
        .expect("unprojected missing-rest preparation must preserve exact forward ranges")
}

fn apply_pianistic_missing_rest_insert_in_view(
    xml: &str,
    projection: Option<&BoundaryForwardProjection<'_>>,
    max_actions: usize,
    blocked_examples: &mut Vec<String>,
) -> anyhow::Result<PreparedMissingRestInsertion> {
    if let Some(projection) = projection {
        anyhow::ensure!(projection.actual == xml, "Foreign forward selection projection");
    }
    let selection_xml = projection.map_or(xml, |view| view.selection_xml.as_str());
    let (mut candidates, missing_seen) = build_missing_rest_insert_candidates(selection_xml, blocked_examples);
    rest_slot::bind(selection_xml, &mut candidates, |start,end| {
        projection.is_some_and(|view| view.virtual_forwards.iter().any(|(r,_)| *r==(start..end)))
    });
    let actual_range = |candidate: &RenderXmlMissingRestInsertCandidate| {
        let range = candidate.forward_start..candidate.forward_end;
        match projection {
            Some(view) => view.actual_range(range),
            None => Ok(Some(range)),
        }
    };
    let classified = candidates.iter().map(actual_range).collect::<anyhow::Result<Vec<_>>>()?;
    let mut selected = Vec::new();
    let mut occupied = Vec::<(usize, usize)>::new();
    for (candidate, actual) in candidates.iter().zip(&classified) {
        if selected.len() >= max_actions {
            break;
        }
        let overlaps = occupied.iter().any(|(start, end)| candidate.forward_start < *end && candidate.forward_end > *start);
        if overlaps {
            continue;
        }
        occupied.push((candidate.forward_start, candidate.forward_end));
        selected.push((candidate, actual));
    }
    let mut metric_by_scope = std::iter::once(selection_xml).map(render_scope_metric_expected_and_beat_map).peekable();
    let mut replacements = Vec::<(usize, usize, String)>::new();
    let mut actions = Vec::new();
    for (candidate, actual) in selected {
        let Some(actual) = actual else { continue; };
        let Some((expected, beat_unit)) = metric_by_scope.peek().and_then(|metrics| metrics.get(&candidate.scope)).copied() else {
            continue;
        };
        let Some(rest_note) = missing_rest_visible_sequence_template(
            &candidate.staff,
            &candidate.voice,
            candidate.onset,
            candidate.duration,
            expected,
            beat_unit,
        ) else { continue; };
        replacements.push((actual.start, actual.end, rest_note));
        actions.push(RenderXmlPianisticMissingRestInsertAction {
            scope: candidate.scope,
            staff: candidate.staff.clone(),
            voice: candidate.voice.clone(),
        });
    }
    let (out, missing_rest_receipt) = crate::structural_write_authority::apply_bound_missing_rest_batch_authorized(
        xml,
        replacements,
    );
    let out = out.ok_or_else(|| anyhow::anyhow!("Missing-rest capability refused the actual forward ranges"))?;
    let remaining_safe = classified.iter().filter(|range| range.is_some()).count();
    Ok((out, actions, remaining_safe, missing_seen, missing_rest_receipt))
}
