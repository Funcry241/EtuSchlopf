//! Native vector writer. Publication requires independent readback.
use anyhow::{Context, Result, ensure};
use etuschlopf::{
    satz_druck::{transport, zulassung::Sheet},
    vertrag::{Command, Page, Point},
};
use flate2::{Compression, write::ZlibEncoder};
use std::{fmt::Write as _, io::Write as _};

// Work in the same fixed-point units as the authorized paths. The ratio
// between staff space and the fill grid is 10500/127. Round only once.
fn decimal(n: i128) -> String {
    let sign = if n < 0 { "-" } else { "" };
    let n = n.unsigned_abs();
    format!("{sign}{}.{:010}", n / 10_000_000_000, n % 10_000_000_000)
}
fn units(x: f64) -> Result<i128> {
    etuschlopf::z4::carrier_units(x).map_err(|why| anyhow::anyhow!("{why:?}"))
}
fn projected(n: i128) -> i128 {
    (n * 10500 + n.signum() * 63) / 127
}
fn number(x: f64) -> Result<String> {
    Ok(decimal(units(x)?))
}
fn point(p: Point, fill: bool) -> Result<String> {
    let axis = |x| -> Result<String> {
        let v = units(x)?;
        Ok(decimal(if fill { projected(v) } else { v }))
    };
    Ok(format!("{} {}", axis(p.x)?, axis(p.y)?))
}

fn content(page: &Page) -> Result<Vec<u8>> {
    ensure!(!page.paths.is_empty(), "leere Seite");
    let mut s = String::from("/GSa gs /CSp cs /CSp CS\n0.06 0 0 -0.06 0 842 cm\n1 1 1 scn\n");
    let rect = "0 0 m\n9923.98818 0 l\n9923.98818 14028 l\n0 14028 l\n0 0 l\nh\n";
    write!(s, "{rect}f*\n{rect}W* n\n0 0 0 scn\n0 0 0 SCN\n")?;
    for p in &page.paths {
        ensure!(
            p.rgb == [0, 0, 0] && p.fill == p.stroke_sp.is_none() && !p.commands.is_empty(),
            "Pfadtyp"
        );
        if !p.fill {
            let w = p.stroke_sp.context("Strichstärke fehlt")?;
            ensure!(units(w)? > 0, "Strichstärke");
            writeln!(
                s,
                "q\n82.6771653543 0 0 82.6771653543 0 0 cm\n{} w 0 J 1 j []0 d",
                number(w)?
            )?;
        }
        let mut start = None;
        let mut last = None;
        for cmd in &p.commands {
            match *cmd {
                Command::Move(a) => {
                    start = Some(a);
                    last = start;
                    writeln!(s, "{} m", point(a, p.fill)?)?;
                }
                Command::Line(a) => {
                    ensure!(start.is_some(), "Linie ohne Start");
                    last = Some(a);
                    writeln!(s, "{} l", point(a, p.fill)?)?;
                }
                Command::Cubic(a, b, c) => {
                    ensure!(start.is_some(), "Kurve ohne Start");
                    last = Some(c);
                    writeln!(
                        s,
                        "{} {} {} c",
                        point(a, p.fill)?,
                        point(b, p.fill)?,
                        point(c, p.fill)?
                    )?;
                }
                Command::Close => {
                    let a = start.context("Schließen ohne Start")?;
                    let b = last.context("Endpunkt")?;
                    let same = |x: f64, y: f64| format!("{x:.10}") == format!("{y:.10}");
                    if !same(a.x, b.x) || !same(a.y, b.y) {
                        writeln!(s, "{} l", point(a, p.fill)?)?;
                    }
                    s.push_str("h\n");
                    last = start;
                }
            }
        }
        s.push_str(if p.fill { "f\n" } else { "S\nQ\n" });
        ensure!(s.len() < 64 * 1024 * 1024, "Seitenlimit");
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
    z.write_all(s.as_bytes())?;
    Ok(z.finish()?)
}

struct Pdf {
    bytes: Vec<u8>,
    offsets: Vec<usize>,
}
impl Pdf {
    fn object(&mut self, data: impl AsRef<[u8]>) -> Result<()> {
        self.offsets.push(self.bytes.len());
        writeln!(self.bytes, "{} 0 obj", self.offsets.len())?;
        self.bytes.extend_from_slice(data.as_ref());
        self.bytes.extend_from_slice(b"\nendobj\n");
        Ok(())
    }
    fn finish(mut self) -> Result<Vec<u8>> {
        let at = self.bytes.len();
        ensure!((at as u64) < 10_000_000_000_u64, "xref-Grenze");
        let size = self.offsets.len() + 1;
        let id = self.bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
        write!(self.bytes, "xref\n0 {size}\n0000000000 65535 f \n")?;
        for off in self.offsets {
            writeln!(self.bytes, "{off:010} 00000 n ")?;
        }
        writeln!(
            self.bytes,
            "trailer\n<< /Size {size} /Info 1 0 R /Root 3 0 R /ID [ <{id:016X}> <{id:016X}> ] >>\nstartxref\n{at}\n%%EOF"
        )?;
        Ok(self.bytes)
    }
}

pub fn render(sheet: &Sheet) -> Result<(Vec<u8>, usize)> {
    let q = sheet.prepared();
    let scene = q.scene();
    let pages = scene.pages.len();
    ensure!(pages > 0, "keine Seiten");
    let mut pdf = Pdf {
        bytes: b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec(),
        offsets: Vec::new(),
    };
    pdf.object("<< /Producer (EtuSchlopf Rust) >>")?;
    let xmp = r##"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:pdf="http://ns.adobe.com/pdf/1.3/" pdf:Producer="EtuSchlopf Rust"/></rdf:RDF></x:xmpmeta>"##;
    pdf.object(format!(
        "<< /Type /Metadata /Subtype /XML /Length {} >>\nstream\n{xmp}\nendstream",
        xmp.len()
    ))?;
    pdf.object("<< /Type /Catalog /Pages 4 0 R /Names 5 0 R /Metadata 2 0 R >>")?;
    let kids = (0..pages)
        .map(|p| format!("{} 0 R", 10 + 5 * p))
        .collect::<Vec<_>>()
        .join(" ");
    pdf.object(format!(
        "<< /Type /Pages /Kids [ {kids} ] /Count {pages} /ProcSet [/PDF /Text /ImageB /ImageC] >>"
    ))?;
    pdf.object("<< >>")?;
    pdf.object("<< /Type /ExtGState /SA true /SM 0.02 /ca 1.0 /CA 1.0 /AIS false /SMask /None>>")?;
    for space in ["RGB", "Gray", "CMYK"] {
        pdf.object(format!("[/Pattern /Device{space}]"))?;
    }
    for page in &scene.pages {
        let k = pdf.offsets.len() + 1;
        pdf.object(format!("<< /Type /Page /Parent 4 0 R /Contents {} 0 R /Resources {} 0 R /Annots {} 0 R /MediaBox [0 0 595.000000 842.000000] /TrimBox [0 0 595.000000 842.000000] >>",k+1,k+3,k+4))?;
        let data = content(page)?;
        let mut stream =
            format!("<< /Length {} 0 R /Filter /FlateDecode >>\nstream\n", k + 2).into_bytes();
        stream.extend_from_slice(&data);
        stream.extend_from_slice(b"\nendstream");
        pdf.object(stream)?;
        pdf.object(data.len().to_string())?;
        pdf.object("<< /ColorSpace << /PCSp 7 0 R /PCSpg 8 0 R /PCSpcmyk 9 0 R /CSp /DeviceRGB /CSpg /DeviceGray /CSpcmyk /DeviceCMYK >> /ExtGState << /GSa 6 0 R >> /Pattern << >> /Font << >> /XObject << >> >>")?;
        pdf.object("[ ]")?;
    }
    let bytes = pdf.finish()?;
    let (observed, n) = sheet.read_native(&bytes)?;
    transport::verify_pages(pages, &observed).map_err(|why| anyhow::anyhow!("{why:?}"))?;
    ensure!(n > 0, "fehlende Koordinaten");
    Ok((bytes, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use etuschlopf::vertrag::Path;
    #[test]
    fn exact_half_grid_and_signed_coordinates() -> Result<()> {
        assert_eq!(number(-0.25)?, "-0.2500000000");
        assert_eq!(number(-0.)?, "0.0000000000");
        assert_eq!(number(0.25_f64.next_down())?, "0.2500000000");
        assert_eq!(projected(10_000_000_000), 826771653543);
        for n in -256..=256 {
            assert_eq!(projected(n), -projected(-n));
            assert!((127 * projected(n) - 10500 * n).abs() <= 63);
        }
        Ok(())
    }
    #[test]
    fn rejects_bad_geometry_and_unsupported_ink() {
        assert!(number(f64::NAN).is_err());
        assert!(number(f64::INFINITY).is_err());
        assert!(content(&Page { paths: vec![] }).is_err());
        let mut page = Page {
            paths: vec![Path {
                owners: vec![],
                link: None,
                commands: vec![Command::Close],
                rgb: [0; 3],
                fill: true,
                stroke_sp: None,
            }],
        };
        assert!(content(&page).is_err());
        page.paths[0].commands = vec![
            Command::Move(Point { x: 1., y: 2. }),
            Command::Line(Point { x: 3., y: 4. }),
            Command::Close,
        ];
        page.paths[0].rgb = [1, 0, 0];
        assert!(content(&page).is_err());
        page.paths[0].rgb = [0; 3];
        assert!(content(&page).is_ok());
    }
    #[test]
    fn repeated_stroke_keeps_the_same_decimal_grid() -> Result<()> {
        let page = Page {
            paths: vec![Path {
                owners: vec![],
                link: None,
                commands: vec![
                    Command::Move(Point { x: 0., y: 2. }),
                    Command::Line(Point { x: 3., y: 4. }),
                ],
                rgb: [0; 3],
                fill: false,
                stroke_sp: Some(0.125),
            }],
        };
        let compressed = content(&page)?;
        assert_eq!(compressed, content(&page)?);
        let mut data = String::new();
        std::io::Read::read_to_string(
            &mut flate2::read::ZlibDecoder::new(compressed.as_slice()),
            &mut data,
        )?;
        assert!(data.contains("0.1250000000 w"));
        assert!(data.ends_with("S\nQ\n"));
        Ok(())
    }
}
