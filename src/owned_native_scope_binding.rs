//! Freeze the original seed scope carried by the rhythm continuation. This
//! readback neither changes the adopted notation nor supplies a height proof.

use super::{ExactTransformationReceipt, OwnedRhythmicContinuation};
use crate::arrangement::rhythmic_courses::native_rest_scope::{
    FrozenNativeScope, same_native_score_inputs,
};
use std::collections::BTreeMap;
use std::sync::Arc;

impl OwnedRhythmicContinuation {
    pub(super) fn frozen_native_scope(&self) -> Option<FrozenNativeScope> {
        if !self.initial_custody.frozen_native_scope_available {
            return None;
        }
        let mut spans = BTreeMap::new();
        for occurrence in &self.occurrences {
            if occurrence.creation != occurrence.origin.root
                || spans.insert(occurrence.creation, occurrence.bytes.clone()).is_some()
            {
                return None;
            }
        }
        for encoded in &self.encoded {
            let mut notes = encoded.note_ranges();
            let note = notes.next()?;
            let occurrence = &encoded.received;
            if occurrence.creation != occurrence.origin.root
                || notes.next().is_some()
                || encoded.complete_ranges().count() != 1
                || spans.insert(occurrence.creation, note.clone()).is_some()
            {
                return None;
            }
        }
        if !spans.keys().eq(self.initial_custody.roots.keys()) {
            return None;
        }
        FrozenNativeScope::new(spans.into_values().collect())
    }

    pub(super) fn require_unchanged_native_scope(&mut self, before: &str, after: &str) {
        if self.initial_custody.frozen_native_scope_available
            && !same_native_score_inputs(before, after)
        {
            Arc::make_mut(&mut self.initial_custody).lose_frozen_native_scope();
        }
    }

    pub(super) fn require_exact_native_scope(
        &self,
        next: &mut Self,
        receipt: &ExactTransformationReceipt,
        after: &str,
    ) {
        if !next.initial_custody.frozen_native_scope_available {
            return;
        }
        let edits = crate::master_state_identity::ssc_exact_edit_spans(receipt)
            .into_iter()
            .map(|(start, end, value)| (start..end, value))
            .collect::<Vec<_>>();
        let before = self.snapshot.as_ref();
        let scope = FrozenNativeScope::new(self.current_complete_ranges().collect());
        if scope.and_then(|scope| scope.carry_operations(before, after, &edits)).is_none() {
            Arc::make_mut(&mut next.initial_custody).lose_frozen_native_scope();
        }
    }
}
