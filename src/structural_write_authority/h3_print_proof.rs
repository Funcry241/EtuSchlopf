#[path = "h3_group_binding.rs"]
mod group_binding;
#[path = "h3_scene_observation.rs"]
mod scene_observation;
use crate::pipeline::notation::{H3PrintDirection, H3PrintGroup};
use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    static LIVE_STEM_SCOPE: RefCell<Option<Option<H3ScorePlan>>> = const { RefCell::new(None) };
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::pipeline) struct H3ScorePlan {
    before: Arc<str>,
    after: Arc<str>,
    groups: Vec<H3PrintGroup>,
}

impl H3ScorePlan {
    // The notation owner has already validated each individual stem edit.
    // Bind all physical anchors exactly once in this score transaction.
    pub(in crate::pipeline) fn bind(
        before: &str,
        after: &str,
        groups: &[H3PrintGroup],
    ) -> Option<Self> {
        let mut anchors = std::collections::BTreeSet::new();
        if groups.is_empty() || before == after {
            return None;
        }
        for group in groups {
            let position = std::num::NonZeroUsize::new(group.measure)?;
            if !matches!(group.staff, 1 | 2)
                || group.pitched_ordinals.is_empty()
                || group.pitched_ordinals.windows(2).any(|pair| pair[0] >= pair[1])
                || !group.pitched_ordinals.iter().all(|&ordinal| anchors.insert((position, ordinal)))
            {
                return None;
            }
        }
        group_binding::verified(before, after, groups)?;
        Some(Self { before: Arc::from(before), after: Arc::from(after), groups: groups.to_vec() })
    }
}

pub(in crate::pipeline) fn capture_h3_score_plan<T>(
    action: impl FnOnce() -> T,
) -> (T, Option<H3ScorePlan>) {
    struct Reset(Option<Option<H3ScorePlan>>);
    impl Drop for Reset {
        fn drop(&mut self) {
            LIVE_STEM_SCOPE.replace(self.0.take());
        }
    }
    let _reset = Reset(LIVE_STEM_SCOPE.replace(Some(None)));
    let result = action();
    (result, LIVE_STEM_SCOPE.replace(None).flatten())
}

pub(super) fn h3_live_scope() -> bool {
    LIVE_STEM_SCOPE.with_borrow(Option::is_some)
}

pub(super) fn certify_h3_render_source(
    before: &str,
    candidate: &str,
    groups: &[H3PrintGroup],
) -> bool {
    let Some(plan) = H3ScorePlan::bind(before, candidate, groups) else { return false };
    LIVE_STEM_SCOPE.with_borrow_mut(|current| {
        let Some(slot) = current else { return false };
        if let Some(previous) = slot {
            return *previous == plan;
        }
        *slot = Some(plan);
        true
    })
}
