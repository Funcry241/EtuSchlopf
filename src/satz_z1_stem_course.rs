//! Read a single master transition and the separate render ancestry.
//! These observations cannot create a projection or a print permission.
use super::*;

type Key = (Id, Id, Id, usize);
type Span = (usize, usize);
type Stem = Option<bool>;

fn direction(note: roxmltree::Node<'_, '_>) -> Outcome<Stem> {
    match one(note, "stem")? {
        None => Ok(None),
        Some(s) => match s.text().map(str::trim) {
            Some("up") => Ok(Some(true)),
            Some("down") => Ok(Some(false)),
            _ => Err(bad("ambiguous stem")),
        },
    }
}

fn indexed(s: &Snapshot<'_>) -> Outcome<Map<Key, (Span, Stem)>> {
    s.index()?;
    let doc = Document::parse(s.xml).map_err(|e| bad(e.to_string()))?;
    let mut by_byte = Map::new();
    for note in doc.descendants().filter(|n| n.has_tag_name("note")) {
        if one(note, "pitch")?.is_some() {
            by_byte.insert((note.range().start, note.range().end), direction(note)?);
        }
    }
    let mut out = Map::new();
    for h in &s.heads {
        let span = (h.bytes.start, h.bytes.end);
        let value = by_byte
            .remove(&span)
            .ok_or_else(|| bad("unidentified stem"))?;
        require(
            out.insert((h.source, h.attack, h.fragment, h.part), (span, value))
                .is_none(),
            "repeated head",
        )?;
    }
    require(by_byte.is_empty(), "unclaimed stem")?;
    Ok(out)
}

#[derive(Clone)]
pub struct MasterPass<'a> {
    input: &'a str,
    output: Option<std::sync::Arc<str>>,
    adopted: Map<Span, (bool, bool)>,
    changes: Map<Span, (bool, bool)>,
}

// The caller checks the preserving receipt before presenting the two
// actual writer documents. Every byte outside changed stem text is fixed.
pub fn observe<'a>(input: &'a str, written: &str) -> Outcome<MasterPass<'a>> {
    let mut changes = Map::new();
    let mut adopted = Map::new();
    if input != written {
        let left = Document::parse(input).map_err(|e| bad(e.to_string()))?;
        let right = Document::parse(written).map_err(|e| bad(e.to_string()))?;
        let mut next = right.descendants().filter(|n| n.has_tag_name("note"));
        let (mut i, mut j) = (0, 0);
        for a in left.descendants().filter(|n| n.has_tag_name("note")) {
            let b = next.next().ok_or_else(|| bad("lost head"))?;
            if direction(a)? == direction(b)? {
                continue;
            }
            let (Some(u), Some(v)) = (direction(a)?, direction(b)?) else {
                return Err(bad("stem insertion"));
            };
            let text = |n| -> Outcome<std::ops::Range<usize>> {
                let s = one(n, "stem")?.ok_or_else(|| bad("stem"))?;
                require(s.children().count() == 1, "mixed stem")?;
                s.first_child()
                    .filter(|x| x.is_text())
                    .map(|x| x.range())
                    .ok_or_else(|| bad("missing stem text"))
            };
            let (l, r) = (text(a)?, text(b)?);
            require(
                input[i..l.start] == written[j..r.start] && one(a, "pitch")?.is_some(),
                "foreign master change",
            )?;
            adopted.insert((b.range().start,b.range().end),(u,v));
            changes.insert((a.range().start, a.range().end), (u, v));
            (i, j) = (l.end, r.end);
        }
        require(
            next.next().is_none() && input[i..] == written[j..],
            "unclaimed master delta",
        )?;
    }
    Ok(MasterPass { input, output:(!changes.is_empty()).then(||written.into()), adopted, changes })
}

impl MasterPass<'_> {
    pub fn compare(self, stages: [&Snapshot<'_>; 3]) -> Outcome<(usize, Vec<String>)> {
        let [origin, master, render] = stages;
        self.check(origin, master, Some(render))
    }

    pub(in crate::z1) fn pair(&self, origin: &Snapshot<'_>, master: &Snapshot<'_>) -> bool {
        self.clone().check(origin, master, None).is_ok() || self.output_pair(origin, master).is_ok()
    }

    // A selected master carries the actual output stems to the scene.
    // Reconstruct the changed bytes from the original transformation
    // and account for every adopted span, even after voice serialisation.
    pub(in crate::z1) fn direct(&self,origin:&Snapshot<'_>,master:&Snapshot<'_>)->Outcome<()>{
        if self.changes.is_empty(){return self.clone().check(origin,master,None).map(|_|())}
        let written=self.output.as_deref().ok_or_else(||bad("missing adopted stems"))?;
        let verified=observe(self.input,written)?;
        require(verified.adopted==self.adopted && verified.changes==self.changes,"changed stem script")?;
        self.output_pair(origin,master)
    }

    // Voice serialization may have shifted every input byte
    // span. Bind changes from the opposite end of the actual writer instead.
    fn output_pair(&self,origin:&Snapshot<'_>,master:&Snapshot<'_>)->Outcome<()>{
        require(self.output.as_deref()==Some(master.xml),"different master bytes")?;
        let source=indexed(origin)?;
        let mut target=indexed(master)?;
        let mut remaining=self.adopted.clone();
        for (key,(_,prior)) in source {
            let (span,current)=target.remove(&key).ok_or_else(||bad("lost fragment"))?;
            if let Some((u,v))=remaining.remove(&span) {
                require((prior,current)==(Some(u),Some(v)),"unmatched output stem")?;
            }else{
                require(prior==current,"foreign stem change")?;
            }
        }
        require(remaining.is_empty() && target.is_empty(),"unbound output stem")
    }

    fn check(
        mut self,
        origin: &Snapshot<'_>,
        master: &Snapshot<'_>,
        render: Option<&Snapshot<'_>>,
    ) -> Outcome<(usize, Vec<String>)> {
        require(
            self.input == origin.xml || self.changes.is_empty(),
            "missing pre-master correspondence",
        )?;
        let source = indexed(origin)?;
        let mut mid = indexed(master)?;
        let mut end = render.map(indexed).transpose()?.unwrap_or_default();
        let mut rows = Vec::new();
        for (&(s, a, f, p), &(span, d)) in &source {
            let key = (s, a, f, p);
            let (_, m) = mid
                .remove(&key)
                .ok_or_else(|| bad("missing master stem key"))?;
            if render.is_some() {
                let (_, r) = end
                    .remove(&key)
                    .ok_or_else(|| bad("missing render stem key"))?;
                require(r == d, "separate render stem change")?;
            }
            if let Some((u, v)) = self.changes.remove(&span) {
                require(d == Some(u) && m == Some(v), "master stem not adopted")?;
                let name = |x| if x { "up" } else { "down" };
                if render.is_some() {
                    rows.push(format!("source={s} attack={a} fragment={f} part={p} origin={} master={} render={} owner=master_stems",name(u),name(v),name(u)));
                }
            } else {
                require(d == m, "unwitnessed master stem")?;
            }
        }
        require(
            self.changes.is_empty() && mid.is_empty() && end.is_empty(),
            "unconsumed stems",
        )?;
        Ok((source.len(), rows))
    }
}

pub(super) fn print_ancestry(origin: &Snapshot<'_>, print: &Snapshot<'_>) -> Outcome<()> {
    let first = indexed(origin)?;
    let last = indexed(print)?;
    require(
        first.len() == last.len()
            && first
                .iter()
                .all(|(k, (_, v))| last.get(k).is_some_and(|(_, w)| w == v)),
        "different print stem",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(xml: &str, offset: Id) -> Snapshot<'_> {
        let doc = Document::parse(xml).unwrap();
        let heads = doc
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .enumerate()
            .map(|(i, n)| {
                let id = offset + i as Id;
                HeadReceipt {
                    source: id,
                    attack: id + 5,
                    fragment: id + 10,
                    part: 0,
                    bytes: n.range(),
                }
            })
            .collect();
        Snapshot { xml, heads }
    }
    const UP: &str = "<note><pitch><step>D</step></pitch><stem>up</stem></note>";

    #[test]
    fn separate_render_branch_and_independent_heads() {
        for count in [1, 2, 4] {
            let before = format!("<measure>{}</measure>", UP.repeat(count));
            let after = before.replace(">up<", ">down<");
            let a = snapshot(&before, 20);
            let b = snapshot(&after, 20);
            let (n, rows) = observe(&before, &after)
                .unwrap()
                .compare([&a, &b, &a])
                .unwrap();
            assert_eq!((n, rows.len()), (count, count));
        }
    }

    #[test]
    fn shifted_input_needs_the_exact_adopted_output(){
        let input=format!("<measure>{UP}</measure>");
        let output=input.replace(">up<",">down<");
        let pass=observe(&input,&output).unwrap();
        let other=input.replace("<note>","<note><voice>2</voice>");
        let a=snapshot(&other,30);
        let b=snapshot(&output,30);
        assert!(pass.pair(&a,&b));
        assert!(pass.direct(&a,&b).is_ok());
        assert!(pass.direct(&a,&snapshot(&output,31)).is_err());
        assert!(pass.direct(&a,&snapshot(&format!(" {output}"),30)).is_err());
        assert!(pass.clone().compare([&a,&b,&a]).is_err());
        assert!(!pass.pair(&a,&snapshot(&output,31)));
        assert!(!pass.pair(&a,&snapshot(&format!(" {output}"),30)));
        assert!(!pass.pair(&snapshot(&output,30),&b));
    }

    #[test]
    fn changed_render_unadopted_or_foreign_must_remain_open() {
        let after = UP.replace(">up<", ">down<");
        let a = snapshot(UP, 10);
        let b = snapshot(&after, 10);
        let pass = || observe(UP, &after).unwrap();
        let mut shifted = a.clone();
        shifted.heads[0].bytes.end -= 1;
        for docs in [
            [&a, &b, &b],
            [&a, &a, &a],
            [&a, &b, &shifted],
            [&a, &snapshot(&after, 11), &a],
        ] {
            assert!(pass().compare(docs).is_err());
        }
        assert!(observe(UP, UP).unwrap().compare([&a, &b, &a]).is_err());
        assert!(observe(UP, &after.replace('D', "E")).is_err());
        assert!(observe(UP, &after.replace("<stem>down</stem>", "")).is_err());
    }
}
