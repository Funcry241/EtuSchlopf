// Joint global page+system reflow candidate and cutover validation.
//
// Candidate construction remains side-effect free. The selected PageCount
// preference candidate is already bound to final-notation demand, accepted
// capacity, the structural system-length bound and the observed vertical
// systems-per-page ceiling. This module converts that selected candidate into
// the single joint Page/System plan and validates its promotion into the
// existing HorizontalLayoutPlan authority.

#[derive(Debug, Clone, PartialEq, Eq)]
struct GlobalHorizontalPageSystemPlan {
    starts_new_system: Vec<bool>,
    starts_new_page: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GlobalHorizontalSystemLoadEvidence {
    start_measure: usize,
    end_measure: usize,
    load: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct HorizontalMeasureDemandEvidence {
    written: Vec<usize>,
    terminal_rest_reserve: Option<usize>,
}

impl std::ops::Deref for HorizontalMeasureDemandEvidence {
    type Target = Vec<usize>;

    fn deref(&self) -> &Self::Target {
        &self.written
    }
}

#[cfg(test)]
impl std::ops::DerefMut for HorizontalMeasureDemandEvidence {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.written
    }
}

#[cfg(test)]
impl From<Vec<usize>> for HorizontalMeasureDemandEvidence {
    fn from(written: Vec<usize>) -> Self {
        Self { written, terminal_rest_reserve: None }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GlobalHorizontalPageSystemPlanAudit {
    compact_geometry_planned: bool,
    slots_compared: usize,
    preferred_pages: usize,
    selected_pages: usize,
    feasible_page_counts: Vec<usize>,
    authoritative_systems: usize,
    selected_systems: usize,
    authoritative_singletons: usize,
    selected_singletons: usize,
    // The seed breaks the accepted limits itself and therefore bounds nothing.
    seed_exceeds_limits: bool,
    system_break_changes: usize,
    page_break_changes: usize,
    added_system_breaks: usize,
    removed_system_breaks: usize,
    added_page_breaks: usize,
    removed_page_breaks: usize,
    authoritative_min_page_slots: usize,
    authoritative_max_page_slots: usize,
    selected_min_page_slots: usize,
    selected_max_page_slots: usize,
    authoritative_min_systems_per_page: usize,
    authoritative_max_systems_per_page: usize,
    selected_min_systems_per_page: usize,
    selected_max_systems_per_page: usize,
    max_authoritative_system_measures: usize,
    max_allowed_system_measures: usize,
    max_selected_system_measures: usize,
    vertical_max_systems_per_page: usize,
    accepted_system_capacity: usize,
    max_selected_system_load: usize,
    selected_system_load_evidence: Vec<GlobalHorizontalSystemLoadEvidence>,
    selected_measure_demand_evidence: HorizontalMeasureDemandEvidence,
    selected_measure_clearance_edge_evidence: Vec<usize>,
    forced_over_capacity_singletons: usize,
    selected_nonterminal_thin_pages: usize,
    selected_avoidable_thin_pages: usize,
}

const FINAL_SELECTED_PLAN_DEMAND_MESSAGE_PREFIX: &str =
    "HorizontalLayoutFinalSelectedPlanDemandBinding:";

// The selector minimises (systems, singletons) in this order over every plan
// inside the accepted limits. A seed inside these limits is one of its choices,
// so the selection can never rank behind it. A seed outside is no choice.
fn seed_bound_holds(seed_exceeds_limits: bool, selected: (usize, usize), seed: (usize, usize)) -> bool {
    seed_exceeds_limits || selected <= seed
}

impl GlobalHorizontalPageSystemPlanAudit {
    fn selected_system_load_projection(&self) -> String {
        if self.selected_system_load_evidence.is_empty() {
            return "none".to_string();
        }
        self.selected_system_load_evidence
            .iter()
            .map(|row| {
                if row.start_measure == row.end_measure {
                    format!("{}={}", row.start_measure, row.load)
                } else {
                    format!("{}-{}={}", row.start_measure, row.end_measure, row.load)
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    fn selected_measure_demand_projection(&self) -> String {
        if self.selected_measure_demand_evidence.is_empty() {
            return "none".to_string();
        }
        self.selected_measure_demand_evidence
            .iter()
            .enumerate()
            .map(|(index, demand)| format!("{}={}", index + 1, demand))
            .collect::<Vec<_>>()
            .join(",")
    }

    fn final_selected_plan_demand_binding_projection(
        &self,
        plan: &HorizontalLayoutPlan,
    ) -> anyhow::Result<String> {
        if self.accepted_system_capacity == 0
            || self.selected_measure_demand_evidence.is_empty()
            || self.selected_measure_demand_evidence.len() != plan.slots.len()
            || self.selected_measure_clearance_edge_evidence.len() != plan.slots.len()
        {
            anyhow::bail!(
                "HorizontalLayoutFinalSelectedPlanDemandBinding: Planner-Demands, Capacity und finaler Plan besitzen keine exakte Slotbindung"
            );
        }

        let mut system_starts = vec![0usize];
        for (index, slot) in plan.slots.iter().enumerate().skip(1) {
            if slot.directives.starts_new_page || slot.directives.starts_new_system {
                system_starts.push(index);
            }
        }

        let mut selected_system_loads = Vec::with_capacity(system_starts.len());
        for (system_index, start) in system_starts.iter().copied().enumerate() {
            let end = system_starts
                .get(system_index + 1)
                .copied()
                .unwrap_or(plan.slots.len());
            if start >= end {
                anyhow::bail!(
                    "HorizontalLayoutFinalSelectedPlanDemandBinding: ungueltige finale Systempartition"
                );
            }
            let load = self.selected_measure_demand_evidence[start..end]
                .iter()
                .copied()
                .fold(0usize, usize::saturating_add);
            if load > self.accepted_system_capacity {
                anyhow::bail!(
                    "HorizontalLayoutFinalSelectedPlanDemandBinding: finales System {}-{} ueberschreitet gebundene Planner-Capacity {} mit Last {}",
                    start + 1,
                    end,
                    self.accepted_system_capacity,
                    load
                );
            }
            let range = if start + 1 == end {
                format!("{}", start + 1)
            } else {
                format!("{}-{}", start + 1, end)
            };
            selected_system_loads.push(format!("{range}={load}"));
        }

        Ok(format!(
            "{} AcceptedSystemCapacity {} | SelectedSystemLoads {} | SelectedMeasureDemands {} | Source existing_joint_planner_measure_demands_recomposed_to_final_selected_plan | MeasureDemandRecompose exact | ModelRecompute nein | ThresholdChange nein | PolicyWrite nein",
            FINAL_SELECTED_PLAN_DEMAND_MESSAGE_PREFIX,
            self.accepted_system_capacity,
            selected_system_loads.join(","),
            self.selected_measure_demand_projection(),
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct JointPageSystemSegmentPartition {
    system_lengths: Vec<usize>,
    systems: usize,
    singletons: usize,
    forced_over_capacity_singletons: usize,
    slack_square_sum: u128,
    max_system_load: usize,
}

impl JointPageSystemSegmentPartition {
    fn empty() -> Self {
        Self {
            system_lengths: Vec::new(),
            systems: 0,
            singletons: 0,
            forced_over_capacity_singletons: 0,
            slack_square_sum: 0,
            max_system_load: 0,
        }
    }

    fn is_better_than(&self, other: &Self) -> bool {
        (
            self.systems,
            self.singletons,
            self.forced_over_capacity_singletons,
            self.slack_square_sum,
            &self.system_lengths,
        ) < (
            other.systems,
            other.singletons,
            other.forced_over_capacity_singletons,
            other.slack_square_sum,
            &other.system_lengths,
        )
    }
}

#[derive(Clone, Copy, Default)]
struct SegmentSuffix {
    first_length: usize,
    systems: usize,
    singletons: usize,
    forced_over_capacity_singletons: usize,
    slack_square_sum: u128,
    max_system_load: usize,
}

impl SegmentSuffix {
    fn rank(self) -> (usize, usize, usize, u128, usize) {
        (
            self.systems,
            self.singletons,
            self.forced_over_capacity_singletons,
            self.slack_square_sum,
            self.first_length,
        )
    }
}

// Physical limits are optional negative evidence. Never compare millispaces
// with the legacy ranking points. Intervals use zero-based [start,end).
#[derive(Debug, Clone, PartialEq, Eq)]
struct LayoutMeasures<'a> {
    xml: &'a str,
    facts: HorizontalLayoutFactSnapshot,
    points: Vec<usize>,
    physical: Option<&'a ProvenLayout<'a>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProvenLayout<'a> {
    xml: &'a str,
    profile: &'a str,
    usable_width: u64,
    usable_height: u64,
    system_gap: u64,
    // Only certified bounds valid for every applicable page context.
    // None means unresolved. Body excludes the first slot's opening block.
    opening: Vec<Option<u64>>,
    intervals: std::collections::BTreeMap<(usize, usize), (u64, u64)>,
}

impl<'a> LayoutMeasures<'a> {
    fn capture(
        xml: &'a str,
        profile: &str,
        proof: Option<&'a ProvenLayout<'a>>,
    ) -> anyhow::Result<Self> {
        let facts = HorizontalLayoutFactSnapshot::capture_final_notation(xml)?;
        let points = facts
            .slots
            .iter()
            .map(global_reflow_measure_demand)
            .collect();
        let physical = proof.filter(|p| {
            !profile.is_empty()
                && p.xml == xml
                && p.profile == profile
                && p.opening.len() == facts.slots.len()
                && p.usable_width > 0
                && p.usable_height > 0
        });
        Ok(Self {
            xml,
            facts,
            points,
            physical,
        })
    }
}

impl ProvenLayout<'_> {
    fn bounds(&self, start: usize, end: usize) -> Option<(u128, u64)> {
        let &(body, height) = self.intervals.get(&(start, end))?;
        let opening = self.opening.get(start).copied().flatten()?;
        Some((u128::from(body) + u128::from(opening), height))
    }

    fn allows(&self, start: usize, end: usize) -> bool {
        self.bounds(start, end)
            .is_none_or(|(w, h)| w <= u128::from(self.usable_width) && h <= self.usable_height)
    }

    fn page_fits(&self, mut start: usize, lengths: &[usize]) -> bool {
        let mut used = 0u128;
        for (i, &len) in lengths.iter().enumerate() {
            if !self.allows(start, start + len) {
                return false;
            }
            if i != 0 {
                used += u128::from(self.system_gap);
            }
            used += u128::from(self.bounds(start, start + len).map_or(0, |(_, h)| h));
            start += len;
        }
        used <= u128::from(self.usable_height)
    }
}

// Only needed when the best width-only plan is too tall. One suffix
// per slot is insufficient: keep distinct remaining-height budgets.
fn height_partition(
    proof: &ProvenLayout<'_>,
    offset: usize,
    demands: &[usize],
    capacity: usize,
    max_len: usize,
) -> Option<JointPageSystemSegmentPartition> {
    let mut states = vec![std::collections::BTreeMap::new(); demands.len() + 1];
    states[0].insert(0u64, JointPageSystemSegmentPartition::empty());
    for start in 0..demands.len() {
        let prefixes = std::mem::take(&mut states[start]);
        let mut load = 0usize;
        for len in 1..=max_len.min(demands.len() - start) {
            load = load.saturating_add(demands[start + len - 1]);
            if load > capacity {
                break;
            }
            let a = offset + start;
            if !proof.allows(a, a + len) {
                continue;
            }
            let height = proof.bounds(a, a + len).map_or(0, |(_, h)| h);
            for (&used, prefix) in &prefixes {
                let gap = if start == 0 { 0 } else { proof.system_gap };
                let Some(next) = used
                    .checked_add(gap)
                    .and_then(|u| u.checked_add(height))
                    .filter(|&u| u <= proof.usable_height)
                else {
                    continue;
                };
                let mut path = prefix.clone();
                path.system_lengths.push(len);
                path.systems += 1;
                path.singletons += usize::from(len == 1);
                path.max_system_load = path.max_system_load.max(load);
                path.slack_square_sum = path
                    .slack_square_sum
                    .saturating_add(((capacity - load) as u128).pow(2));
                let at = &mut states[start + len];
                if at.get(&next).is_none_or(|prior| path.is_better_than(prior)) {
                    at.insert(next, path);
                }
            }
        }
    }
    states
        .pop()?
        .into_values()
        .reduce(|a, b| if a.is_better_than(&b) { a } else { b })
}

fn best_segment_partition(
    demands: &[usize],
    capacity: usize,
    max_system_measures: usize,
    admissible: impl Fn(usize, usize) -> bool,
) -> Option<JointPageSystemSegmentPartition> {
    let mut suffix = vec![None; demands.len() + 1];
    suffix[demands.len()] = Some(SegmentSuffix::default());

    for start in (0..demands.len()).rev() {
        let max_len = max_system_measures.min(demands.len() - start);
        let mut best: Option<SegmentSuffix> = None;
        let mut load = 0usize;

        for len in 1..=max_len {
            load = load.saturating_add(demands[start + len - 1]);
            // Only the additive legacy load is monotone. The supplied interval
            // predicate may recover when a closing symbol changes. Never break on it.
            if len > 1 && load > capacity {
                break;
            }
            if !admissible(start, len) {
                continue;
            }
            let Some(tail) = suffix[start + len] else {
                continue;
            };
            let slack = capacity.saturating_sub(load) as u128;
            let candidate = SegmentSuffix {
                first_length: len,
                systems: tail.systems + 1,
                singletons: tail.singletons + usize::from(len == 1),
                forced_over_capacity_singletons: tail.forced_over_capacity_singletons
                    + usize::from(len == 1 && load > capacity),
                slack_square_sum: tail
                    .slack_square_sum
                    .saturating_add(slack.saturating_mul(slack)),
                max_system_load: tail.max_system_load.max(load),
            };
            // At a fixed start, different candidates have different first lengths.
            // That number settles the original lexicographic path tie.
            if best.is_none_or(|current| candidate.rank() < current.rank()) {
                best = Some(candidate);
            }
        }
        suffix[start] = best;
    }

    let best = suffix[0]?;
    let mut system_lengths = Vec::with_capacity(best.systems);
    let mut start = 0;
    while start < demands.len() {
        let len = suffix[start]?.first_length;
        system_lengths.push(len);
        start += len;
    }
    Some(JointPageSystemSegmentPartition {
        system_lengths,
        systems: best.systems,
        singletons: best.singletons,
        forced_over_capacity_singletons: best.forced_over_capacity_singletons,
        slack_square_sum: best.slack_square_sum,
        max_system_load: best.max_system_load,
    })
}

struct GlobalHorizontalAuthoritativePageShape {
    page_starts: Vec<usize>,
    page_system_lengths: Vec<Vec<usize>>,
    min_page_slots: usize,
    max_page_slots: usize,
    min_systems_per_page: usize,
    max_systems_per_page: usize,
    max_system_measures: usize,
}

fn authoritative_page_shape(
    plan: &HorizontalLayoutPlan,
) -> anyhow::Result<GlobalHorizontalAuthoritativePageShape> {
    let page_starts = global_reflow_page_starts(plan);
    if page_starts.is_empty() {
        anyhow::bail!("GlobalHorizontalPageSystemPlan: keine autoritativen Seiten");
    }

    let mut page_system_lengths = Vec::with_capacity(page_starts.len());
    let mut min_page_slots = usize::MAX;
    let mut max_page_slots = 0usize;
    let mut min_systems_per_page = usize::MAX;
    let mut max_systems_per_page = 0usize;
    let mut max_system_measures = 0usize;

    for (page_index, page_start) in page_starts.iter().copied().enumerate() {
        let page_end = page_starts
            .get(page_index + 1)
            .copied()
            .unwrap_or(plan.slots.len());
        if page_start >= page_end {
            anyhow::bail!("GlobalHorizontalPageSystemPlan: ungueltige autoritative Page-Grenze");
        }
        let lengths = global_reflow_baseline_system_lengths_for_page(plan, page_start, page_end);
        min_page_slots = min_page_slots.min(page_end - page_start);
        max_page_slots = max_page_slots.max(page_end - page_start);
        min_systems_per_page = min_systems_per_page.min(lengths.len());
        max_systems_per_page = max_systems_per_page.max(lengths.len());
        max_system_measures = max_system_measures.max(lengths.iter().copied().max().unwrap_or(0));
        page_system_lengths.push(lengths);
    }

    Ok(GlobalHorizontalAuthoritativePageShape {
        page_starts,
        page_system_lengths,
        min_page_slots,
        max_page_slots,
        min_systems_per_page,
        max_systems_per_page,
        max_system_measures: max_system_measures.max(1),
    })
}


fn build_global_horizontal_page_system_plan(
    xml: &str,
    authoritative_plan: &HorizontalLayoutPlan,
    preference_audit: &GlobalHorizontalPageCountPreferenceAudit<'_>,
) -> anyhow::Result<(
    GlobalHorizontalPageSystemPlan,
    GlobalHorizontalPageSystemPlanAudit,
)> {
    let measures = preference_audit.measures;
    anyhow::ensure!(measures.xml == xml, "Joint plan: stale measure table");
    let facts = &measures.facts;
    let slots = authoritative_plan.slots.len();
    if slots == 0
        || facts.slots.len() != slots
        || preference_audit.slots_compared != slots
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemPlan: finale Facts, autoritativer Plan und Preference-Frontier besitzen keine exakte Slotbindung"
        );
    }

    let selected = preference_audit
        .selected_preference_candidate
        .as_ref()
        .ok_or_else(|| {
            anyhow::anyhow!(
                "GlobalHorizontalPageSystemPlan: keine autorisierbare PageCount-Preference-Auswahl"
            )
        })?;
    if selected.pages == 0
        || selected.pages > preference_audit.preferred_pages
        || selected.pages < preference_audit.first_tested_pages
        || selected.page_slot_lengths.len() != selected.pages
        || selected.page_system_lengths.len() != selected.pages
        || selected.forced_over_capacity_singletons != 0
        || !preference_audit
            .feasible_candidates
            .iter()
            .any(|candidate| candidate == selected)
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemPlan: Preference-Auswahl ist nicht exakt an die harte FullFrontier gebunden"
        );
    }

    let demands = measures.points.as_slice();
    let authoritative_shape = authoritative_page_shape(authoritative_plan)?;
    let authoritative_systems = authoritative_shape
        .page_system_lengths
        .iter()
        .map(Vec::len)
        .sum::<usize>();
    let authoritative_singletons = authoritative_shape
        .page_system_lengths
        .iter()
        .flat_map(|lengths| lengths.iter())
        .filter(|length| **length == 1)
        .count();

    let GlobalHorizontalAuthoritativePageShape {
        page_starts: authoritative_page_starts,
        page_system_lengths: authoritative_page_system_lengths,
        min_page_slots: authoritative_min_page_slots,
        max_page_slots: authoritative_max_page_slots,
        min_systems_per_page: authoritative_min_systems_per_page,
        max_systems_per_page: authoritative_max_systems_per_page,
        max_system_measures: max_authoritative_system_measures,
        ..
    } = authoritative_shape;
    let seed_exceeds_limits = authoritative_page_starts
        .iter()
        .zip(&authoritative_page_system_lengths)
        .any(|(&start, lengths)| {
            lengths.len() > preference_audit.vertical_max_systems_per_page
                || lengths.iter().any(|&len| len > preference_audit.max_system_measures)
                || global_reflow_system_loads(&demands[start..], lengths)
                    .iter()
                    .any(|&load| load > preference_audit.accepted_system_capacity)
                || measures.physical.is_some_and(|p| !p.page_fits(start, lengths))
        });

    let mut selected_plan = GlobalHorizontalPageSystemPlan {
        starts_new_system: vec![false; slots],
        starts_new_page: vec![false; slots],
    };
    let mut cursor = 0usize;
    let mut recomputed_systems = 0usize;
    let mut recomputed_singletons = 0usize;
    let mut recomputed_max_system_load = 0usize;
    let mut recomputed_max_system_measures = 0usize;
    let mut selected_system_load_evidence = Vec::new();

    for (page_index, system_lengths) in selected.page_system_lengths.iter().enumerate() {
        let page_slots = selected.page_slot_lengths[page_index];
        if page_slots == 0 || system_lengths.is_empty() {
            anyhow::bail!(
                "GlobalHorizontalPageSystemPlan: ausgewaehlte Page/System-Partition enthaelt leere Segmente"
            );
        }
        if page_index > 0 {
            if cursor >= slots {
                anyhow::bail!(
                    "GlobalHorizontalPageSystemPlan: Page-Start liegt ausserhalb der Slotbindung"
                );
            }
            selected_plan.starts_new_page[cursor] = true;
        }

        let page_end = cursor.saturating_add(page_slots);
        if page_end > slots {
            anyhow::bail!(
                "GlobalHorizontalPageSystemPlan: Page-Partition ueberschreitet die Slotbindung"
            );
        }
        anyhow::ensure!(
            measures.physical.is_none_or(|p| p.page_fits(cursor, system_lengths)),
            "GlobalHorizontalPageSystemPlan: certified page limits exceeded"
        );
        let loads =
            global_reflow_system_loads(&demands[cursor..page_end], system_lengths);
        if loads.len() != system_lengths.len() {
            anyhow::bail!(
                "GlobalHorizontalPageSystemPlan: System-Load-Readback driftet von der ausgewaehlten Partition"
            );
        }

        let mut system_cursor = cursor;
        for (system_index, length) in system_lengths.iter().copied().enumerate() {
            if length == 0
                || length > preference_audit.max_system_measures
                || system_cursor.saturating_add(length) > page_end
            {
                anyhow::bail!(
                    "GlobalHorizontalPageSystemPlan: ausgewaehlte Systempartition verletzt den strukturellen Systemlaengenvertrag"
                );
            }
            let load = loads[system_index];
            if load > preference_audit.accepted_system_capacity {
                anyhow::bail!(
                    "GlobalHorizontalPageSystemPlan: ausgewaehlte Systemlast {} ueberschreitet akzeptierte Kapazitaet {}",
                    load,
                    preference_audit.accepted_system_capacity
                );
            }
            if system_index > 0 {
                selected_plan.starts_new_system[system_cursor] = true;
            }
            recomputed_systems = recomputed_systems.saturating_add(1);
            recomputed_singletons =
                recomputed_singletons.saturating_add(usize::from(length == 1));
            recomputed_max_system_load = recomputed_max_system_load.max(load);
            recomputed_max_system_measures = recomputed_max_system_measures.max(length);
            selected_system_load_evidence.push(GlobalHorizontalSystemLoadEvidence {
                start_measure: system_cursor.saturating_add(1),
                end_measure: system_cursor.saturating_add(length),
                load,
            });
            system_cursor = system_cursor.saturating_add(length);
        }
        if system_cursor != page_end {
            anyhow::bail!(
                "GlobalHorizontalPageSystemPlan: Systempartition deckt Page-Slots nicht exakt ab"
            );
        }
        cursor = page_end;
    }
    if cursor != slots
        || recomputed_systems != selected.systems
        || recomputed_singletons != selected.singletons
        || recomputed_max_system_load != selected.max_system_load
        || selected_system_load_evidence.len() != selected.systems
        || selected.max_system_load > preference_audit.accepted_system_capacity
        || selected.max_systems_per_page() > preference_audit.vertical_max_systems_per_page
        || recomputed_max_system_measures > preference_audit.max_system_measures
        || !seed_bound_holds(
            seed_exceeds_limits,
            (selected.systems, selected.singletons),
            (authoritative_systems, authoritative_singletons),
        )
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemPlan: Preference-Auswahl verletzt harte Capacity/Shape-Invarianten"
        );
    }

    let mut audit = GlobalHorizontalPageSystemPlanAudit {
        compact_geometry_planned: preference_audit.compact_geometry_planned,
        slots_compared: slots,
        preferred_pages: preference_audit.preferred_pages,
        selected_pages: selected.pages,
        feasible_page_counts: preference_audit.feasible_page_counts.clone(),
        authoritative_systems,
        selected_systems: selected.systems,
        authoritative_singletons,
        selected_singletons: selected.singletons,
        seed_exceeds_limits,
        authoritative_min_page_slots,
        authoritative_max_page_slots,
        selected_min_page_slots: selected.min_page_slots(),
        selected_max_page_slots: selected.max_page_slots(),
        authoritative_min_systems_per_page,
        authoritative_max_systems_per_page,
        selected_min_systems_per_page: selected.min_systems_per_page(),
        selected_max_systems_per_page: selected.max_systems_per_page(),
        max_authoritative_system_measures,
        max_allowed_system_measures: preference_audit.max_system_measures,
        max_selected_system_measures: recomputed_max_system_measures,
        vertical_max_systems_per_page: preference_audit.vertical_max_systems_per_page,
        accepted_system_capacity: preference_audit.accepted_system_capacity,
        max_selected_system_load: recomputed_max_system_load,
        selected_system_load_evidence,
        selected_measure_demand_evidence: HorizontalMeasureDemandEvidence {
            written: demands.to_vec(),
            terminal_rest_reserve: authoritative_plan.terminal_rest_reserve.map(|reserve|
                global_reflow_measure_demand(&MeasureHorizontalLayoutFacts {
                    note_element_count: reserve.rests,
                    distinct_staff_count: reserve.staves,
                    distinct_voice_count: reserve.voices,
                    ..MeasureHorizontalLayoutFacts::default()
                })),
        },
        selected_measure_clearance_edge_evidence: facts
            .slots
            .iter()
            .map(|slot| slot.following_accidental_clearance_edges)
            .collect(),
        forced_over_capacity_singletons: selected.forced_over_capacity_singletons,
        selected_nonterminal_thin_pages: selected.nonterminal_thin_pages(),
        selected_avoidable_thin_pages: selected.avoidable_thin_pages(),
        ..GlobalHorizontalPageSystemPlanAudit::default()
    };

    for slot_index in 1..slots {
        let old_page = authoritative_plan.slots[slot_index].directives.starts_new_page;
        let new_page = selected_plan.starts_new_page[slot_index];
        if old_page != new_page {
            audit.page_break_changes += 1;
            if new_page {
                audit.added_page_breaks += 1;
            } else {
                audit.removed_page_breaks += 1;
            }
        }
        let old_system = authoritative_plan.slots[slot_index].directives.starts_new_system;
        let new_system = selected_plan.starts_new_system[slot_index];
        if old_system != new_system {
            audit.system_break_changes += 1;
            if new_system {
                audit.added_system_breaks += 1;
            } else {
                audit.removed_system_breaks += 1;
            }
        }
        if new_page && new_system {
            anyhow::bail!(
                "GlobalHorizontalPageSystemPlan: Page- und Systembreak duerfen nicht denselben Slot besitzen"
            );
        }
    }

    if (authoritative_page_starts.len() != preference_audit.preferred_pages
        && authoritative_page_starts.len() != selected.pages)
        || audit.selected_max_systems_per_page > audit.vertical_max_systems_per_page
        || audit.max_selected_system_measures > audit.max_allowed_system_measures
        || audit.max_selected_system_load > audit.accepted_system_capacity
        || audit.forced_over_capacity_singletons != 0
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemPlan: ausgewaehlter Joint-Plan verletzt die Preference-Frontier-Hard-Invarianten"
        );
    }

    Ok((selected_plan, audit))
}


fn validate_global_horizontal_page_system_reflow_cutover(
    authoritative_plan: &HorizontalLayoutPlan,
    reflow_plan: &GlobalHorizontalPageSystemPlan,
    audit: &GlobalHorizontalPageSystemPlanAudit,
) -> anyhow::Result<()> {
    let slots = authoritative_plan.slots.len();
    if slots == 0
        || reflow_plan.starts_new_system.len() != slots
        || reflow_plan.starts_new_page.len() != slots
        || audit.slots_compared != slots
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemReflowCutover: Slotbindung zwischen autoritativem Plan, Candidate und Audit ist unvollstaendig"
        );
    }
    if audit.preferred_pages == 0
        || audit.selected_pages == 0
        || audit.selected_pages > audit.preferred_pages
        || audit.feasible_page_counts.is_empty()
        || !audit.feasible_page_counts.contains(&audit.selected_pages)
        || audit
            .feasible_page_counts
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        || audit
            .feasible_page_counts
            .iter()
            .any(|pages| *pages == 0 || *pages > audit.preferred_pages)
        || !seed_bound_holds(
            audit.seed_exceeds_limits,
            (audit.selected_systems, audit.selected_singletons),
            (audit.authoritative_systems, audit.authoritative_singletons),
        )
        || audit.forced_over_capacity_singletons != 0
        || audit.max_selected_system_measures > audit.max_allowed_system_measures
        || audit.max_selected_system_load > audit.accepted_system_capacity
        || audit.selected_max_systems_per_page > audit.vertical_max_systems_per_page
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemReflowCutover: Candidate verletzt die gebundenen Preference-Frontier-Hard-Invarianten"
        );
    }

    let candidate_pages = 1usize.saturating_add(
        reflow_plan
            .starts_new_page
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, starts)| **starts)
            .count(),
    );
    if candidate_pages != audit.selected_pages {
        anyhow::bail!(
            "GlobalHorizontalPageSystemReflowCutover: Candidate-Seitenzahl {} driftet von ausgewaehlter Preference-Seitenzahl {}",
            candidate_pages,
            audit.selected_pages
        );
    }

    let mut system_break_changes = 0usize;
    let mut page_break_changes = 0usize;
    let mut added_system_breaks = 0usize;
    let mut removed_system_breaks = 0usize;
    let mut added_page_breaks = 0usize;
    let mut removed_page_breaks = 0usize;

    for slot_index in 0..slots {
        let new_page = reflow_plan.starts_new_page[slot_index];
        let new_system = reflow_plan.starts_new_system[slot_index];
        if new_page && new_system {
            anyhow::bail!(
                "GlobalHorizontalPageSystemReflowCutover: Page- und Systembreak duerfen nicht denselben Slot besitzen"
            );
        }
        if slot_index == 0 && (new_page || new_system) {
            anyhow::bail!(
                "GlobalHorizontalPageSystemReflowCutover: erster struktureller Slot darf keinen expliziten Break tragen"
            );
        }

        let old_page = authoritative_plan.slots[slot_index]
            .directives
            .starts_new_page;
        if old_page != new_page {
            page_break_changes += 1;
            if new_page {
                added_page_breaks += 1;
            } else {
                removed_page_breaks += 1;
            }
        }

        let old_system = authoritative_plan.slots[slot_index]
            .directives
            .starts_new_system;
        if old_system != new_system {
            system_break_changes += 1;
            if new_system {
                added_system_breaks += 1;
            } else {
                removed_system_breaks += 1;
            }
        }
    }

    if system_break_changes != audit.system_break_changes
        || page_break_changes != audit.page_break_changes
        || added_system_breaks != audit.added_system_breaks
        || removed_system_breaks != audit.removed_system_breaks
        || added_page_breaks != audit.added_page_breaks
        || removed_page_breaks != audit.removed_page_breaks
    {
        anyhow::bail!(
            "GlobalHorizontalPageSystemReflowCutover: Candidate-Diff stimmt nicht exakt mit der gebundenen Preference-Evidence ueberein"
        );
    }

    Ok(())
}


impl HorizontalLayoutPlan {
    fn with_global_page_system_reflow(
        &self,
        reflow_plan: &GlobalHorizontalPageSystemPlan,
        audit: &GlobalHorizontalPageSystemPlanAudit,
    ) -> anyhow::Result<Self> {
        validate_global_horizontal_page_system_reflow_cutover(self, reflow_plan, audit)?;

        let mut promoted = self.clone();
        for (slot_index, slot) in promoted.slots.iter_mut().enumerate() {
            slot.directives.starts_new_page = reflow_plan.starts_new_page[slot_index];
            slot.directives.starts_new_system = reflow_plan.starts_new_system[slot_index];
            slot.page_owner = Some(HorizontalLayoutDecisionOwner::GlobalPageSystemReflow);
            slot.system_owner = Some(HorizontalLayoutDecisionOwner::GlobalPageSystemReflow);
        }

        if !promoted.provenance_complete() {
            anyhow::bail!(
                "GlobalHorizontalPageSystemReflowCutover: promovierter Plan besitzt unvollstaendige Provenienz"
            );
        }
        Ok(promoted)
    }
}

#[cfg(test)]
mod horizontal_layout_global_page_system_tests {
    use super::{
        best_segment_partition,
        FINAL_SELECTED_PLAN_DEMAND_MESSAGE_PREFIX,
    };

    #[test]
    fn final_selected_plan_demand_message_leaves_console_owner_prefix_to_console_progress() {
        assert_eq!(
            FINAL_SELECTED_PLAN_DEMAND_MESSAGE_PREFIX,
            "HorizontalLayoutFinalSelectedPlanDemandBinding:"
        );
        assert!(!FINAL_SELECTED_PLAN_DEMAND_MESSAGE_PREFIX.starts_with("ETUSCHLOPF:"));
    }

    #[test]
    fn a_seed_bounds_the_selection_only_inside_the_accepted_limits() {
        // Fewer systems outrank fewer single measures, as in the selector.
        assert!(super::seed_bound_holds(false, (2, 1), (3, 0)));
        assert!(super::seed_bound_holds(false, (3, 1), (3, 1)));
        assert!(!super::seed_bound_holds(false, (3, 1), (2, 0)));
        assert!(!super::seed_bound_holds(false, (3, 1), (3, 0)));
        assert!(super::seed_bound_holds(true, (3, 1), (2, 0)));
        // Five measures with room for two each need a third, shorter system.
        let tight = best_segment_partition(&[140; 5], 360, 3, |_, _| true).expect("partition");
        assert_eq!((tight.systems, tight.singletons), (3, 1));
    }

    #[test]
    fn system_length_limits_hold_when_capacity_allows_more() {
        for (demand, limit, expected) in [(150, 2, vec![2, 2, 2]), (100, 3, vec![3, 3])] {
            let selected = best_segment_partition(&[demand; 6], 504, limit, |_, _| true)
                .expect("bounded joint page/system partition");
            assert_eq!(selected.system_lengths, expected, "limit {limit}");
            assert_eq!(selected.singletons, 0, "limit {limit}");
        }
    }

}
#[cfg(test)]
mod measured_page_tests {
    use super::*;
    fn page_source(first: usize, next: usize) -> String {
        format!(r#"<score-partwise version="4.0"><defaults>
<page-layout><page-width>500</page-width><page-height>600</page-height>
<page-margins type="both"><left-margin>0</left-margin><right-margin>0</right-margin>
<top-margin>0</top-margin><bottom-margin>0</bottom-margin></page-margins></page-layout>
<system-layout><top-system-distance>0</top-system-distance></system-layout>
<staff-layout number="2"><staff-distance>80</staff-distance></staff-layout></defaults>
<part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
<part id="P1"><measure number="{first}"><attributes><divisions>2</divisions></attributes>
<note><pitch><step>C</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff></note>
<note><pitch><step>G</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><staff>1</staff></note></measure>
<measure number="{next}"><note><pitch><step>C</step><octave>4</octave></pitch><duration>2</duration><voice>1</voice><type>quarter</type><staff>1</staff></note></measure></part></score-partwise>"#)
    }

    // Synthetic input from the geometry owner. The outer XML sets only
    // the legacy envelope. The bound profile supplies the inner rectangle.
    fn example(xml: &str, w: u64, h: u64, middle: u64) -> ProvenLayout<'_> {
        let first = 875 + 625 + 875;
        let second = 875 + 6000 + 875;
        ProvenLayout {
            xml,
            profile: "probe",
            usable_width: w,
            usable_height: h,
            system_gap: 2000,
            opening: vec![Some(2000); 2],
            intervals: std::collections::BTreeMap::from([
                ((0, 1), (first, 17000)),
                ((1, 2), (second, 4000 + middle)),
                ((0, 2), (first + second, 17000)),
            ]),
        }
    }

    fn selected(xml: &str, p: &ProvenLayout<'_>) -> anyhow::Result<(usize, usize)> {
        let seed = HorizontalLayoutSeedPlan {
            slots: (0..2)
                .map(|i| HorizontalLayoutSeedSlot {
                    starts_new_system: false,
                    starts_new_page: i == 1,
                })
                .collect(),
            ..HorizontalLayoutSeedPlan::default()
        };
        let base = HorizontalLayoutPlanBuilder::from_seed_for_final_notation(&seed, xml)?.close()?;
        let measures = LayoutMeasures::capture(xml, "probe", Some(p))?;
        let (_, reflow) = measured_system_reflow(measures, &base)?;
        let pref = evaluate_global_horizontal_page_count_preference(xml, &base, &reflow)?;
        let (joint, audit) = build_global_horizontal_page_system_plan(xml, &base, &pref)?;
        let plan = base.with_global_page_system_reflow(&joint, &audit)?;
        let (again, check) = build_global_horizontal_page_system_plan(xml, &plan, &pref)?;
        let readback = plan.with_global_page_system_reflow(&again, &check)?;
        assert_eq!(plan.compare_decisions(&readback)?.changed_slots, 0);
        assert!(build_global_horizontal_page_system_plan("<other/>", &plan, &pref).is_err());
        let shape = authoritative_page_shape(&plan)?;
        assert_eq!(shape.page_system_lengths.iter().flatten().sum::<usize>(), 2);
        assert_eq!(audit.forced_over_capacity_singletons, 0);
        Ok((audit.selected_systems, audit.selected_pages))
    }

    #[test]
    fn exact_width_height_and_page_readback() {
        for (w, h, d, want) in [
            (12125, 31250, 9000, (1, 1)),
            (12124, 31250, 8250, (2, 1)),
            (12124, 31250, 9000, (2, 2)),
            (12124, 31999, 9000, (2, 2)),
            (12124, 32000, 9000, (2, 1)),
        ] {
            let xml = page_source(1, 2);
            let got = selected(&xml, &example(&xml, w, h, d)).unwrap();
            assert_eq!(got, want);
            // The input contract requires consecutive one-based slot numbers.
            // Move the interval within the geometric table independently of XML labels.
            let mut proof = example(&xml, w, h, d);
            let allowed = proof.allows(0, 2);
            proof.opening.insert(0, None);
            proof.intervals = proof.intervals.into_iter().map(|((a,b),v)| ((a+1,b+1),v)).collect();
            assert_eq!(proof.allows(1, 3), allowed);
        }
    }

    #[test]
    fn unknown_or_stale_does_not_veto() {
        let xml = page_source(1, 2);
        let mut p = example(&xml, 12124, 31250, 9000);
        p.intervals.remove(&(0, 2));
        assert_eq!(selected(&xml, &p).unwrap(), (1, 1));
        let mut p = example(&xml, 12124, 31250, 9000);
        p.profile = "other";
        assert_eq!(selected(&xml, &p).unwrap(), (1, 1));
        p.profile = "probe";
        p.xml = "<score/>";
        assert_eq!(selected(&xml, &p).unwrap(), (1, 1));
    }

    #[test]
    fn certified_overflow_and_non_monotone_end() {
        let xml = page_source(1, 2);
        let mut p = example(&xml, 12124, 31250, 9000);
        p.intervals.insert((0, 1), (10125, 17000));
        assert!(selected(&xml, &p).unwrap_err().to_string().contains("No admissible horizontal partition"));
        // A terminal symbol goes away when the interval grows.
        p.intervals.insert((0, 2), (10124, 17000));
        assert_eq!(
            best_segment_partition(&[1, 1], 2, 2, |s, l| p.allows(s, s + l))
                .unwrap()
                .system_lengths,
            vec![2]
        );
        assert_eq!(selected(&xml, &p).unwrap(), (1, 1));
        p.opening[0] = None;
        assert!(p.allows(0, 1));
    }

    #[test]
    fn tall_winner_does_not_hide_shorter_alternative() {
        let xml = page_source(1, 2);
        let mut p = example(&xml, 12124, 32000, 9000);
        p.intervals.insert((0, 2), (10124, 12000));
        p.intervals.insert((1, 3), (10124, 18000));
        p.intervals.insert((2, 3), (4000, 13000));
        p.opening.push(Some(2000));
        let candidate = page_count_preference_candidate((&[1, 1, 1], Some(&p)), 1, 2, 2, 2, 2)
            .unwrap()
            .unwrap();
        assert_eq!(candidate.page_system_lengths, vec![vec![2, 1]]);
    }

    #[test]
    fn displaced_slot_does_not_inherit_measurements() {
        let shifted = page_source(23, 24);
        assert!(LayoutMeasures::capture(&shifted, "probe", None).is_err());
    }

    #[test]
    fn duplicate_label_is_rejected_before_measure_table() {
        let duplicate = page_source(1, 1);
        let error = LayoutMeasures::capture(&duplicate, "probe", None).unwrap_err();
        assert!(error.to_string().contains("Measure-Nummer"));
    }

    #[test]
    fn unmeasured_entry_preserves_existing_plan() {
        let xml = page_source(1, 2);
        let seed = HorizontalLayoutSeedPlan {
            slots: (0..2).map(|i| HorizontalLayoutSeedSlot {
                starts_new_system: false, starts_new_page: i==1,
            }).collect(), ..HorizontalLayoutSeedPlan::default()
        };
        let (_, audit) = build_final_notation_plan(
            &xml, &seed, FinalNotationPlanEvidenceProjection::RunLocalProbeSilent,
        ).unwrap();
        assert_eq!((audit.selected_systems, audit.selected_pages), (1, 1));
    }
}
