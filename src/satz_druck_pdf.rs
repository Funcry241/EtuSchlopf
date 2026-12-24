//! Independent, deliberately narrow reader for the opaque vector job.
//! Follow the current xref, page tree and resources. No recovery scan.
use super::transport::{PRODUCT, Profile};
use crate::{
    vertrag::{Command, Page, Path, Point, Scene},
    z4,
};
use anyhow::{Context, Result, bail, ensure};
use std::io::Read;

fn words(b: &[u8]) -> Result<String> {
    Ok(std::str::from_utf8(b)?
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" "))
}
fn objects(pdf: &[u8], pages: usize) -> Result<Vec<&[u8]>> {
    ensure!(pdf.starts_with(b"%PDF-1.4\n") && pages > 0, "PDF header");
    let end = pdf.trim_ascii_end().strip_suffix(b"%%EOF").context("EOF")?;
    let marker = b"startxref";
    let at = end
        .windows(marker.len())
        .rposition(|w| w == marker)
        .context("xref offset")?;
    let pos = words(&end[at + marker.len()..])?.parse::<usize>()?;
    let index = std::str::from_utf8(end.get(pos..at).context("xref bounds")?)?;
    let (entries, trailer) = index.split_once("trailer").context("trailer")?;
    let mut it = entries.split_ascii_whitespace();
    let count = pages
        .checked_mul(5)
        .and_then(|v| v.checked_add(10))
        .context("size")?;
    ensure!(
        count <= pdf.len() / 16
            && it.next() == Some("xref")
            && it.next() == Some("0")
            && it.next().context("size")?.parse::<usize>()? == count
            && it.by_ref().take(3).eq(["0000000000", "65535", "f"]),
        "xref"
    );
    let t = words(trailer.as_bytes())?;
    let id = t
        .strip_prefix(&format!("<< /Size {count} /Info 1 0 R /Root 3 0 R /ID [ "))
        .and_then(|x| x.strip_suffix(" ] >>"))
        .context("trailer fields")?;
    ensure!(
        id.split(' ').count() == 2
            && id.split(' ').all(|a| a
                .strip_prefix('<')
                .and_then(|b| b.strip_suffix('>'))
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_hexdigit()))),
        "ID"
    );
    let mut offsets = Vec::new();
    for i in 1..count {
        let n = it.next().context("object")?.parse::<usize>()?;
        ensure!(
            it.next() == Some("00000") && it.next() == Some("n") && n < pos,
            "xref entry"
        );
        offsets.push((n, i));
    }
    ensure!(it.next().is_none(), "extra entries");
    offsets.sort_unstable();
    offsets.push((pos, 0));
    let mut result = vec![&[][..]; count];
    for pair in offsets.windows(2) {
        let (start, i) = pair[0];
        let raw = &pdf[start..pair[1].0];
        let body = raw
            .strip_prefix(format!("{i} 0 obj\n").as_bytes())
            .and_then(|v| v.trim_ascii_end().strip_suffix(b"endobj"))
            .context("object boundary")?;
        result[i] = body.trim_ascii();
    }
    let ids = (0..pages)
        .map(|p| format!("{} 0 R", 10 + 5 * p))
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(
        words(result[3])? == "<< /Type /Catalog /Pages 4 0 R /Names 5 0 R /Metadata 2 0 R >>"
            && words(result[4])?
                == format!(
                    "<< /Type /Pages /Kids [ {ids} ] /Count {pages} /ProcSet [/PDF /Text /ImageB /ImageC] >>"
                )
            && words(result[5])? == "<< >>"
            && words(result[6])?
                == "<< /Type /ExtGState /SA true /SM 0.02 /ca 1.0 /CA 1.0 /AIS false /SMask /None>>",
        "page tree or opacity"
    );
    Ok(result)
}
fn stream(obj: &[&[u8]], i: usize) -> Result<String> {
    let k = 10 + i * 5;
    ensure!(
        words(obj[k])?
            == format!(
                "<< /Type /Page /Parent 4 0 R /Contents {} 0 R /Resources {} 0 R /Annots {} 0 R /MediaBox [0 0 595.000000 842.000000] /TrimBox [0 0 595.000000 842.000000] >>",
                k + 1,
                k + 3,
                k + 4
            )
            && words(obj[k + 3])?
                == "<< /ColorSpace << /PCSp 7 0 R /PCSpg 8 0 R /PCSpcmyk 9 0 R /CSp /DeviceRGB /CSpg /DeviceGray /CSpcmyk /DeviceCMYK >> /ExtGState << /GSa 6 0 R >> /Pattern << >> /Font << >> /XObject << >> >>"
            && words(obj[k + 4])? == "[ ]",
        "media, crop, annotations or resources"
    );
    let b = obj[k + 1];
    let n = words(obj[k + 2])?.parse::<usize>()?;
    let j = b
        .windows(7)
        .position(|v| v == b"stream\n")
        .context("stream")?;
    ensure!(
        words(&b[..j])? == format!("<< /Length {} 0 R /Filter /FlateDecode >>", k + 2),
        "filter"
    );
    let (bytes, tail) = b[j + 7..].split_at_checked(n).context("length")?;
    ensure!(tail.trim_ascii() == b"endstream", "stream end");
    let mut z = flate2::bufread::ZlibDecoder::new(bytes);
    let mut out = String::new();
    let max = 64 * 1024 * 1024;
    (&mut z).take(max).read_to_string(&mut out)?;
    ensure!(
        z.total_in() == n as u64 && z.total_out() < max,
        "deflate length"
    );
    Ok(out)
}

const UNIT: i128 = 10_000_000_000;
fn decimal(s: &str) -> Result<i128> {
    let neg = s.starts_with('-');
    let t = s.strip_prefix('-').unwrap_or(s);
    let (whole, frac) = t.split_once('.').unwrap_or((t, ""));
    ensure!(
        whole.len() <= 7
            && !whole.is_empty()
            && frac.len() <= 10
            && whole
                .bytes()
                .chain(frac.bytes())
                .all(|x| x.is_ascii_digit()),
        "operator number"
    );
    let d = whole.parse::<i128>()? * UNIT + format!("{frac:0<10}").parse::<i128>()?;
    Ok(if neg { -d } else { d })
}
fn grid(v: f64) -> Result<i128> {
    z4::carrier_units(v).map_err(|why| anyhow::anyhow!("{why:?}"))
}
fn commands(p: &Path) -> Result<Vec<(&'static str, Vec<i128>)>> {
    let mut rows = Vec::new();
    let xy = |v: Point| -> Result<_> { Ok([grid(v.x)?, grid(v.y)?]) };
    let (mut home, mut last) = (None, None);
    for cmd in &p.commands {
        let (op, values) = match *cmd {
            Command::Move(a) => {
                home = Some(xy(a)?);
                ("m", xy(a)?.to_vec())
            }
            Command::Line(a) => ("l", xy(a)?.to_vec()),
            Command::Cubic(a, b, c) => ("c", [xy(a)?, xy(b)?, xy(c)?].concat()),
            Command::Close => {
                let h = home.context("close without move")?;
                if last != Some(h) {
                    rows.push(("l", h.to_vec()));
                }
                last = Some(h);
                rows.push(("h", vec![]));
                continue;
            }
        };
        last = Some([values[values.len() - 2], values[values.len() - 1]]);
        rows.push((op, values));
    }
    Ok(rows)
}
#[derive(Default, Clone, Copy)]
struct State {
    outer: bool,
    scaled: bool,
    black: Option<bool>,
    stroke: bool,
    width: Option<i128>,
    clip: bool,
}
fn paint(page: &Page, data: &str) -> Result<(Profile, usize)> {
    let mut st = State::default();
    let mut stack = Vec::new();
    let mut path = Vec::new();
    let (mut number, mut paper, mut count) = (0, false, 0);
    let mut box_path = Vec::new();
    // The nearest representable decimal has a residual at most 63/127 of one unit.
    let scaled = |x: i128| (x * 127 - 10500 * UNIT).abs() <= 63;
    let outer = PRODUCT.outer_cm.map(i128::from);
    let [x, y, r, b] = PRODUCT.clip.map(i128::from);
    let sheet = [
        ("m", vec![x, y]),
        ("l", vec![r, y]),
        ("l", vec![r, b]),
        ("l", vec![x, b]),
        ("l", vec![x, y]),
        ("h", vec![]),
    ];
    for line in data.lines() {
        let a = line.split_ascii_whitespace().collect::<Vec<_>>();
        let numbers = |args: &[&str]| args.iter().map(|n| decimal(n)).collect::<Result<Vec<_>>>();
        match a.as_slice() {
            [.., op @ ("m" | "l" | "c" | "h")] => path.push((*op, numbers(&a[..a.len() - 1])?)),
            ["f" | "S"] => {
                let p = page.paths.get(number).context("extra path")?;
                let want = commands(p)?;
                ensure!(
                    st.outer
                        && st.clip
                        && paper
                        && p.rgb == [0; 3]
                        && want.len() == path.len()
                        && p.fill == (a[0] == "f")
                        && p.fill != st.scaled,
                    "shape {number}"
                );
                if p.fill {
                    ensure!(p.stroke_sp.is_none() && st.black == Some(true), "fill");
                } else {
                    ensure!(
                        st.stroke
                            && st.width.context("pen")? > 0
                            && st.width.context("pen")? == grid(p.stroke_sp.context("axis")?)?,
                        "stroke"
                    );
                }
                for ((cmd, v), (name, u)) in want.iter().zip(&path) {
                    ensure!(cmd == name && v.len() == u.len(), "operator {number}");
                    for (&expected, &seen) in v.iter().zip(u) {
                        let ok = if p.fill {
                            (expected * 10500 - seen * 127).abs() <= 63
                        } else {
                            expected == seen
                        };
                        ensure!(ok, "coordinate {number}");
                        count += 1;
                    }
                }
                path.clear();
                number += 1;
            }
            ["f*"] => {
                ensure!(
                    !paper
                        && number == 0
                        && st.outer
                        && !st.scaled
                        && st.black == Some(false)
                        && path == sheet,
                    "paper"
                );
                paper = true;
                box_path = std::mem::take(&mut path);
            }
            ["W*", "n"] => {
                ensure!(
                    paper && number == 0 && st.outer && !st.scaled && path == box_path,
                    "clip"
                );
                st.clip = true;
                path.clear();
            }
            _ if !path.is_empty() => bail!("state inside path"),
            [_, _, _, _, _, _, "cm"] => {
                let v = numbers(&a[..6])?;
                if v == outer {
                    ensure!(!st.outer, "matrix");
                    st.outer = true;
                } else {
                    ensure!(
                        st.outer && !st.scaled && scaled(v[0]) && v == [v[0], 0, 0, v[0], 0, 0],
                        "scale"
                    );
                    st.scaled = true;
                }
            }
            ["0", "0", "0", "scn"] => st.black = Some(true),
            ["1", "1", "1", "scn"] => st.black = Some(false),
            ["0", "0", "0", "SCN"] => st.stroke = true,
            [w, "w", cap, "J", join, "j", "[]0", "d"] => {
                st.width = match (*cap, *join) {
                    ("0", "1") => Some(decimal(w)?),
                    ("2", "2") => None,
                    _ => bail!("line style"),
                };
            }
            ["/GSa", "gs", "/CSp", "cs", "/CSp", "CS"] | ["/CSp", "cs" | "CS"] | ["/GSa", "gs"] => {
            }
            cmds if cmds.iter().all(|x| matches!(*x, "q" | "Q")) => {
                for c in cmds {
                    if *c == "q" {
                        ensure!(stack.len() < 64, "stack");
                        stack.push(st);
                    } else {
                        st = stack.pop().context("stack underflow")?;
                    }
                }
            }
            _ => bail!("unsupported graphics operator {line}"),
        }
    }
    ensure!(
        paper
            && number > 0
            && number == page.paths.len()
            && path.is_empty()
            && stack.is_empty()
            && st.outer,
        "incomplete page"
    );
    // All fields were checked above, including the absence of crop, rotation
    // and unit overrides at both page and parent levels.
    Ok((
        Profile {
            media_pt: [0, 0, 595, 842],
            crop_pt: [0, 0, 595, 842],
            rotation: 0,
            user_unit: 1,
            ..PRODUCT
        },
        count,
    ))
}
pub(super) fn check(scene: &Scene, pdf: &[u8]) -> Result<(Vec<Profile>, usize)> {
    let o = objects(pdf, scene.pages.len())?;
    let mut profiles = Vec::new();
    let mut coords = 0;
    for (i, p) in scene.pages.iter().enumerate() {
        let (profile, n) =
            paint(p, &stream(&o, i)?).with_context(|| format!("PDF page {}", i + 1))?;
        profiles.push(profile);
        coords += n;
    }
    Ok((profiles, coords))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_exact_and_bounded() {
        assert_eq!(decimal("-0.0000000001").ok(), Some(-1));
        for x in ["0.00000000001", "NaN", "-", "0e1", "123456789", "/1"] {
            assert!(decimal(x).is_err());
        }
    }
    #[test]
    fn no_orphans_or_duplicate_trailer() {
        for x in [
            b"".as_slice(),
            b"%PDF-1.4\nstartxref\n0\n%%EOF\n",
            b"%PDF-1.4\nxref\n0 0\ntrailer\n<<>>\nstartxref\n9\n%%EOF",
        ] {
            assert!(objects(x, 1).is_err());
        }
    }
}
