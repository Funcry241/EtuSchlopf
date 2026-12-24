//! Synthetische Schnittstellenbeispiele, keine Produktdaten und keine Freigabebelege.
//! Die nachfolgenden Geometrien sind bewusst einfache Messkörper ohne Notenschrift.
use crate::vertrag::*;

pub fn style() -> Style {
    Style {
        paper_mm: [210., 297.],
        sp_mm: 1.75,
        margins_sp: [8., 10., 8., 10.],
        gap_sp: 0.5,
        staff_gap_sp: 10.,
        system_gap_sp: 9.,
    }
}

const XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<score-partwise version="4.0">
<part-list><score-part id="P1"><part-name>Klavier</part-name></score-part></part-list>
<part id="P1">
<measure number="{first}">
<attributes><divisions>2</divisions><key><fifths>0</fifths></key><time><beats>2</beats><beat-type>4</beat-type></time><staves>2</staves><clef number="1"><sign>G</sign><line>2</line></clef><clef number="2"><sign>F</sign><line>4</line></clef></attributes>
<note><pitch><step>C</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><stem>down</stem><staff>1</staff><beam number="1">begin</beam></note>
<note><pitch><step>D</step><octave>5</octave></pitch><duration>1</duration><voice>1</voice><type>eighth</type><stem>down</stem><staff>1</staff><beam number="1">end</beam></note>
<note><pitch><step>E</step><octave>5</octave></pitch><duration>2</duration><tie type="start"/><voice>1</voice><type>quarter</type><staff>1</staff><notations><tied type="start"/></notations></note>
<backup><duration>4</duration></backup>
<note><rest/><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
<note><pitch><step>E</step><octave>3</octave></pitch><duration>2</duration><voice>2</voice><type>quarter</type><staff>2</staff></note>
</measure>
<measure number="{next}">
<note><pitch><step>E</step><octave>5</octave></pitch><duration>2</duration><tie type="stop"/><voice>1</voice><type>quarter</type><staff>1</staff><notations><tied type="stop"/></notations></note>
<note><pitch><step>F</step><octave>5</octave></pitch><duration>2</duration><voice>1</voice><type>quarter</type><staff>1</staff></note>
<backup><duration>4</duration></backup>
<note><rest measure="yes"/><duration>4</duration><voice>2</voice><type>half</type><staff>2</staff></note>
</measure></part></score-partwise>"#;

fn t(half_quarters: i64) -> Time {
    Time::new(half_quarters, 2).expect("positive denominator")
}
pub fn input() -> Input {
    shifted_input(0)
}

pub fn shifted_input(offset: u16) -> Input {
    let first = u32::from(offset) + 1;
    let xml = XML
        .replace("{first}", &first.to_string())
        .replace("{next}", &(first + 1).to_string());
    let source = [
        (101, 0, 1, 72),
        (102, 1, 2, 74),
        (103, 2, 6, 76),
        (104, 2, 4, 52),
        (105, 6, 8, 77),
    ]
    .map(|(id, start, end, midi)| Source {
        id,
        onset: t(start),
        end: t(end),
        midi,
        inactive: None,
    })
    .to_vec();
    let bindings = [
        (101, vec![0]),
        (102, vec![1]),
        (103, vec![2, 5]),
        (104, vec![4]),
        (105, vec![6]),
    ]
    .map(|(source, notes)| Binding {
        source,
        master_notes: notes.clone(),
        print_notes: notes,
    })
    .to_vec();
    Input {
        master_xml: xml.clone(),
        print_xml: xml,
        source,
        bindings,
        warnings: vec![],
    }
}

#[test]
fn labels_do_not_determine_time_or_source_membership() -> Outcome<()> {
    let a = crate::z1::plan(&input())?;
    for offset in [1, 347, u16::MAX] {
        let b = crate::z1::plan(&shifted_input(offset))?;
        assert_eq!(a.source, b.source);
        assert_eq!(a.bindings, b.bindings);
    }
    Ok(())
}
