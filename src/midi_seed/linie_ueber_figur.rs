//! Regel L: Eine gehaltene Oberstimme bleibt eine eigene Stimme, solange die Figur
//! neben ihr ohne Unterbrechung im selben Raster weiterläuft. Das gilt auch dort,
//! wo Linie und Figur gleich lange Töne haben und allein aus den Dauern ein
//! Akkord entstünde. Gelesen werden nur Einsatz, Ende, Tonhöhe und System.
//! Ein Figurton darf dabei über mehrere Plätze der Linie klingen. Er wird dann mit
//! Haltebögen in der Figur geschrieben, statt eine dritte Stimme zu eröffnen.
//! Geschrieben wird nur die Zugehörigkeit zur Linie, nie Ton oder System. Eine Dauer
//! ändert sich nur, wo eine einstimmige Linie ineinander klingt (siehe `legato`).
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Klang {
    pub(super) id: usize,
    pub(super) system: u8,
    pub(super) on: i64,
    pub(super) end: i64,
    pub(super) pitch: i32,
    /// Die lange Dauer ist unabhängig belegt und darf nicht gekürzt werden.
    pub(super) fest: bool,
}

/// Töne der Linie und die Einsätze ihrer Stapel, je System.
#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct Linien {
    pub(super) toene: BTreeSet<usize>,
    pub(super) einsaetze: BTreeSet<(u8, i64)>,
    /// Schriftliches Ende der Linientöne, die in ihren Nachfolger hinein klingen.
    pub(super) enden: BTreeMap<usize, i64>,
    /// Belegte Schläge (Regel S): ihre Anschläge und die Töne der Figur darin.
    pub(super) schlaege: BTreeSet<(u8, i64)>,
    pub(super) figur: BTreeSet<usize>,
    /// Schriftliches Ende der Linientöne in belegten Schlägen.
    pub(super) dauern: BTreeMap<usize, i64>,
    /// Enden der Töne, die mit einem Linienton einen Akkord bilden.
    pub(super) teile: BTreeMap<usize, BTreeSet<i64>>,
}

impl Linien {
    /// Schriftliche Anteile eines Tons. Nur ein Figurton, der über Einsätze der
    /// Linie klingt, wird dort geteilt, dazu ein Akkord der Linie mit verschiedenen
    /// Enden. Die Gesamtdauer bleibt gleich.
    pub(super) fn anteile(&self, id: usize, system: u8, dauer: Range<i64>) -> Vec<Range<i64>> {
        let mut anteile = Vec::new();
        let mut von = dauer.start;
        for &t in self.teile.get(&id).into_iter().flatten() {
            if von < t && t < dauer.end {
                anteile.push(von..t);
                von = t;
            }
        }
        if !self.toene.contains(&id) && von < dauer.end {
            for &(_, t) in self.einsaetze.range((system, von + 1)..(system, dauer.end)) {
                anteile.push(von..t);
                von = t;
            }
        }
        anteile.push(von..dauer.end);
        anteile
    }
}

struct Blick {
    an: BTreeMap<i64, Vec<Klang>>,
    aus: BTreeMap<i64, Vec<Klang>>,
}

impl Blick {
    fn neu(alle: &[Klang]) -> Self {
        let mut blick = Self {
            an: BTreeMap::new(),
            aus: BTreeMap::new(),
        };
        for &n in alle.iter().filter(|n| n.on < n.end) {
            blick.an.entry(n.on).or_default().push(n);
            blick.aus.entry(n.end).or_default().push(n);
        }
        blick
    }

    fn einsatz(&self, system: u8, t: i64) -> Vec<Klang> {
        self.an
            .get(&t)
            .into_iter()
            .flatten()
            .filter(|n| n.system == system)
            .copied()
            .collect()
    }

    /// Der Ton klingt weiter, während unter ihm mindestens ein Ton anschlägt und
    /// auf seiner Höhe oder darüber keiner.
    fn gehalten(&self, h: Klang) -> bool {
        let mut innen = self
            .an
            .range(h.on + 1..h.end)
            .flat_map(|(_, v)| v)
            .peekable();
        innen.peek().is_some() && innen.all(|n| h.pitch > n.pitch)
    }

    /// Rasterplatz der `m` höchsten Töne: Sie sind gleich lang, und jeder andere
    /// Ton, der in diesem System klingt, liegt tiefer und füllt den ganzen Platz.
    fn platz(&self, system: u8, t: i64, m: usize) -> Option<i64> {
        let mut toene = self.einsatz(system, t);
        if toene.len() <= m {
            return None;
        }
        toene.sort_by_key(|n| std::cmp::Reverse(n.pitch));
        let figur = toene.split_off(m);
        let unterste = toene.last()?;
        let ende = unterste.end;
        let mut tasten = BTreeSet::new();
        (toene.iter().all(|n| n.end == ende)
            && figur
                .iter()
                .chain(&self.hinweg(system, t))
                .all(|n| n.pitch < unterste.pitch && n.end >= ende && tasten.insert(n.pitch)))
        .then_some(ende - t)
    }

    /// Töne dieses Systems, die über den Zeitpunkt hinweg klingen.
    fn hinweg(&self, system: u8, t: i64) -> Vec<Klang> {
        self.aus
            .range(t + 1..)
            .flat_map(|(_, v)| v)
            .filter(|n| n.system == system && n.on < t)
            .copied()
            .collect()
    }

    /// Figurtöne neben der Linie. Aus dem anderen System zählt nur ein Ton, der dort
    /// am Nachbarplatz fehlt: Dann hat die Figur das System gewechselt.
    fn figur(&self, system: u8, t: i64, nachbar: i64, linie: &[Klang]) -> Vec<Klang> {
        let eigen: Vec<_> = self
            .einsatz(system, t)
            .into_iter()
            .filter(|n| !linie.contains(n))
            .collect();
        if !eigen.is_empty() {
            return eigen;
        }
        let anderes = 3 - system;
        let hier = self.einsatz(anderes, t);
        if hier.len() <= self.einsatz(anderes, nachbar).len() {
            return Vec::new();
        }
        hier.into_iter()
            .max_by_key(|n| n.pitch)
            .into_iter()
            .collect()
    }
}

impl Blick {
    /// Einstimmige Linie zwischen zwei gehaltenen Tönen, deren Töne ineinander
    /// klingen. Links und rechts ist genau ein Linienton belegt, dazwischen schlägt
    /// an jedem Platz ein neuer Linienton über der Figur an. Eine Stimme hat zu jeder
    /// Zeit nur einen Ton, also endet jeder schriftlich am Einsatz des nächsten.
    /// Klingt ein Ton über einem tieferen Nachfolger weiter, ist er gehalten und
    /// die Linie endet dort.
    fn legato(&self, system: u8, start: i64) -> Option<BTreeMap<usize, i64>> {
        let naechster = |t: i64| {
            self.an
                .range(t + 1..)
                .find(|(_, v)| v.iter().any(|n| n.system == system))
                .map(|(&u, _)| u)
        };
        let g = naechster(start)? - start;
        let gehalten = |n: &Klang, dauer: i64| n.end - n.on > dauer && self.gehalten(*n);
        let links: Vec<_> = self
            .aus
            .get(&start)?
            .iter()
            .copied()
            .filter(|n| n.system == system && gehalten(n, g))
            .collect();
        let vor = self.figur(system, start - g, start, &links);
        if links.len() != 1
            || vor.is_empty()
            || vor
                .iter()
                .any(|n| n.end != start || n.pitch >= links[0].pitch)
            || !self.hinweg(system, start).is_empty()
        {
            return None;
        }
        let mut linie: Vec<Klang> = Vec::new();
        let mut t = start;
        loop {
            let mut toene = self.einsatz(system, t);
            toene.sort_by_key(|n| std::cmp::Reverse(n.pitch));
            let kopf = *toene.first()?;
            let hinweg = self.hinweg(system, t);
            if !linie.is_empty() && gehalten(&kopf, g) && hinweg.is_empty() {
                break;
            }
            let voll = |n: &Klang| linie.iter().any(|l| l.id == n.id) || n.end >= t + g;
            if toene.len() < 2
                || kopf.end < t + g
                || naechster(t) != Some(t + g)
                || !toene[1..]
                    .iter()
                    .chain(&hinweg)
                    .all(|n| n.pitch < kopf.pitch && voll(n))
            {
                return None;
            }
            linie.push(kopf);
            t += g;
        }
        let rechts: Vec<_> = self
            .einsatz(system, t)
            .into_iter()
            .filter(|n| gehalten(n, g))
            .collect();
        let nach = self.figur(system, t, t - g, &rechts);
        if rechts.len() != 1
            || nach.is_empty()
            || nach.iter().any(|n| n.pitch >= rechts[0].pitch)
            || !self.an.contains_key(&(t + g))
            || self.einsatz(system, start).len() < 1 + vor.len()
            || self.einsatz(system, t - g).len() < 1 + nach.len()
        {
            return None;
        }
        linie.retain(|n| n.end > n.on + g);
        (!linie.iter().any(|n| n.fest)).then(|| linie.iter().map(|n| (n.id, n.on + g)).collect())
    }
}

/// Nur die Oberstimme wird gebunden. Dieselbe Trennung unter der Figur brächte im
/// Bass eine dritte Stimme mit eigenen Pausen, ohne dass ein Ton klarer würde.
pub(super) fn erkenne(alle: &[Klang]) -> Linien {
    let gespielt = Blick::neu(alle);
    let enden: BTreeMap<usize, i64> = [1_u8, 2]
        .into_iter()
        .flat_map(|system| gespielt.aus.keys().map(move |&t| (system, t)))
        .filter_map(|(system, t)| gespielt.legato(system, t))
        .flatten()
        .collect();
    let mut geschrieben = alle.to_vec();
    for n in &mut geschrieben {
        n.end = enden.get(&n.id).copied().unwrap_or(n.end);
    }
    let blick = Blick::neu(&geschrieben);
    let mut linien = Linien::default();
    for system in [1_u8, 2] {
        let groesster = blick
            .an
            .keys()
            .map(|&t| blick.einsatz(system, t).len())
            .max();
        for m in 1..groesster.unwrap_or(0) {
            let plaetze: BTreeMap<i64, i64> = blick
                .an
                .keys()
                .filter_map(|&t| Some((t, blick.platz(system, t, m)?)))
                .collect();
            for (&start, &g) in &plaetze {
                if plaetze.get(&(start - g)) == Some(&g) {
                    continue; // nicht der Anfang der Kette
                }
                let mut kette = vec![start];
                let mut ende = start + g;
                while plaetze.get(&ende) == Some(&g) {
                    kette.push(ende);
                    ende += g;
                }
                let links: Vec<_> = blick
                    .aus
                    .get(&start)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&n| n.system == system && n.on < start - g && blick.gehalten(n))
                    .collect();
                let rechts: Vec<_> = blick
                    .einsatz(system, ende)
                    .into_iter()
                    .filter(|&n| n.end > ende + g && blick.gehalten(n))
                    .collect();
                // Die Figur liegt ganz in der Kette: An beiden Rändern klingt nichts hinüber.
                if links.len() != m
                    || rechts.len() != m
                    || !blick.an.contains_key(&(ende + g))
                    || !blick.hinweg(system, start).is_empty()
                    || !blick.hinweg(system, ende).is_empty()
                {
                    continue;
                }
                let vor = blick.figur(system, start - g, start, &links);
                let nach = blick.figur(system, ende, ende - g, &rechts);
                let unter = |figur: &[Klang], linie: &[Klang]| {
                    !figur.is_empty()
                        && linie
                            .iter()
                            .all(|h| figur.iter().all(|n| h.pitch > n.pitch))
                };
                if !unter(&vor, &links)
                    || !unter(&nach, &rechts)
                    || vor.iter().any(|n| n.end != start)
                {
                    continue;
                }
                // Tonzahl: An keiner Grenze geht ein Linien- oder Figurton verloren.
                let breite = |t: i64| blick.einsatz(system, t).len();
                if breite(start) < m + vor.len() || breite(ende - g) < m + nach.len() {
                    continue;
                }
                for t in kette {
                    let mut toene = blick.einsatz(system, t);
                    toene.sort_by_key(|n| std::cmp::Reverse(n.pitch));
                    linien.toene.extend(toene[..m].iter().map(|n| n.id));
                    linien.einsaetze.insert((system, t));
                }
            }
        }
    }
    linien.enden = enden;
    linien.enden.retain(|id, _| linien.toene.contains(id));
    linien
}

#[cfg(test)]
mod tests {
    use super::*;

    fn klaenge(zeilen: &[(u8, i64, i64, i32)]) -> Vec<Klang> {
        zeilen
            .iter()
            .enumerate()
            .map(|(id, &(system, on, len, pitch))| Klang {
                id,
                system,
                on,
                end: on + len,
                pitch,
                fest: false,
            })
            .collect()
    }

    /// Gehaltener Ton über der Figur, zwei gleich lange Stapel, wieder ein gehaltener Ton.
    fn grundform() -> Vec<(u8, i64, i64, i32)> {
        vec![
            (1, 0, 48, 72),
            (1, 0, 24, 60),
            (1, 24, 24, 64),
            (1, 48, 24, 74),
            (1, 48, 24, 60),
            (1, 72, 24, 76),
            (1, 72, 24, 64),
            (1, 96, 48, 77),
            (1, 96, 24, 60),
            (1, 120, 24, 64),
        ]
    }

    #[test]
    fn linie_laeuft_durch_gleich_lange_stapel() {
        let l = erkenne(&klaenge(&grundform()));
        assert_eq!(l.toene, BTreeSet::from([3, 5]));
        assert_eq!(l.einsaetze, BTreeSet::from([(1, 48), (1, 72)]));
    }

    /// Ein Figurton wird über den nächsten Einsatz hinweg gehalten.
    #[test]
    fn gehaltener_figurton_unterbricht_die_linie_nicht() {
        let mut v = grundform();
        v[4].2 = 48;
        v.push((1, 48, 24, 57));
        let l = erkenne(&klaenge(&v));
        assert_eq!(l.toene, BTreeSet::from([3, 5]));
        assert_eq!(l.einsaetze, BTreeSet::from([(1, 48), (1, 72)]));
    }

    #[test]
    fn figurton_ueber_den_rand_der_kette_belegt_nichts() {
        for (platz, laenge) in [(4, 72), (6, 48), (2, 48)] {
            let mut v = grundform();
            v[platz].2 = laenge;
            assert_eq!(erkenne(&klaenge(&v)), Linien::default());
        }
    }

    #[test]
    fn figurton_der_den_platz_nicht_fuellt_belegt_nichts() {
        for platz in [4, 6] {
            let mut v = grundform();
            v[platz].2 = 12;
            assert_eq!(erkenne(&klaenge(&v)), Linien::default());
        }
    }

    #[test]
    fn nur_ein_figurton_wird_an_den_einsaetzen_der_linie_geteilt() {
        let l = Linien {
            toene: BTreeSet::from([3]),
            einsaetze: BTreeSet::from([(1, 48), (1, 72)]),
            ..Linien::default()
        };
        assert_eq!(l.anteile(4, 1, 48..96), vec![48..72, 72..96]);
        assert_eq!(l.anteile(4, 2, 48..96), vec![48..96]);
        assert_eq!(l.anteile(3, 1, 48..96), vec![48..96]);
        assert_eq!(l.anteile(4, 1, 72..96), vec![72..96]);
    }

    /// Linientöne klingen in den nächsten, höheren Linienton hinein.
    #[test]
    fn ineinander_klingende_linie_wird_einstimmig_geschrieben() {
        let mut v = grundform();
        v[3].2 = 48;
        let l = erkenne(&klaenge(&v));
        assert_eq!(l.toene, BTreeSet::from([3, 5]));
        assert_eq!(l.enden, BTreeMap::from([(3, 72)]));
        let mut fest = klaenge(&v);
        fest[3].fest = true;
        assert_eq!(erkenne(&fest).enden, BTreeMap::new());
    }

    #[test]
    fn ueber_tieferem_nachfolger_gehaltener_ton_wird_nicht_gekuerzt() {
        let mut v = grundform();
        v[3].2 = 48;
        v[5].3 = 71;
        assert_eq!(erkenne(&klaenge(&v)).enden, BTreeMap::new());
    }

    #[test]
    fn ohne_beide_raender_wird_nichts_gekuerzt() {
        let mut v = grundform();
        v[3].2 = 48;
        for teil in [&v[3..], &v[..7]] {
            assert_eq!(erkenne(&klaenge(teil)).enden, BTreeMap::new());
        }
    }

    #[test]
    fn unter_der_figur_entsteht_keine_neue_stimme() {
        let gespiegelt: Vec<_> = grundform()
            .into_iter()
            .map(|(s, a, l, p)| (3 - s, a, l, 120 - p))
            .collect();
        assert_eq!(erkenne(&klaenge(&gespiegelt)), Linien::default());
    }

    #[test]
    fn lage_und_tempo_aendern_nichts() {
        for (zeit, hoehe, faktor) in [(480, 0, 1), (0, 11, 2), (96, -7, 3)] {
            let v: Vec<_> = grundform()
                .into_iter()
                .map(|(s, a, l, p)| (s, zeit + a * faktor, l * faktor, p + hoehe))
                .collect();
            assert_eq!(erkenne(&klaenge(&v)).toene, BTreeSet::from([3, 5]));
        }
    }

    #[test]
    fn ohne_beleg_auf_beiden_seiten_bleibt_der_akkord() {
        let ganz = grundform();
        assert_eq!(erkenne(&klaenge(&ganz[..7])), Linien::default());
        assert_eq!(erkenne(&klaenge(&ganz[3..])), Linien::default());
    }

    #[test]
    fn figur_mit_anderem_raster_belegt_nichts() {
        // Punktierte Begleitung unter der gehaltenen Stimme, danach gemeinsame Achtel.
        let v = [
            (2, 0, 96, 64),
            (2, 0, 72, 57),
            (2, 72, 24, 59),
            (2, 96, 48, 64),
            (2, 96, 48, 57),
            (2, 144, 96, 64),
            (2, 144, 72, 57),
            (2, 216, 24, 59),
        ];
        assert_eq!(erkenne(&klaenge(&v)), Linien::default());
    }

    #[test]
    fn verlorener_ton_verhindert_die_trennung() {
        let mut v = grundform();
        v.push((1, 24, 24, 62)); // zweiter Figurton vor der Grenze, im Stapel fehlt er
        assert_eq!(erkenne(&klaenge(&v)), Linien::default());
    }

    #[test]
    fn begleitung_der_anderen_hand_zaehlt_nur_beim_systemwechsel() {
        let mut v = grundform();
        v[2].0 = 2; // Figurton steht im anderen System und fehlt dort danach
        assert_eq!(erkenne(&klaenge(&v)).toene, BTreeSet::from([3, 5]));
        v.push((2, 48, 24, 48)); // die andere Hand spielt selbst weiter
        assert_eq!(erkenne(&klaenge(&v)), Linien::default());
    }

    #[test]
    fn unabhaengige_wiederholung_bleibt_lokal() {
        let mut v = grundform();
        let n = v.len();
        v.extend(
            grundform()
                .into_iter()
                .map(|(s, t, d, h)| (s, t + 240, d, h - 3)),
        );
        let l = erkenne(&klaenge(&v));
        assert_eq!(l.toene, BTreeSet::from([3, 5, n + 3, n + 5]));
    }

    #[test]
    fn einklang_an_der_grenze_laesst_die_ganze_kette_ungeteilt() {
        let mut v = grundform();
        v[6].3 = v[5].3;
        assert_eq!(erkenne(&klaenge(&v)), Linien::default());
        v.swap(5, 6);
        assert_eq!(erkenne(&klaenge(&v)), Linien::default());
    }
}
