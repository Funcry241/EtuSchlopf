use super::parse_atomic_notes;
use super::svg_notation_geometry::rests::{
    Reading, Scene, improves, required_rest_clearance_in_staff_spaces,
};
use crate::arrangement::InteriorRestReadSet;
use crate::pipeline::PhraseSvgPreview;
use anyhow::{Context, Result};
use roxmltree::{Document, Node};
use std::collections::BTreeMap;
use std::ops::Range;

#[path = "rest_svg_owned_clearance.rs"]
mod owned_clearance;

type Edit = (usize, usize, String);

struct Course {
    rests: Vec<Rest>,
    marks: Vec<Edit>,
}

struct Rest {
    note: Range<usize>,
    step: Range<usize>,
    octave: Range<usize>,
    anchor: i32,
    tags: [String; 3],
}

#[derive(Clone)]
struct RestMove {
    note: Range<usize>,
    fields: [Edit; 2],
}

impl Rest {
    fn movement(&self, anchor: i32) -> Option<RestMove> {
        let letter = *b"CDEFGAB".get(usize::try_from(anchor.rem_euclid(7)).ok()?)?;
        let octave = anchor.div_euclid(7);
        if !(0..=9).contains(&octave) {
            return None;
        }
        Some(RestMove {
            note: self.note.clone(),
            fields: [
                (
                    self.step.start,
                    self.step.end,
                    char::from(letter).to_string(),
                ),
                (self.octave.start, self.octave.end, octave.to_string()),
            ],
        })
    }
}

impl RestMove {
    fn note_replacement(&self, source: &str) -> Option<Edit> {
        let replacement = splice(source, self.note.clone(), self.fields.iter())?;
        Some((self.note.start, self.note.end, replacement))
    }
}

fn child<'a, 'input>(node: Node<'a, 'input>, tag: &str) -> Option<Node<'a, 'input>> {
    node.children().find(|n| n.has_tag_name(tag))
}

fn course(source: &str, owns_rest: impl Fn(usize, usize) -> bool) -> Option<Course> {
    let doc = Document::parse(source).ok()?;
    let root = doc.root_element();
    let mut parts = root.children().filter(|n| n.has_tag_name("part"));
    let part = parts.next()?;
    if !root.has_tag_name("score-partwise") || parts.next().is_some() {
        return None;
    }
    if !part
        .descendants()
        .filter(|n| n.has_tag_name("staves"))
        .map(|n| n.text())
        .eq(std::iter::once(Some("2")))
    {
        return None;
    }

    // Same written voice through the whole measure, including hidden carriers
    // and other staffs. These can interrupt a local three-event course.
    let notes: BTreeMap<_, _> = part
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .map(|n| (n.range().start, n))
        .collect();
    let mut voices = BTreeMap::<_, Vec<_>>::new();
    for event in parse_atomic_notes(source) {
        let measure = notes.get(&event.note_start)?.parent_element()?;
        if !measure.has_tag_name("measure") {
            return None;
        }
        let key = (measure.range().start, event.voice.clone());
        voices.entry(key).or_default().push(event);
    }
    let mut bass_clef = false;
    let mut bass_measures = BTreeMap::new();
    for measure in part.children().filter(|n| n.has_tag_name("measure")) {
        let mut saw_note = false;
        let mut stable = true;
        for item in measure.children().filter(Node::is_element) {
            if item.has_tag_name("note") {
                saw_note = true;
            }
            if item.has_tag_name("attributes") {
                for clef in item
                    .children()
                    .filter(|n| n.has_tag_name("clef") && n.attribute("number") == Some("2"))
                {
                    stable &= !saw_note;
                    bass_clef = child(clef, "sign").and_then(|n| n.text()) == Some("F")
                        && child(clef, "line").and_then(|n| n.text()) == Some("4")
                        && child(clef, "clef-octave-change").is_none();
                }
            }
        }
        bass_measures.insert(measure.range().start, stable && bass_clef);
    }

    let mut rests = Vec::new();
    let mut markers = BTreeMap::<usize, String>::new();
    for ((measure, _), voice) in &mut voices {
        if !bass_measures.get(measure).copied().unwrap_or(false) {
            continue;
        }
        voice.sort_by_key(|event| (event.start, event.note_start));
        for (index, window) in voice.windows(3).enumerate() {
            let [a, r, b] = window else { unreachable!() };
            if [a, r, b].iter().any(|event| {
                event.staff != "2" || !event.visible || event.is_chord || event.duration <= 0
            }) || owns_rest(r.note_start, r.note_end)
                || a.pitch.is_none()
                || r.pitch.is_some()
                || b.pitch.is_none()
                || a.start.checked_add(a.duration) != Some(r.start)
                || r.start.checked_add(r.duration) != Some(b.start)
                || voice
                    .get(index + 3)
                    .is_some_and(|next| next.start == b.start)
            {
                continue;
            }
            let positions = [a.note_start, r.note_start, b.note_start];
            let [Some(l), Some(rest_note), Some(rr)] =
                positions.map(|start| notes.get(&start).copied())
            else {
                continue;
            };
            if [l, rest_note, rr].iter().any(|n| {
                n.attribute("color").is_some() || n.attribute("print-object") == Some("no")
            }) || !matches!(
                child(rest_note, "type").and_then(|n| n.text()),
                Some("16th" | "eighth" | "32nd" | "64th")
            ) || child(rest_note, "dot").is_some()
                || child(rest_note, "beam").is_some()
                || child(rest_note, "time-modification").is_some()
                || child(rest_note, "notations").is_some()
            {
                continue;
            }
            let Some(rest) = child(rest_note, "rest") else {
                continue;
            };
            if rest.attribute("measure") == Some("yes") {
                continue;
            }
            let (Some(step), Some(octave)) =
                (child(rest, "display-step"), child(rest, "display-octave"))
            else {
                continue;
            };
            let (Some(letter), Some(number)) = (
                step.text()
                    .and_then(|s| "CDEFGAB".find(s).filter(|_| s.len() == 1)),
                octave
                    .text()
                    .and_then(|s| s.parse::<i32>().ok())
                    .filter(|v| (0..=9).contains(v)),
            ) else {
                continue;
            };
            let (Some(step), Some(octave)) = (
                step.first_child().filter(Node::is_text),
                octave.first_child().filter(Node::is_text),
            ) else {
                continue;
            };
            for start in positions {
                let marker = u16::try_from(markers.len()).ok()?;
                markers
                    .entry(start)
                    .or_insert_with(|| format!("#a2{marker:04x}"));
            }
            rests.push(Rest {
                note: rest_note.range(),
                step: step.range(),
                octave: octave.range(),
                anchor: 7 * number + i32::try_from(letter).ok()?,
                tags: positions.map(|start| markers[&start].clone()),
            });
        }
    }
    let marks = markers
        .into_iter()
        .map(|(start, tag)| {
            let at = start + "<note".len();
            (at, at, format!(" color=\"{tag}\""))
        })
        .collect();
    Some(Course { rests, marks })
}

fn splice<'a>(
    source: &'a str,
    bounds: Range<usize>,
    edits: impl Iterator<Item = &'a Edit>,
) -> Option<String> {
    let mut edits = edits.collect::<Vec<_>>();
    edits.sort_unstable_by_key(|(start, _, _)| *start);
    let mut spans = Vec::with_capacity(2 * edits.len() + 1);
    let mut cursor = bounds.start;
    for (start, end, text) in edits {
        if start > end || *end > bounds.end {
            return None;
        }
        spans.extend([source.get(cursor..*start)?, text.as_str()]);
        cursor = *end;
    }
    spans.push(source.get(cursor..bounds.end)?);
    Some(spans.concat())
}

fn preview_xml(source: &str, moves: &[RestMove], marks: &[Edit]) -> Option<String> {
    // The trials are composed from disjoint source spans. Color marks are
    // before the field replacements, even when both belong to one note.
    let edits = moves.iter().flat_map(|plan| &plan.fields).chain(marks);
    splice(source, 0..source.len(), edits)
}

struct VerifiedPlacement {
    moves: Vec<RestMove>,
    plain_xml: String,
}

/// A combined placement can shift unrelated notation even when each rest has
/// enough room. Each rest keeps the one order and admission of the trial: its
/// first individually proven pose against the unchanged page is its choice.
/// The complete composition is verified before it can reach the existing writer.
struct PlacementCandidate {
    flank_error: f64,
    travel: f64,
    anchor: i32,
}

struct PlacementProof<'a> {
    source: &'a str,
    marks: &'a [Edit],
    baseline: &'a Scene,
}

impl PlacementProof<'_> {
    // Both the individual and combined render must keep the clearance
    // in the marked page and pass the geometry proof in the plain page.
    fn confirms_move(plain: &Scene, marked: &Scene, rest: &Rest, before: &Reading) -> bool {
        marked.reading(&rest.tags).is_some_and(|after| {
            marked.clearance(&after) >= required_rest_clearance_in_staff_spaces()
                && plain.verifies_move(before, &after)
        })
    }

    fn verify(
        &self,
        selected: &[(&Rest, &Reading, RestMove)],
        render: &mut impl FnMut(&str) -> Option<Scene>,
    ) -> Option<VerifiedPlacement> {
        if selected.is_empty() {
            return None;
        }
        let edit_fields = selected.iter().flat_map(|(_, _, edit)| edit.fields.iter());
        let plain_xml = splice(self.source, 0..self.source.len(), edit_fields.clone())?;
        let plain = render(&plain_xml)?;
        let tagged_xml = splice(
            self.source,
            0..self.source.len(),
            edit_fields.chain(self.marks),
        )?;
        let tagged = render(&tagged_xml)?;
        if !tagged.proof_of_marks(&plain) {
            return None;
        }
        let mut origins = Vec::new();
        for (rest, old, _) in selected {
            if !Self::confirms_move(&plain, &tagged, rest, old) {
                return None;
            }
            origins.push(*old);
        }
        plain
            .verifies_neighborhood(self.baseline, &origins)
            .then(|| VerifiedPlacement {
                moves: selected.iter().map(|(_, _, edit)| edit.clone()).collect(),
                plain_xml,
            })
    }

    fn recover(
        &self,
        rests: &[Rest],
        origins: &[Option<Reading>],
        alternatives: &[Vec<PlacementCandidate>],
        render: &mut impl FnMut(&str) -> Option<Scene>,
    ) -> Option<VerifiedPlacement> {
        let mut survivors = Vec::new();
        for ((rest, origin), poses) in rests.iter().zip(origins).zip(alternatives) {
            let Some(origin) = origin else { continue };
            for pose in poses {
                let candidate = (rest, origin, rest.movement(pose.anchor)?);
                if self
                    .verify(std::slice::from_ref(&candidate), render)
                    .is_some()
                {
                    survivors.push(candidate);
                    break;
                }
            }
        }
        self.verify(&survivors, render)
    }
}

fn placement(
    source: &str,
    owned_rests: &InteriorRestReadSet,
    mut render: impl FnMut(&str) -> Option<Vec<String>>,
) -> Option<VerifiedPlacement> {
    let Course { rests, marks } = course(source, |start, end| owned_rests.contains_note(start, end))?;
    if rests.is_empty() {
        return None;
    }
    let mut read = |xml: &str| Scene::read(&render(xml)?);
    let baseline = read(source)?;
    let marked = read(&preview_xml(source, &[], &marks)?)?;
    if !marked.proof_of_marks(&baseline) {
        return None;
    }
    let origins = rests
        .iter()
        .map(|rest| marked.reading(&rest.tags))
        .collect::<Vec<_>>();
    let anchors = rests
        .iter()
        .zip(&origins)
        .map(|(rest, origin)| {
            let origin = origin.as_ref()?;
            // A diatonic step is half a staff space. This only seeds the trials:
            // the renderer can clamp or move the result by a different amount.
            let steps = (2.0 * (origin.height - origin.goal) / origin.space).round() as i32;
            rest.anchor.checked_add(steps)
        })
        .collect::<Vec<_>>();
    if anchors.iter().all(Option::is_none) {
        return None;
    }
    let mut placement_candidates: Vec<Vec<PlacementCandidate>> =
        (0..rests.len()).map(|_| Vec::new()).collect();
    for offset in [0, -1, 1, -2, 2] {
        let edits = rests
            .iter()
            .zip(&anchors)
            .filter_map(|(rest, anchor)| {
                let anchor = (*anchor)?.checked_add(offset)?;
                (rest.anchor != anchor)
                    .then(|| rest.movement(anchor))
                    .flatten()
            })
            .collect::<Vec<_>>();
        if edits.is_empty() {
            continue;
        }
        let Some(trial) = read(&preview_xml(source, &edits, &marks)?) else {
            continue;
        };
        for (((rest, anchor), origin), poses) in rests
            .iter()
            .zip(&anchors)
            .zip(&origins)
            .zip(&mut placement_candidates)
        {
            let (Some(anchor), Some(origin), Some(after)) =
                (anchor, origin, trial.reading(&rest.tags))
            else {
                continue;
            };
            let anchor = anchor.checked_add(offset)?;
            if rest.anchor == anchor
                || rest.movement(anchor).is_none()
                || !improves(origin, &after)
                || trial.clearance(&after) < required_rest_clearance_in_staff_spaces()
            {
                continue;
            }
            let error = (after.height - origin.goal).abs();
            let travel = (after.height - origin.height).abs();
            poses.push(PlacementCandidate {
                flank_error: error,
                travel,
                anchor,
            });
        }
    }
    // Sort once for both paths. Equal printed poses retain the trial order.
    let mut best = placement_candidates.iter_mut().map(|poses| {
        poses.sort_by(|a, b| {
            a.flank_error
                .total_cmp(&b.flank_error)
                .then_with(|| a.travel.total_cmp(&b.travel))
        });
        poses.first().map(|pose| pose.anchor)
    }).collect::<Vec<_>>();
    // A rejected move can no longer be an obstacle. Check the surviving
    // combination again, with no ranking across independent rests.
    for _ in 0..2 {
        let edits = rests
            .iter()
            .zip(&best)
            .filter_map(|(rest, rank)| rest.movement((*rank)?))
            .collect::<Vec<_>>();
        if edits.is_empty() {
            return None;
        }
        let plain_xml = preview_xml(source, &edits, &[])?;
        let final_scene = read(&plain_xml)?;
        let final_marked = read(&preview_xml(source, &edits, &marks)?)?;
        if !final_marked.proof_of_marks(&final_scene) {
            return None;
        }
        let mut verified = Vec::new();
        for ((rest, origin), rank) in rests.iter().zip(&origins).zip(&mut best) {
            if rank.is_none() {
                continue;
            }
            let before = origin.as_ref()?;
            if PlacementProof::confirms_move(&final_scene, &final_marked, rest, before) {
                verified.push(before);
            } else {
                *rank = None;
            }
        }
        if verified.len() == edits.len() {
            if final_scene.verifies_neighborhood(&baseline, &verified) {
                return Some(VerifiedPlacement {
                    moves: edits,
                    plain_xml,
                });
            }
            return PlacementProof {
                source,
                marks: &marks,
                baseline: &baseline,
            }
            .recover(&rests, &origins, &placement_candidates, &mut read);
        }
    }
    None
}

pub(crate) fn continued_master_rest_reads(
    master: &crate::structural_write_authority::MasterAdoptedState,
    source: &str,
) -> Result<InteriorRestReadSet> {
    let roles = master.selected_interior_roles().map_err(anyhow::Error::msg)?;
    anyhow::ensure!(
        roles.has_written_roles() && roles.first_open().is_none(),
        "FinalAutomaticRestClearance: missing continued Master roles"
    );
    roles.rest_read_set(source)
}

pub(crate) fn observe_automatic(
    source: &str,
    owned: &InteriorRestReadSet,
    preview: &mut PhraseSvgPreview,
) -> Result<usize> {
    let clearances = owned_clearance::measure(source, owned, |xml| {
        if preview.wants_slur_paint() {
            return None;
        }
        render_shadow(preview, xml)
    })
    .context("Pausenfreiheit im Schlussrender konnte nicht gemessen werden")?;
    for rest in &clearances {
        anyhow::ensure!(
            rest.passes(),
            "Pausenfreiheit im Schlussrender von 0,50 Zwischenräumen ist nicht belegt (XML-Position {})",
            rest.note.start
        );
    }
    Ok(clearances.len())
}

fn render_shadow(preview: &mut PhraseSvgPreview, source: &str) -> Option<Vec<String>> {
    preview.render(source, |path, bytes| {
        crate::structural_write_authority::write_renderer_feasibility_shadow_candidate_authorized(path, bytes).ok()
    })
}

pub(crate) fn preview_rest_height(
    source: String, roles: Option<&crate::arrangement::InteriorRoleEpoch>,
    preview: &mut PhraseSvgPreview,
) -> Result<String> {
    if preview.wants_slur_paint() {
        return Ok(source);
    }
    let rests = roles.map(|roles| roles.rest_read_set(&source)).transpose()?.unwrap_or_default();
    if let Some(verified) = placement(&source, &rests, |xml| render_shadow(preview, xml)) {
        let (post, receipts, _) = prepare_verified_rest_height(&source, verified)?;
        receipts.discard_unadopted(crate::master_state_identity::RenderDiscardReason::ReadOnlyProbe);
        preview.adopted = true;
        Ok(post)
    } else {
        Ok(source)
    }
}

fn prepare_verified_rest_height(
    source: &str, verified: VerifiedPlacement,
) -> Result<(String, crate::master_state_identity::RenderTransitionReceipts, usize)> {
    let edits = verified
        .moves
        .iter()
        .map(|plan| plan.note_replacement(source))
        .collect::<Option<Vec<_>>>()
        .context("Rest-height proof spans")?;
    let count = edits.len();
    let (post, receipt) =
        crate::structural_write_authority::apply_final_rest_glyph_height_authorized(
            source,
            edits,
        );
    let post = post.context("Rest-height authority rejected proven MusicXML spans")?;
    let mut receipts = crate::master_state_identity::RenderTransitionReceipts::new();
    receipts.push_exact(receipt);
    if post != verified.plain_xml {
        receipts
            .discard_unadopted(crate::master_state_identity::RenderDiscardReason::LosingCandidate);
        anyhow::bail!("Rest-height authority changed the proven bytes");
    }
    Ok((post, receipts, count))
}

pub(crate) fn adopt(
    state: &mut crate::structural_write_authority::RenderSovereignState,
    preview: &mut PhraseSvgPreview,
) -> Result<usize> {
    if preview.wants_slur_paint() {
        return Ok(0);
    }
    let root = state.require_state_root("FinalRenderedRestHeight");
    let owned_rests = state.interior_reads_for_root(&root)?;
    let Some(verified) = placement(root.document(), &owned_rests, |xml| {
        render_shadow(preview, xml)
    }) else {
        return Ok(0);
    };
    let (post, receipts, count) = prepare_verified_rest_height(root.document(), verified)?;
    use crate::structural_write_authority::{RenderCheckpointSink, RenderSinkKind};
    state.adopt_transition(
        root,
        &post,
        receipts,
        RenderSinkKind::Checkpoint(RenderCheckpointSink::FinalPianoRestGlyph),
        |path, _, candidate| {
            crate::structural_write_authority::write_final_piano_rest_glyph_checkpoint_authorized(
                path, candidate,
            )
        },
    )?;
    preview.adopted = true;
    Ok(count)
}

#[cfg(test)]
mod band_tests {
    use super::{child, course, placement};
    use roxmltree::{Document, Node};

    fn fixtures(baseline_count: usize) -> [(usize, &'static str, &'static str, i32); 3] {
        [(baseline_count, "D", "16th", 2), (4, "F", "eighth", 4), (4, "F", "32nd", 1)]
    }

    fn score(count: usize, step: &str, rest_type: &str, rest_duration: i32) -> String {
        let mut measures = String::new();
        for index in 0..count {
            let attributes = if index == 0 {
                r#"<attributes><divisions>8</divisions><staves>2</staves><clef number="2"><sign>F</sign><line>4</line></clef></attributes>"#
            } else {
                ""
            };
            let pitch = "<pitch><step>D</step><octave>3</octave></pitch>";
            let rest = format!(
                "<rest><display-step>{step}</display-step><display-octave>3</display-octave></rest>"
            );
            let mut notes = String::new();
            for (item, ticks, kind) in [
                (pitch, 8, "quarter"),
                (rest.as_str(), rest_duration, rest_type),
                (pitch, 8, "quarter"),
            ] {
                notes.push_str(&format!("<note>{item}<duration>{ticks}</duration><voice>2</voice><type>{kind}</type><staff>2</staff></note>"));
            }
            measures.push_str(&format!(
                "<measure number=\"{}\">{attributes}{notes}</measure>",
                index + 1
            ));
        }
        format!("<score-partwise><part id=\"P1\">{measures}</part></score-partwise>")
    }

    fn rect(class: &str, color: &str, x: i32, y: i32) -> String {
        format!(
            r#"<path class="{class}" fill="{color}" d="M{x},{y} L{},{y} L{},{} L{x},{} L{x},{y}"/>"#,
            x + 4,
            x + 4,
            y + 4,
            y + 4
        )
    }

    fn anchor(rest: Node<'_, '_>) -> i32 {
        let step = child(rest, "display-step").unwrap().text().unwrap();
        let octave: i32 = child(rest, "display-octave")
            .unwrap()
            .text()
            .unwrap()
            .parse()
            .unwrap();
        7 * octave + i32::try_from("CDEFGAB".find(step).unwrap()).unwrap()
    }

    fn original_anchor(xml: &str) -> i32 {
        let doc = Document::parse(xml).unwrap();
        anchor(doc.descendants().find(|n| n.has_tag_name("rest")).unwrap())
    }

    // A notation-shaped renderer double. A foreign mark can depend on one rest
    // or on a combination of rests. Its motion is observable only in the trial.
    fn render(xml: &str, original: i32, moves_other_ink: impl Fn(&[bool]) -> bool) -> Option<Vec<String>> {
        let doc = Document::parse(xml).ok()?;
        let mut svg = r#"<svg xmlns="http://www.w3.org/2000/svg">"#.to_owned();
        for y in (10..=50).step_by(10).chain((110..=150).step_by(10)) {
            svg.push_str(&format!(r##"<polyline class="StaffLines" fill="none" stroke="#000000" stroke-width="1" points="0,{y} 400,{y}"/>"##));
        }
        let mut moved = Vec::new();
        for (measure, element) in doc
            .descendants()
            .filter(|n| n.has_tag_name("measure"))
            .enumerate()
        {
            for (position, note) in element
                .children()
                .filter(|n| n.has_tag_name("note"))
                .enumerate()
            {
                let x =
                    35 + 95 * i32::try_from(measure).ok()? + 22 * i32::try_from(position).ok()?;
                let (class, y) = if let Some(r) = child(note, "rest") {
                    let steps = anchor(r) - original;
                    moved.push(steps != 0);
                    ("Rest", 200 - 5 * steps)
                } else {
                    ("Note", 132)
                };
                svg.push_str(&rect(
                    class,
                    note.attribute("color").unwrap_or("#000000"),
                    x,
                    y,
                ));
            }
        }
        svg.push_str(&rect(
            "Dynamic",
            "#000000",
            5,
            if moves_other_ink(&moved) { 86 } else { 80 },
        ));
        svg.push_str("</svg>");
        Some(vec![svg])
    }

    #[test]
    fn a_bound_rest_never_enters_the_height_trial() {
        let xml = score(2, "F", "eighth", 4);
        let unprotected = course(&xml, |_, _| false).unwrap();
        assert_eq!(unprotected.rests.len(), 2);
        let protected = &unprotected.rests[0].note;

        let eligible = course(&xml, |start, end| (start..end) == *protected).unwrap();
        assert_eq!(eligible.rests.len(), 1);
        assert_eq!(eligible.rests[0].note, unprotected.rests[1].note);
        assert!(eligible.marks.iter().all(|(start, _, _)| *start >= protected.end));
    }

    #[test]
    fn independent_rests_keep_their_band_position_next_to_an_unsafe_move() {
        for (count, step, kind, ticks) in fixtures(3) {
            let xml = score(count, step, kind, ticks);
            let original = original_anchor(&xml);
            for sensitive in 0..count {
                let result = placement(&xml, &Default::default(), |s| render(s, original, |m| m[sensitive]))
                    .expect("independent moves must survive");
                let doc = Document::parse(&result.plain_xml).unwrap();
                let changes: Vec<_> = doc.descendants()
                    .filter(|n| n.has_tag_name("rest"))
                    .map(|r| anchor(r) != original)
                    .collect();
                assert_eq!(changes, (0..count).map(|i| i != sensitive).collect::<Vec<_>>());
                assert_eq!(result.moves.len(), count - 1);
                assert!(!result.plain_xml.contains("color="));
            }
        }
    }

    #[test]
    fn individually_safe_positions_still_need_a_joint_ink_proof() {
        for (count, step, kind, ticks) in fixtures(2) {
            let xml = score(count, step, kind, ticks);
            let original = original_anchor(&xml);
            assert!(placement(&xml, &Default::default(), |s| render(s, original, |m| m[0] && m[1])).is_none());
        }
    }
}

#[cfg(test)]
mod locality_tests {
    use super::{child, placement};
    use roxmltree::{Document, Node};

    const LOW: (&str, i32) = ("D", 3);
    const HIGH: (&str, i32) = ("E", 4);

    fn score(flanks: &[(&str, i32)]) -> String {
        let mut measures = String::new();
        for (index, (step, octave)) in flanks.iter().enumerate() {
            let attributes = if index == 0 {
                r#"<attributes><divisions>4</divisions><staves>2</staves><clef number="2"><sign>F</sign><line>4</line></clef></attributes>"#
            } else {
                ""
            };
            let pitch = format!("<pitch><step>{step}</step><octave>{octave}</octave></pitch>");
            let rest =
                "<rest><display-step>D</display-step><display-octave>3</display-octave></rest>";
            let mut notes = String::new();
            for (item, ticks, kind) in [
                (pitch.as_str(), 4, "quarter"),
                (rest, 1, "16th"),
                (pitch.as_str(), 4, "quarter"),
            ] {
                notes.push_str(&format!("<note>{item}<duration>{ticks}</duration><voice>2</voice><type>{kind}</type><staff>2</staff></note>"));
            }
            measures.push_str(&format!(
                "<measure number=\"{}\">{attributes}{notes}</measure>",
                index + 1
            ));
        }
        format!("<score-partwise><part id=\"P1\">{measures}</part></score-partwise>")
    }

    fn rect(class: &str, color: &str, x: i32, y: i32) -> String {
        format!(
            r#"<path class="{class}" fill="{color}" d="M{x},{y} L{},{y} L{},{} L{x},{} L{x},{y}"/>"#,
            x + 4,
            x + 4,
            y + 4,
            y + 4
        )
    }

    fn diatonic(node: Node<'_, '_>, letter: &str, register: &str) -> i32 {
        let step = child(node, letter).unwrap().text().unwrap();
        let octave: i32 = child(node, register)
            .unwrap()
            .text()
            .unwrap()
            .parse()
            .unwrap();
        7 * octave + i32::try_from("CDEFGAB".find(step).unwrap()).unwrap()
    }

    fn anchor(rest: Node<'_, '_>) -> i32 {
        diatonic(rest, "display-step", "display-octave")
    }

    // The written pitch determines the flanking heads' vertical positions.
    fn render(xml: &str, snap: impl Fn(i32) -> i32, moves_other_ink: impl Fn(&[bool]) -> bool) -> Option<Vec<String>> {
        let doc = Document::parse(xml).ok()?;
        let mut svg = r#"<svg xmlns="http://www.w3.org/2000/svg">"#.to_owned();
        for y in (10..=50).step_by(10).chain((110..=150).step_by(10)) {
            svg.push_str(&format!(r##"<polyline class="StaffLines" fill="none" stroke="#000000" stroke-width="1" points="0,{y} 400,{y}"/>"##));
        }
        let mut moved = Vec::new();
        for (measure, element) in doc
            .descendants()
            .filter(|n| n.has_tag_name("measure"))
            .enumerate()
        {
            for (position, note) in element
                .children()
                .filter(|n| n.has_tag_name("note"))
                .enumerate()
            {
                let x =
                    35 + 95 * i32::try_from(measure).ok()? + 22 * i32::try_from(position).ok()?;
                let (class, y) = if let Some(r) = child(note, "rest") {
                    let steps = anchor(r) - 22;
                    moved.push(steps != 0);
                    ("Rest", 200 - 5 * snap(steps))
                } else {
                    let pitch = diatonic(child(note, "pitch")?, "step", "octave");
                    ("Note", 132 - 5 * (pitch - 22))
                };
                svg.push_str(&rect(
                    class,
                    note.attribute("color").unwrap_or("#000000"),
                    x,
                    y,
                ));
            }
        }
        svg.push_str(&rect(
            "Dynamic",
            "#000000",
            5,
            if moves_other_ink(&moved) { 86 } else { 80 },
        ));
        svg.push_str("</svg>");
        Some(vec![svg])
    }

    fn heights(flanks: &[(&str, i32)], sensitive: Option<usize>, snap: impl Fn(i32) -> i32) -> Vec<i32> {
        let xml = score(flanks);
        let r =
            placement(&xml, &Default::default(), |s| render(s, &snap, |m| sensitive.is_some_and(|i| m[i]))).expect("placement");
        let doc = Document::parse(&r.plain_xml).unwrap();
        doc.descendants()
            .filter(|n| n.has_tag_name("rest"))
            .map(anchor)
            .collect()
    }

    #[test]
    fn a_rest_choice_does_not_depend_on_an_unsafe_neighbour() {
        let normal = heights(&[LOW, HIGH], None, |s| s);
        let with_neighbour = heights(&[LOW, HIGH], Some(0), |s| s);
        assert!(normal[1] > normal[0]);
        assert_eq!(normal[1], with_neighbour[1]);
        assert_ne!(normal[0], with_neighbour[0]);
        let reversed = heights(&[HIGH, LOW], Some(1), |s| s);
        assert_eq!(reversed, [with_neighbour[1], with_neighbour[0]]);
    }

    #[test]
    fn equal_printed_positions_choose_the_same_written_anchor() {
        // Two neighbouring written pitches print at one full staff space.
        let snap = |steps: i32| 2 * (steps + 1).div_euclid(2);
        let normal = heights(&[LOW, HIGH], None, snap);
        let individual = heights(&[LOW, HIGH], Some(0), snap);
        assert_eq!(normal[1], heights(&[LOW, HIGH], None, |steps| steps)[1]);
        assert_eq!(normal[1], individual[1]);
    }
}
