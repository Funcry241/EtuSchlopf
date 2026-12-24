use super::*;
use std::sync::OnceLock;
type Font = BTreeMap<u32, (f64, Vec<Command>)>;
fn decode() -> Option<Font> {
    let mut map = Font::new();
    for line in include_str!("satz_z2_zeichen.txt").lines() {
        let mut it = line.split_ascii_whitespace();
        let id = it.next()?.parse().ok()?;
        let width: f64 = it.next()?.parse().ok()?;
        let mut v = vec![];
        while let Some(op) = it.next() {
            let mut pt = || -> Option<Point> {
                let x: f64 = it.next()?.parse().ok()?;
                let y: f64 = it.next()?.parse().ok()?;
                (x.is_finite() && y.is_finite()).then_some(Point { x, y })
            };
            v.push(match op {
                "M" => Command::Move(pt()?),
                "L" => Command::Line(pt()?),
                "C" => Command::Cubic(pt()?, pt()?, pt()?),
                "Z" => Command::Close,
                _ => return None,
            });
        }
        if !width.is_finite() || width < 0. || map.insert(id, (width, v)).is_some() {
            return None;
        }
    }
    Some(map)
}
static FONT: OnceLock<Option<Font>> = OnceLock::new();

pub(super) fn regular_char(c: char) -> bool {
    c < '\u{e000}' && FONT.get_or_init(decode).as_ref()
        .and_then(|f| f.get(&(c as u32)))
        .is_some_and(|(_, paths)| c == ' ' || !paths.is_empty())
}

pub(super) fn put(m: &mut Draft, code: u32, x: f64, y: f64, k: f64) -> Outcome<f64> {
    let (w, cs) = FONT
        .get_or_init(decode)
        .as_ref()
        .and_then(|f| f.get(&code))
        .ok_or_else(|| bad(m.event, "fehlende Glyphe"))?;
    if cs.is_empty() && code % 65536 != 32 {
        return Err(bad(m.event, "leere Glyphe"));
    }
    let tr = |p: &Point| Point {
        x: x + k * p.x,
        y: y + k * p.y,
    };
    let commands = cs
        .iter()
        .map(|c| match c {
            Command::Move(p) => Command::Move(tr(p)),
            Command::Line(p) => Command::Line(tr(p)),
            Command::Cubic(a, b, c) => Command::Cubic(tr(a), tr(b), tr(c)),
            Command::Close => Command::Close,
        })
        .collect();
    if !cs.is_empty() {
        m.uses.push(GlyphUse {
            event: m.event,
            path: m.ink.len(),
            clef: None,
            face: match code {
                0..=0xdfff => Face::Regular,
                0xe000..=0xffff => Face::Music,
                65536..=131071 => Face::Italic,
                _ => Face::Bold,
            },
            code,
            origin: Point { x, y },
            scale: k,
        });
        m.ink.push(Path {
            owners: vec![m.event],
            link: None,
            commands,
            rgb: [0; 3],
            fill: true,
            stroke_sp: None,
        });
    }
    Ok(k * w)
}
pub(super) fn line(m: &mut Draft, a: Point, b: Point, width: f64, link: Option<Id>) {
    m.ink.push(Path {
        owners: vec![m.event],
        link,
        commands: vec![Command::Move(a), Command::Line(b)],
        rgb: [0; 3],
        fill: false,
        stroke_sp: Some(width),
    });
}
// Bernstein convex hull, expanded by the stroke radius. Lines have butt or round caps.
pub(super) fn extent(m: &mut Draft) {
    let mut b = Bounds {
        left: f64::INFINITY,
        right: f64::NEG_INFINITY,
        top: f64::INFINITY,
        bottom: f64::NEG_INFINITY,
    };
    for path in &m.ink {
        let r = path.stroke_sp.unwrap_or_default() * 0.5;
        let mut add = |p: &Point| {
            b.left = b.left.min(p.x - r);
            b.right = b.right.max(p.x + r);
            b.top = b.top.min(p.y - r);
            b.bottom = b.bottom.max(p.y + r)
        };
        for c in &path.commands {
            match c {
                Command::Move(p) | Command::Line(p) => add(p),
                Command::Cubic(x, y, z) => {
                    add(x);
                    add(y);
                    add(z)
                }
                Command::Close => (),
            }
        }
    }
    if !m.ink.is_empty() {
        m.bounds = b
    }
}
pub(super) fn word(m: &mut Draft, s: &str, italic: bool, projected: bool) -> Outcome<()> {
    if s.trim().is_empty() {
        return Err(bad(m.event, "leerer Text"));
    }
    let mut x = 0.0_f64;
    for c in s.chars() {
        if c >= '\u{e000}' {
            return Err(bad(m.event, "Textcode"));
        }
        let before = m.ink.len();
        let code = c as u32 + if italic { 65536 } else { 0 };
        // Keep a word's natural advances, adding only the missing internal
        // clearance between adjacent printed outlines.
        if projected && italic && before > 0 {
            let mut probe = empty(m.event);
            put(&mut probe, code, 0., 0.6, 1.)?;
            extent(&mut probe);
            extent(m);
            if !probe.ink.is_empty() {
                x = x.max(m.bounds.right + 0.151 - probe.bounds.left);
            }
        }
        x += put(m, code, x, 0.6, 1.)?;
        // A filled outline has no segment between two identical consecutive
        // line endpoints. Emit the canonical contour before measurement.
        for path in &mut m.ink[before..] {
            if path.fill && path.stroke_sp.is_none() {
                path.commands
                    .dedup_by(|a, b| matches!((a,b),(Command::Line(x),Command::Line(y)) if x==y));
            }
        }
    }
    Ok(())
}
pub(super) fn meter(m: &mut Draft, s: &str, gap: f64) -> Outcome<()> {
    // Z1 authenticates the printed form separately from metric time.
    // This is a single music glyph on the middle staff line.
    if s == "common" {
        let code = 0xe08a;
        let mut glyph = empty(m.event);
        put(&mut glyph, code, 0., 0., 1.)?;
        extent(&mut glyph);
        let x = -glyph.bounds.left.midpoint(glyph.bounds.right);
        put(m, code, x, 0., 1.)?;
        return Ok(());
    }
    let (a, b) = s.split_once('/').ok_or_else(|| bad(m.event, "Takt"))?;
    if gap >= 4. {
        return Err(bad(m.event, "kein Platz für Taktziffern"));
    }
    let mut rows = vec![];
    let mut height = 0.0_f64;
    for digits in [a, b] {
        if digits.len() > 10
            || !digits.bytes().all(|c| c.is_ascii_digit())
            || digits.parse::<u32>().unwrap_or_default() == 0
        {
            return Err(bad(m.event, "Ziffer"));
        }
        let mut row = vec![];
        let mut top = f64::INFINITY;
        let mut bottom = f64::NEG_INFINITY;
        for c in digits.bytes() {
            let code = 0xe080 + u32::from(c - b'0');
            let mut g = empty(m.event);
            put(&mut g, code, 0., 0., 1.)?;
            extent(&mut g);
            top = top.min(g.bounds.top);
            bottom = bottom.max(g.bounds.bottom);
            row.push((code, g.bounds));
        }
        height = height.max(bottom - top);
        rows.push((top, bottom, row));
    }
    let scale = ((4. - gap) / (2. * height)).min(1.);
    for (i, (top, bottom, row)) in rows.into_iter().enumerate() {
        let y = if i == 0 {
            -gap * 0.5 - bottom * scale
        } else {
            gap * 0.5 - top * scale
        };
        let width = row
            .iter()
            .map(|(_, b)| (b.right - b.left) * scale)
            .sum::<f64>()
            + (row.len() - 1) as f64 * gap;
        let mut x = -width * 0.5;
        for (code, b) in row {
            put(m, code, x - b.left * scale, y, scale)?;
            x += (b.right - b.left) * scale + gap;
        }
    }
    Ok(())
}
pub(super) fn signature(m: &mut Draft, old: i8, new: i8, bass: bool) -> Outcome<()> {
    let mut x = 0.;
    for (n, cancel) in [(old, true), (new, false)] {
        let steps = if n > 0 {
            [-2., -0.5, -2.5, -1., 0.5, -1.5, 0.]
        } else {
            [0., -1.5, 0.5, -1., 1., -0.5, 1.5]
        };
        for (i, y) in steps.iter().take(usize::from(n.unsigned_abs())).enumerate() {
            if cancel && n.signum() == new.signum() && i < usize::from(new.unsigned_abs()) {
                continue;
            }
            let code = if cancel {
                0xe261
            } else if n > 0 {
                0xe262
            } else {
                0xe260
            };
            x += put(m, code, x, y + if bass { 1. } else { 0. }, 1.)? + 0.12;
        }
    }
    Ok(())
}

/// Provenance of a filled contour, relative to its own event. The catalog code
/// is Unicode for regular text and music, Unicode + 65536 for italic or + 131072 for bold text.
#[derive(Clone, Debug, PartialEq)]
pub struct GlyphUse {
    pub event: Id,
    pub path: usize,
    pub clef: Option<Id>,
    pub face: Face,
    pub code: u32,
    pub origin: Point,
    pub scale: f64,
}
pub(super) fn tempo(m: &mut Draft, value: &str) -> Outcome<()> {
    let (unit, per) = value
        .split_once('=')
        .ok_or_else(|| bad(m.event, "Metronomformat"))?;
    let dotted = unit.ends_with('.');
    let code = match unit.strip_suffix('.').unwrap_or(unit) {
        "whole" => 0xeca2,
        "half" => 0xeca3,
        "quarter" => 0xeca5,
        "eighth" => 0xeca7,
        _ => return Err(bad(m.event, "Metronomeinheit")),
    };
    let rate = per.strip_prefix("ca. ").unwrap_or(per);
    if rate
        .parse::<f64>()
        .ok()
        .is_none_or(|f| !f.is_finite() || f <= 0.)
        || !rate.bytes().all(|c| c.is_ascii_digit() || c == b'.')
    {
        return Err(bad(m.event, "Tempo"));
    }
    m.offset.y = -6.5;
    let mut x = put(m, code, 0., 0.55, 0.82)?;
    if dotted {
        x += put(m, 0xecb7, x + 0.18, 0.55, 0.82)? + 0.18;
    }
    for c in format!(" = {per}").chars() {
        x += put(m, c as u32, x, 0.55, 1.)?;
    }
    Ok(())
}
