//! Named governance revision: exact original Render note journal successors.
//! No runtime writer, ranking, receipt issuance or admission from mutable hashes.
const IDENTITY_PATH: &str = "src/master_state_identity.rs";
const LAYOUT_PATH: &str = "src/pipeline_shards/notation_endpoint_layout_core.rs";
const ITEMS: &[(&str, &str, &str, &str)] = &[
    (IDENTITY_PATH, "struct", "BlockTransformationReceipt", "ca4d8c5e737d553d0feee7e9bdc622bf511dda431e4635cdbaf79e98c55624a2"),
    (IDENTITY_PATH, "impl", "BlockTransformationReceipt", "4eddf0b3a4d22f5819175adba763763393f47653201008b116fe83b18d1a412e"),
];
const FILES: &[(&str, &str)] = &[
    (LAYOUT_PATH, "70908b8d0055fb1bad97c42c638f8f956b5641488a1b45dc0c407521013ab4f2"),
    // Bound clef journal.
    (LAYOUT_PATH, "2a84896d1203875f6095ba758acc5b5d3cc586b5433c4af96c0e853684d768ac"),
    // Retired orientation-rest elision.
    (LAYOUT_PATH, "495ff638e874dfeb48f62d39033238b94c1c089b9486c589159961e2df86b440"),
    // Independently written same-key releases.
    (LAYOUT_PATH, "71b768cf702ec61d0156524127f3acb8b3ed18d7145af956c8e0284432b9df1a"),
    // Explicitly opposed voices on the same notehead.
    (LAYOUT_PATH, "210e9259adb72ef8b934917fc43d7482837e9d0559259cd8d672092c8970e46d"),
    // Permanently empty page selector removed.
    (LAYOUT_PATH, "a84c729863e9503a096d54d6730e743ffdca846b6824d9ec88625eea82abb917"),
    (
        "src/pipeline_shards/human_pdf_pianistic_cross_staff_ledger_tail.rs",
        "f18a62e8df8a8f40e9adb7562450283168458d229325248147e18843973f5701",
    ),
    (
        "tests/support/render_authority/row57_local_clef_scope_through_trial.rs",
        "927eace0ed6d1b34de135341af025d1e731f212626cb37eaa0c89770aaed5546",
    ),
];

pub(super) fn accepts_item(path: &str, kind: &str, name: &str, bytes: &[u8]) -> bool {
    let digest = crate::sha256::hex(bytes);
    ITEMS.contains(&(path, kind, name, digest.as_str()))
}

pub(super) fn accepts_file(path: &str, bytes: &[u8]) -> bool {
    let digest = crate::sha256::hex(bytes);
    FILES.contains(&(path, digest.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYOUT: &[u8] = include_bytes!("../pipeline_shards/notation_endpoint_layout_core.rs");

    #[test]
    fn installed_layout_owner_is_bound_to_its_path_and_exact_bytes() {
        assert!(accepts_file(LAYOUT_PATH, LAYOUT));
        assert!(!accepts_file("src/arrangement.rs", LAYOUT));
        assert!(!accepts_file(LAYOUT_PATH, &LAYOUT[1..]));
        assert!(!accepts_file(LAYOUT_PATH, &[LAYOUT, b"\n"].concat()));
        let mut altered = LAYOUT.to_vec();
        altered[0] ^= 1;
        assert!(!accepts_file(LAYOUT_PATH, &altered));
    }

    #[test]
    fn foreign_items_stay_rejected() {
        assert!(!accepts_item(IDENTITY_PATH, "struct", "BlockTransformationReceipt", b""));
        assert!(!accepts_item(IDENTITY_PATH, "impl", "OtherReceipt", b"foreign"));
    }
}
