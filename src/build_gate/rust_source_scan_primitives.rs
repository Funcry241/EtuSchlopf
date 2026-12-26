// Path-stable negative-check contract for the scanner primitive.
// Productive implementation ownership lives in tools/RUST_KODEX_GATE_CORE.
#[path = "../../tools/RUST_KODEX_GATE_CORE/src/rust_source_scan_primitives.rs"]
mod implementation;
#[path = "../../tools/RUST_KODEX_GATE_CORE/src/rust_source_fact_primitives.rs"]
mod source_facts;

// The implementation owner is byte-pinned by SourceIntegrityKodex. Re-export its
// complete pinned public base surface as one import so narrow compile units do not
// manufacture per-symbol unused-import warnings for owner capabilities they do not consume.
pub use implementation::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a64_known_vectors_and_incremental_update_match() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
        let partial = fnv1a64_update(FNV1A64_OFFSET_BASIS, b"foo");
        assert_eq!(fnv1a64_update(partial, b"bar"), fnv1a64(b"foobar"));
    }





}
