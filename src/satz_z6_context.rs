//! Narrow independent profiles. All reference fields must come from the upstream witness.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyOrigin {
    pub system: usize,
    pub staff: u8,
    pub key: Id,
    pub clef: Id,
    pub repeat: bool,
}
pub struct KeyWitness {
    pub origin: KeyOrigin,
    pub bass: bool,
    pub previous: i8,
    pub current: i8,
    pub mid: f64,
}
/// Ordered tuples (SMuFL code, absolute y). C=0, D=1, ... B=6.
pub fn signature(w: &KeyWitness, observed: KeyOrigin, signs: &[(u32, f64)]) -> Outcome<()> {
    if observed != w.origin
        || observed.staff == 0
        || !w.mid.is_finite()
        || w.previous.unsigned_abs() > 7
        || w.current.unsigned_abs() > 7
    {
        return Err(Stop::Invalid("Key origin".into()));
    }
    let mut expected = vec![];
    for (n, cancel) in [(w.previous, true), (w.current, false)] {
        if cancel && observed.repeat {
            continue;
        }
        // Diatonic locations relative to B4 (treble) or D3 (bass).
        let positions = if n > 0 {
            [10, 7, 11, 8, 5, 9, 6]
        } else {
            [6, 9, 5, 8, 4, 7, 3]
        };
        for (j, step) in positions
            .into_iter()
            .take(usize::from(n.unsigned_abs()))
            .enumerate()
        {
            if cancel
                && n.signum() == w.current.signum()
                && j < usize::from(w.current.unsigned_abs())
            {
                continue;
            }
            let code = if cancel {
                0xe261
            } else if n > 0 {
                0xe262
            } else {
                0xe260
            };
            let rel = if w.bass { step - 7 - 1 } else { step - 6 };
            expected.push((code, w.mid - 0.5 * f64::from(rel)));
        }
    }
    if expected.len() != signs.len()
        || !expected
            .iter()
            .zip(signs)
            .all(|((c, y), (d, z))| c == d && (y - z).abs() < 1e-7)
    {
        return Err(Stop::Invalid(format!("Key {observed:?}")));
    }
    Ok(())
}
/// One written pitch, octave and staff. Order resolved upstream. Ties inherit
/// sound without establishing a new accidental for subsequent fresh attacks.
pub struct Accidental {
    pub bar: Id,
    pub alteration: i8,
    pub continuation: bool,
    pub printed: Option<u32>,
}
pub fn accidental(key: i8, events: &[Accidental]) -> Outcome<()> {
    let mut last = None;
    let mut state = key;
    let mut previous = None;
    for v in events {
        if last != Some(v.bar) {
            state = key;
            last = Some(v.bar);
        }
        if v.continuation && previous != Some(v.alteration) {
            return Err(Stop::Invalid("unbound continuation".into()));
        }
        let code = match v.alteration {
            -2 => 0xe264,
            -1 => 0xe260,
            0 => 0xe261,
            1 => 0xe262,
            2 => 0xe263,
            _ => return Err(Stop::Unresolved("alter".into())),
        };
        let want = (!v.continuation && state != v.alteration).then_some(code);
        if want != v.printed {
            return Err(Stop::Unresolved(format!("accidental bar {}", v.bar)));
        }
        if !v.continuation {
            state = v.alteration;
        }
        previous = Some(v.alteration);
    }
    Ok(())
}
/// Only the unambiguous single-dot case. No inference from shape.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dot {
    Duration,
    Staccato,
}
pub fn dot(expected: Dot, reported: Dot, head: Bounds, mark: Bounds) -> Outcome<()> {
    if head.left < head.right
        && head.top < head.bottom
        && mark.left < mark.right
        && mark.top < mark.bottom
        && expected == reported
        && match expected {
            Dot::Duration => {
                mark.left > head.right && mark.bottom >= head.top && mark.top <= head.bottom
            }
            Dot::Staccato => {
                (mark.bottom < head.top || mark.top > head.bottom)
                    && mark.left < head.right
                    && mark.right > head.left
            }
        }
    {
        Ok(())
    } else {
        Err(Stop::Unresolved("Punktlage".into()))
    }
}
/// SMuFL G and F clefs have their origin on the named staff line.
pub fn clef(name: &str, mid: f64, code: u32, y: f64) -> Outcome<()> {
    let reference = match name {
        "G2" => (0xe050, mid + 1.),
        "F4" => (0xe062, mid - 1.),
        _ => return Err(Stop::Unresolved("Schlüssel".into())),
    };
    if reference == (code, y) && y.is_finite() {
        Ok(())
    } else {
        Err(Stop::Invalid("Schlüssellage".into()))
    }
}
/// Independently supplied text path addresses. Check uniqueness before adapting the
/// extended ownership table into any downstream audit.
pub struct Label<'a> {
    pub id: Id,
    pub system: usize,
    pub page: usize,
    pub text: &'a str,
    pub paths: &'a [usize],
}
pub fn labels(p: &Plan, s: &Scene, rows: &[Label<'_>]) -> Outcome<()> {
    let mut ids = Set::new();
    let mut claims = Set::new();
    for r in rows {
        if !ids.insert(r.id)
            || r.text.trim().is_empty()
            || r.paths.is_empty()
            || p.events.iter().any(|e| e.id == r.id)
            || s.layout
                .systems
                .get(r.system)
                .is_none_or(|u| u.page != r.page)
        {
            return Err(Stop::Invalid("Beschriftung".into()));
        }
        for &j in r.paths {
            if !claims.insert((r.page, j))
                || s.pages
                    .get(r.page)
                    .and_then(|pg| pg.paths.get(j))
                    .is_none_or(|q| q.owners != [r.id] || q.link.is_some() || !q.fill)
            {
                return Err(Stop::Invalid("Textpfad".into()));
            }
        }
    }
    for (n, page) in s.pages.iter().enumerate() {
        for (j, q) in page.paths.iter().enumerate() {
            if q.owners.iter().any(|id| ids.contains(id)) && !claims.contains(&(n, j)) {
                return Err(Stop::Invalid("zusätzlicher Textpfad".into()));
            }
        }
    }
    Ok(())
}
