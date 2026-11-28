use super::*;

fn svg(xml: &str, gap: i32, displace_marked: bool) -> Option<Vec<String>> {
    let xml = Document::parse(xml).ok()?;
    let tag = xml
        .descendants()
        .filter(|note| note.has_tag_name("note"))
        .find_map(|note| note.attribute("color"));
    let color = tag.unwrap_or("#000000");
    let x = if tag.is_some() && displace_marked {
        81
    } else {
        80
    };
    let xy = 84 + gap;
    let mut page = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg">
        <path class="Rest" fill="{color}" d="M{x},125 L84,125 L84,129 L{x},129 L{x},125"/>
        <path class="Note" d="M{xy},125 L{xy},129 L100,129 L100,125 L{xy},125"/>"#,
    );
    for (start, step) in [(10, 4), (100, 10)] {
        for line in 0..5 {
            let y = start + step * line;
            page.push_str(&format!(
                r##"<polyline class="StaffLines" fill="none" stroke="#000000" stroke-width="1" points="0,{y} 200,{y}"/>"##,
            ));
        }
    }
    page.push_str("</svg>");
    Some(vec![page])
}

#[test]
fn automatic_clearance_reads_the_authenticated_staff_in_the_verified_render() {
    use crate::midi_seed::interior_rest_role::tests::printable_interior_role_fixture;

    let (xml, roles, span) = printable_interior_role_fixture();
    let owned = roles.rest_read_set(&xml).unwrap();
    for (gap, expected) in [(4, false), (6, true)] {
        let results = measure(&xml, &owned, |xml| svg(xml, gap, false)).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].note, span);
        assert_eq!(results[0].passes(), expected);
    }
    assert!(measure(&xml, &owned, |xml| svg(xml, 6, true)).is_none());
}
