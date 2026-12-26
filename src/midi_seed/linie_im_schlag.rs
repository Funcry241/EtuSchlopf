//! Regel S: Klingt im oberen System ein Ton über tieferen Anschlägen weiter, sind
//! in den Schlägen, die er berührt, zwei Stimmen belegt. Dort behält die Linie eine
//! Stimme und die Figur die andere, auch an Anschlägen, die für sich allein einen
//! Akkord oder nur einen Ton ergäben. Der gehaltene Ton behält dabei seine gespielte
//! Dauer, die der Hauptcursor sonst am nächsten Einsatz abschneidet.
//! Gelesen werden nur Einsatz, Ende, Tonhöhe und Schlag. Schläge ohne einen solchen
//! Beleg bleiben unberührt.
use super::linie_ueber_figur::{Klang, Linien};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

const OBEN: u8 = 1;

struct Satz {
    /// Anschläge des oberen Systems, je Anschlag von oben nach unten.
    stapel: BTreeMap<i64, Vec<Klang>>,
    /// Einsatz und Ende der Linientöne, die über tieferen Anschlägen klingen.
    halten: BTreeMap<i64, i64>,
}

impl Satz {
    fn neu(klaenge: &[Klang]) -> Self {
        let mut stapel = BTreeMap::<i64, Vec<Klang>>::new();
        for &n in klaenge.iter().filter(|n| n.system == OBEN && n.on < n.end) {
            stapel.entry(n.on).or_default().push(n);
        }
        for toene in stapel.values_mut() {
            toene.sort_by_key(|n| (Reverse(n.pitch), n.id));
        }
        let mut satz = Self {
            stapel,
            halten: BTreeMap::new(),
        };
        satz.halten = satz
            .stapel
            .values()
            .filter_map(|toene| {
                let kopf = toene[0];
                // Der nächste Anschlag liegt tiefer. Ein späterer, der die Linie
                // erreicht oder übersteigt, setzt sie fort.
                let mut innen = satz.innen(kopf.on, kopf.end).peekable();
                (innen.peek()?.1[0].pitch < kopf.pitch).then(|| {
                    let ende = innen.find(|(_, v)| v[0].pitch >= kopf.pitch);
                    (kopf.on, ende.map_or(kopf.end, |(&t, _)| t))
                })
            })
            .collect();
        satz
    }

    fn innen(&self, von: i64, bis: i64) -> impl Iterator<Item = (&i64, &Vec<Klang>)> {
        self.stapel.range(von + 1..bis.max(von + 1))
    }

    /// Kein Linienton klingt über diesen Anschlag hinweg.
    fn frei(&self, t: i64) -> bool {
        !self.halten.range(..t).any(|(_, &ende)| t < ende)
    }

    /// Zahl der Figurtöne eines Anschlags.
    fn breite(&self, t: i64) -> usize {
        let zahl = self.stapel[&t].len();
        let linie = self.frei(t) && (zahl > 1 || self.halten.contains_key(&t));
        zahl - usize::from(linie)
    }

    /// Der Ton klingt mindestens bis `ende` mit und liegt so lange über der Figur.
    fn klingt_mit(&self, n: &Klang, ende: i64) -> bool {
        n.end >= ende && self.innen(n.on, ende).all(|(_, v)| v[0].pitch < n.pitch)
    }

    /// Anschläge je belegtem Schlag. Ein Akkord der Linie belegt die Schläge, solange
    /// einer seiner Töne über der Figur klingt.
    fn schlaege(&self, schlag: &impl Fn(i64) -> Option<Range<i64>>) -> BTreeMap<i64, Vec<i64>> {
        let belegt: Vec<_> = self
            .halten
            .iter()
            .map(|(&t, &ende)| {
                let mit = self.stapel[&t][1..]
                    .iter()
                    .filter(|n| self.klingt_mit(n, ende) && self.klingt_mit(n, n.end));
                t..mit.map(|n| n.end).max().unwrap_or(ende)
            })
            .collect();
        let mut schlaege = BTreeMap::<i64, Vec<i64>>::new();
        for &t in self.stapel.keys() {
            let Some(s) = schlag(t) else { continue };
            if belegt.iter().any(|b| b.start < s.end && s.start < b.end) {
                schlaege.entry(s.start).or_default().push(t);
            }
        }
        schlaege
    }

    /// Hat genau ein Anschlag unter einem Linienton mehr Töne als die Figur sonst im
    /// Schlag, dann ist der oberste davon der nächste Linienton. Eine Stimme hat zu
    /// jeder Zeit nur einen Anschlag, also endet der vorige dort. Jede Runde kürzt
    /// ein Ende auf einen früheren Anschlag, die Schleife endet daher.
    fn ueberschuss(&mut self, schlaege: &BTreeMap<i64, Vec<i64>>) {
        while let Some((von, bis)) = self.halten.iter().find_map(|(&von, &bis)| {
            self.innen(von, bis).find_map(|(&t, toene)| {
                let ort = schlaege.values().find(|v| v.binary_search(&t).is_ok())?;
                let sonst = ort.iter().filter(|&&u| u != t);
                let sonst = sonst.map(|&u| self.breite(u)).max()?;
                (sonst > 0 && toene.len() > sonst.max(1)).then_some((von, t))
            })
        }) {
            if self.innen(von, bis).next().is_some() {
                self.halten.insert(von, bis);
            } else {
                self.halten.remove(&von);
            }
        }
    }
}

/// Ergänzt die Linien um alle belegten Schläge. `kurz` ist das Ende, das der
/// Hauptcursor vergeben hat, `schlag` der Schlag, in dem ein Zeitpunkt liegt.
pub(super) fn ergaenze(
    linien: &mut Linien,
    klaenge: &[Klang],
    kurz: &BTreeMap<usize, i64>,
    schlag: impl Fn(i64) -> Option<Range<i64>>,
) {
    let mut satz = Satz::neu(klaenge);
    let schlaege = satz.schlaege(&schlag);
    satz.ueberschuss(&schlaege);

    let mut linie = BTreeMap::<i64, Klang>::new();
    let mut figur = BTreeSet::new();
    for einsaetze in schlaege.values() {
        let allein =
            |t: i64| satz.stapel[&t].len() == 1 && satz.frei(t) && !satz.halten.contains_key(&t);
        // Ein einzelner Ton gehört zur Linie, wenn er über jedem untersten
        // Figurton des Schlags liegt.
        let grund = einsaetze
            .iter()
            .filter(|&&t| !allein(t))
            .filter_map(|t| Some(satz.stapel[t].last()?.pitch))
            .max();
        for &t in einsaetze {
            let toene = &satz.stapel[&t];
            let oben = satz.frei(t) && (!allein(t) || grund.is_none_or(|g| toene[0].pitch > g));
            if oben {
                linie.insert(t, toene[0]);
            }
            figur.extend(toene.iter().skip(usize::from(oben)).map(|n| n.id));
        }
    }

    for (&t, kopf) in &linie {
        let naechster = linie.range(t + 1..).next().map(|(&u, _)| u);
        let grenze = naechster.unwrap_or(i64::MAX);
        let gehalten = satz.halten.get(&t).copied();
        let mut ende = gehalten
            .or_else(|| kurz.get(&kopf.id).copied())
            .unwrap_or(kopf.end)
            .min(grenze);
        // Liegt bis zum nächsten Linienton im selben Schlag kein Anschlag, reicht der
        // Ton bis dorthin. Ebenso schließt der Hauptcursor seine Lücken.
        if gehalten.is_some()
            && ende < grenze
            && satz.stapel.range(ende..).next().map(|(&u, _)| u) == naechster
            && schlag(t).is_some_and(|s| s.contains(&(grenze - 1)))
        {
            ende = grenze;
        }
        linien.toene.insert(kopf.id);
        linien.dauern.insert(kopf.id, ende);
        if gehalten.is_none() {
            continue;
        }
        // Weitere Töne des Anschlags, die ebenso lange über der Figur klingen,
        // bilden mit dem Linienton einen Akkord.
        let mut enden = BTreeSet::from([ende]);
        for n in &satz.stapel[&t][1..] {
            if satz.klingt_mit(n, ende) {
                let bis = n.end.min(grenze);
                figur.remove(&n.id);
                linien.toene.insert(n.id);
                linien.dauern.insert(n.id, bis);
                enden.insert(bis);
            }
        }
        for n in &satz.stapel[&t] {
            if linien.dauern.contains_key(&n.id) {
                linien.teile.insert(n.id, enden.clone());
            }
        }
    }
    linien.figur = figur;
    let belegt = schlaege.into_values().flatten().map(|t| (OBEN, t));
    linien.schlaege = belegt.collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Einsatz, Dauer und Tonhöhe in Sechzehnteln, dazu die Dauer des Hauptcursors.
    fn ergebnis(zeilen: &[(i64, i64, i64, i32)], lage: i32, von: i64) -> Linien {
        let klaenge: Vec<_> = zeilen
            .iter()
            .enumerate()
            .map(|(id, &(on, len, _, pitch))| Klang {
                id,
                system: OBEN,
                on: von + 24 * on,
                end: von + 24 * (on + len),
                pitch: pitch + lage,
                fest: false,
            })
            .collect();
        let kurz = zeilen
            .iter()
            .enumerate()
            .map(|(id, z)| (id, von + 24 * (z.0 + z.2)))
            .collect();
        let mut linien = Linien::default();
        ergaenze(&mut linien, &klaenge, &kurz, |t| {
            let s = (t - von).div_euclid(96) * 96 + von;
            Some(s..s + 96)
        });
        linien
    }

    fn geprueft(zeilen: &[(i64, i64, i64, i32)], linie: &[(usize, i64)]) {
        for (lage, von) in [(0, 0), (-7, 96), (5, 480)] {
            let l = ergebnis(zeilen, lage, von);
            let soll: BTreeMap<_, _> = linie.iter().map(|&(i, d)| (i, d)).collect();
            assert_eq!(l.toene, soll.keys().copied().collect(), "Linie");
            for (&id, &dauer) in &soll {
                assert_eq!(l.dauern[&id], von + 24 * (zeilen[id].0 + dauer), "Ton {id}");
            }
            assert!(l.toene.is_disjoint(&l.figur));
        }
    }

    #[test]
    fn gehaltener_ton_behaelt_seine_dauer_und_teilt_den_ganzen_schlag() {
        geprueft(
            &[
                (0, 2, 1, 72),
                (0, 1, 1, 60),
                (1, 1, 1, 64),
                (2, 1, 1, 70),
                (2, 1, 1, 60),
                (3, 1, 1, 71),
                (3, 1, 1, 64),
                // Der nächste Schlag ist nicht belegt.
                (4, 1, 1, 72),
                (4, 1, 1, 60),
            ],
            &[(0, 2), (3, 1), (5, 1)],
        );
    }

    #[test]
    fn einzelner_ton_folgt_der_hoehe_der_figur() {
        for (pitch, linie) in [(64, false), (65, true)] {
            let zeilen = [
                (0, 2, 1, 72),
                (0, 1, 1, 60),
                (1, 1, 1, 64),
                (2, 1, 1, pitch),
                (3, 1, 1, 70),
                (3, 1, 1, 64),
            ];
            let mut soll = vec![(0, 2), (4, 1)];
            if linie {
                soll.push((3, 1));
            } else {
                // Bis zum nächsten Linienton liegt noch ein Anschlag der Figur.
                assert!(ergebnis(&zeilen, 0, 0).figur.contains(&3));
            }
            geprueft(&zeilen, &soll);
        }
    }

    #[test]
    fn ueberschuss_unter_dem_ausklang_setzt_die_linie_fort() {
        geprueft(
            &[
                (0, 2, 2, 72),
                (0, 1, 1, 60),
                (1, 1, 1, 71),
                (1, 1, 1, 64),
                (2, 1, 1, 69),
                (2, 1, 1, 60),
            ],
            &[(0, 1), (2, 1), (4, 1)],
        );
        geprueft(
            &[
                (0, 2, 2, 72),
                (0, 1, 1, 60),
                (1, 1, 1, 64),
                (2, 2, 2, 71),
                (2, 1, 1, 60),
                (3, 1, 1, 70),
                (3, 1, 1, 64),
            ],
            &[(0, 2), (3, 1), (5, 1)],
        );
    }

    #[test]
    fn ohne_ton_ueber_der_figur_bleibt_alles_unberuehrt() {
        for zeilen in [
            vec![(0, 1, 1, 72), (0, 1, 1, 60), (1, 1, 1, 71), (1, 1, 1, 64)],
            vec![(0, 4, 4, 72), (0, 4, 4, 60), (4, 4, 4, 71)],
            // Der längere Ton liegt unter dem nächsten Anschlag.
            vec![(0, 2, 1, 60), (1, 1, 1, 64), (2, 1, 1, 60), (3, 1, 1, 64)],
        ] {
            assert_eq!(ergebnis(&zeilen, 0, 0), Linien::default());
        }
    }

    #[test]
    fn mitklingende_toene_bilden_den_akkord_der_linie() {
        let zeilen = [
            (0, 4, 1, 72),
            (0, 5, 1, 69),
            (0, 1, 1, 60),
            (1, 1, 1, 64),
            (2, 1, 1, 60),
            (3, 1, 1, 64),
            (4, 1, 1, 60),
            (5, 1, 1, 71),
            (5, 1, 1, 64),
        ];
        geprueft(&zeilen, &[(0, 4), (1, 5), (7, 1)]);
        assert_eq!(ergebnis(&zeilen, 0, 0).teile[&1], BTreeSet::from([96, 120]));
    }
}
