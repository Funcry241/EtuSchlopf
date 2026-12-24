//! User-authorized exact C3 wiring extension. No runtime writer or selector.
const SUCCESSOR_SHA256: &str = "679392f7a05ece779bbee90fca82114c34184b338a18e138990b1c396b74ba7b";
// Exact source image for retaining the existing custody in the initial Render result.
const RENDER_BEAM_CUSTODY_SHA256: &str = "cafaaa1b2cfecb9d428cd93623ed8627ee3aa2ee37d46bb8072be5b673d15e6d";

pub(super) fn accepts(bytes: &[u8]) -> bool {
    [SUCCESSOR_SHA256, RENDER_BEAM_CUSTODY_SHA256].contains(&crate::sha256::hex(bytes).as_str())
}

#[cfg(test)]
#[test]
fn foreign_stage_bytes_do_not_match() {
    assert!(!accepts(b""));
    assert!(!accepts(b"foreign stage"));
}
