// The frozen E007 contract names this parameter. No preview can exist.
pub(super) fn placement(
    _source: &str,
    preview: &mut crate::pipeline::PhraseSvgPreview,
) -> Option<Vec<(usize, &'static str)>> {
    match preview.disabled {}
}
