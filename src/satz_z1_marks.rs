use super::*;
type Lane = (u8, String);
struct OctaveMark {
    staff: u8,
    at: i64,
    id: Id,
    number: u8,
    voice: String,
    size: u8,
    action: String,
    label: Option<String>,
}
struct Shift {
    number: u8,
    voice: String,
    size: u8,
    delta: i8,
    last: i64,
    events: Vec<Id>,
}
#[derive(Default)]
pub(super) struct Marks {
    certified: groups::Edges,
    beams: Map<(Lane, bool, u8), Vec<Id>>,
    // Audit only. A damaged suffix can still exhibit a fresh time error
    // but must never contribute an edge, a group or a permission.
    broken: Map<(Lane, bool, u8), Id>,
    ties: Map<(Lane, u8), Id>,
    slurs: Map<u8, Vec<Id>>,
    octave_marks: Vec<OctaveMark>,
    tuplets: Map<(Lane, u8), (u32, u32, Vec<Id>)>,
}
fn number(n: Node<'_, '_>) -> Outcome<u8> {
    let x = num(n.attribute("number").unwrap_or("1"))?;
    require(x > 0, "zero number")?;
    Ok(x)
}
impl Marks {
    pub(super) fn new(certified: groups::Edges) -> Self {
        Self {
            certified,
            ..Self::default()
        }
    }
    pub(super) fn finish(mut self, out: &mut Score) -> Outcome<()> {
        self.connect_octaves(out)?;
        require(
            self.certified.is_empty()
                && self.beams.is_empty()
                && self.ties.is_empty()
                && self.slurs.is_empty()
                && self.tuplets.is_empty(),
            "open group at end",
        )
    }
    pub(super) fn direction(
        &mut self,
        n: Node<'_, '_>,
        st: u8,
        at: i64,
        add: &mut impl FnMut(u8, String, EventKind, bool) -> Outcome<Id>,
    ) -> Outcome<()> {
        fields(n, "direction-type staff voice")?;
        require(visible(n)?, "hidden direction")?;
        let v = one(n, "voice")?
            .map(leaf)
            .transpose()?
            .unwrap_or("")
            .to_owned();
        let mut word = None;
        let mut shift = None;
        for dt in n.children().filter(|x| x.has_tag_name("direction-type")) {
            fields(dt, "words octave-shift")?;
            for c in dt.children().filter(Node::is_element) {
                require(visible(c)?, "hidden mark")?;
                if c.has_tag_name("words") {
                    require(word.replace(c).is_none(), "duplicate text")?
                } else {
                    require(shift.replace(c).is_none(), "duplicate shift")?
                }
            }
        }
        let label = word.map(leaf).transpose()?;
        let Some(s) = shift else {
            let t = label.ok_or_else(|| bad("empty direction"))?;
            require(
                !["8va", "8vb", "15ma", "15mb"]
                    .iter()
                    .any(|a| t.to_lowercase().contains(a)),
                "octave word without continuation",
            )?;
            add(st, v, EventKind::Text(t.into()), true)?;
            return Ok(());
        };
        let number = number(s)?;
        let size = num(s.attribute("size").unwrap_or("8"))?;
        require(matches!(size, 8 | 15), "octave size")?;
        let typ = s.attribute("type").ok_or_else(|| bad("octave type"))?;
        let label_kind = if matches!(typ, "up" | "down") {
            "start"
        } else {
            typ
        };
        let id = add(
            st,
            v.clone(),
            EventKind::Other(format!("octave:{label_kind}")),
            true,
        )?;
        if let Some(t) = label {
            require(
                typ == "continue" && word.and_then(|w| w.attribute("font-style")) == Some("italic"),
                "octave text mismatch",
            )?;
            add(st, v.clone(), EventKind::Text(t.into()), true)?;
        }
        self.octave_marks.push(OctaveMark {
            staff: st,
            at,
            id,
            number,
            voice: v,
            size,
            action: typ.into(),
            label: label.map(str::to_owned),
        });
        Ok(())
    }

    fn connect_octaves(&mut self, out: &mut Score) -> Outcome<()> {
        // A backup may put an earlier endpoint in a later XML voice.
        // Preserve the original events and their ranges. Only pair in score time.
        self.octave_marks.sort_by_key(|m| m.at);
        let mut shifts = Map::<u8, Shift>::new();
        for m in &self.octave_marks {
            let OctaveMark {
                staff,
                at,
                id,
                number,
                voice,
                size,
                action,
                label,
            } = m;
            match action.as_str() {
                "up" | "down" => {
                    let mag = if *size == 8 { 12 } else { 24 };
                    require(!shifts.contains_key(staff), "overlapping octave start")?;
                    shifts.insert(
                        *staff,
                        Shift {
                            number: *number,
                            voice: voice.clone(),
                            size: *size,
                            delta: if action == "down" { mag } else { -mag },
                            last: *at,
                            events: vec![*id],
                        },
                    );
                }
                "continue" | "stop" => {
                    let mut open = shifts.remove(staff).ok_or_else(|| bad("orphan octave"))?;
                    require(
                        open.number == *number
                            && open.size == *size
                            && open.voice == *voice
                            && *at > open.last,
                        "octave scope/time",
                    )?;
                    open.events.push(*id);
                    open.last = *at;
                    if let Some(t) = label {
                        let expected = match open.delta {
                            12 => "8va",
                            -12 => "8vb",
                            24 => "15ma",
                            _ => "15mb",
                        };
                        require(t == expected, "octave text mismatch")?;
                    }
                    if action == "continue" {
                        shifts.insert(*staff, open);
                    } else {
                        out.connect(LinkKind::Octave(open.delta), open.events)
                    }
                }
                _ => return Err(bad("octave action")),
            }
        }
        require(shifts.is_empty(), "open octave at end")
    }
    pub(super) fn note(
        &mut self,
        n: Node<'_, '_>,
        id: Id,
        grace: bool,
        clock_only: bool,
        mut audit: Option<&mut read::readings::Local>,
        out: &mut Score,
    ) -> Outcome<()> {
        let e = out.event(id);
        let lane = (e.staff, e.voice.clone());
        let host = e.chord;
        let rest = e.kind == EventKind::Rest;
        let ties = |parent: Node<'_, '_>, name: &str| -> Outcome<(bool, bool)> {
            let mut types = Set::new();
            for tie in parent.children().filter(|c| c.has_tag_name(name)) {
                let t = tie.attribute("type").ok_or_else(|| bad("tie type"))?;
                require(
                    matches!(t, "start" | "stop") && types.insert(t) && visible(tie)?,
                    "tie multiplicity",
                )?;
            }
            Ok((types.contains("stop"), types.contains("start")))
        };
        let (stop, start) = ties(n, "tie")?;
        let notation = one(n, "notations")?;
        let drawn = if let Some(nn) = notation {
            fields(nn, "tied slur tuplet")?;
            ties(nn, "tied")?
        } else {
            (false, false)
        };
        require(drawn == (stop, start), "tie drawing differs")?;
        if stop || start {
            let EventKind::Head { midi, .. } = out.event(id).kind else {
                return Err(bad("rest tie"));
            };
            require(!grace, "grace tie")?;
            let key = (lane.clone(), midi);
            if stop {
                let p = self.ties.remove(&key).ok_or_else(|| bad("tie stop"))?;
                require(out.event(p).end == out.event(id).at, "tie gap")?;
                // Before octave-line display adjustment the written scale
                // step and alteration must survive the entire tie.
                require(
                    out.event(p).kind == out.event(id).kind,
                    "tie changed spelling",
                )?;
                out.connect(LinkKind::Tie, vec![p, id]);
            }
            if start {
                require(self.ties.insert(key, id).is_none(), "ambiguous unison tie")?
            }
        }
        if let Some(nn) = notation {
            for c in nn.children().filter(|x| x.has_tag_name("slur")) {
                let k = number(c)?;
                match c.attribute("type") {
                    Some("start") => {
                        require(self.slurs.insert(k, vec![id]).is_none(), "ambiguous slur")?
                    }
                    Some("continue") => self
                        .slurs
                        .get_mut(&k)
                        .ok_or_else(|| bad("slur continuation"))?
                        .push(id),
                    Some("stop") => {
                        let mut events = self.slurs.remove(&k).ok_or_else(|| bad("slur stop"))?;
                        events.push(id);
                        out.connect(LinkKind::Slur, events)
                    }
                    _ => return Err(bad("slur type")),
                }
            }
        }
        let tuple = notation.map(|nn| one(nn, "tuplet")).transpose()?.flatten();
        if let Some(r) = one(n, "time-modification")? {
            let a = num(val(r, "actual-notes")?)?;
            let b = num(val(r, "normal-notes")?)?;
            let key = (lane.clone(), tuple.map(number).transpose()?.unwrap_or(1));
            let action = tuple.and_then(|x| x.attribute("type"));
            if action == Some("start") {
                require(
                    self.tuplets.insert(key.clone(), (a, b, vec![])).is_none(),
                    "tuplet duplicate",
                )?
            }
            let (x, y, events) = self
                .tuplets
                .get_mut(&key)
                .ok_or_else(|| bad("tuplet start missing"))?;
            require(
                (*x, *y) == (a, b) && matches!(action, None | Some("start" | "stop")),
                "tuplet ratio",
            )?;
            events.push(id);
            if action == Some("stop") {
                let (_, _, events) = self
                    .tuplets
                    .remove(&key)
                    .ok_or_else(|| bad("tuplet stop"))?;
                out.connect(LinkKind::Tuplet(a, b), events);
            }
        } else {
            require(
                tuple.is_none() && !self.tuplets.keys().any(|(l, _)| l == &lane),
                "tuplet gap",
            )?
        }
        let mut levels = Map::new();
        for b in n.children().filter(|c| c.has_tag_name("beam")) {
            let level = number(b)?;
            require(
                level <= 8 && levels.insert(level, leaf(b)?).is_none() && !rest && host.is_none(),
                "unproven beam carrier",
            )?;
        }
        // Only the partial time reader stops here. It cannot issue a Plan.
        // Ties, tuplets, shape, slurs and octaves remain mandatory. The
        // independent full reader always checks beam membership and gaps.
        if clock_only {
            return Ok(());
        }
        if host.is_none() && !(rest && !grace && out.event(id).visible) {
            let missing = self
                .beams
                .keys()
                .filter(|(l, g, k)| l == &lane && *g == grace && !levels.contains_key(k))
                .cloned()
                .collect::<Vec<_>>();
            for key in missing {
                let Some(log) = audit.as_deref_mut() else {
                    return Err(bad("beam gap"));
                };
                let last = self.beams.remove(&key).and_then(|v| v.last().copied());
                log.beam(out, id, key.2, last, bad("beam gap"));
            }
            if !self.broken.is_empty() {
                self.broken
                    .retain(|(l, g, k), _| l != &lane || *g != grace || levels.contains_key(k));
            }
        }
        for (&level, &edge) in &levels {
            let key = (lane.clone(), grace, level);
            if let Some(log) = audit.as_deref_mut()
                && let Some(previous) = self.broken.remove(&key)
                && matches!(edge, "continue" | "end")
            {
                Self::hierarchy(level, edge, &levels)?;
                if groups::beam_rests(&out.events, out.event(previous), out.event(id)).is_none() {
                    log.beam(out, id, level, Some(previous), bad("beam time gap"));
                }
                if edge == "continue" {
                    self.broken.insert(key, id);
                }
                continue;
            }
            if let Err(why) = self.beam_edge(out, id, &key, edge, &levels) {
                let Some(log) = audit.as_deref_mut() else {
                    return Err(why);
                };
                if !matches!(&why,Stop::Unresolved(reason) if matches!(reason.as_str(),
                    "duplicate beam"|"missing beam start"|"beam time gap"|"hook context"))
                {
                    return Err(why);
                }
                let previous = self.beams.remove(&key).and_then(|v| v.last().copied());
                log.beam(out, id, level, previous, why);
                // Only an explicit start can open a fresh group.
                match edge {
                    "begin" => {
                        self.beams.insert(key, vec![id]);
                    }
                    "continue" => {
                        self.broken.insert(key, id);
                    }
                    _ => (),
                }
            }
        }
        Ok(())
    }

    pub(super) fn hierarchy(level: u8, edge: &str, levels: &Map<u8, &str>) -> Outcome<()> {
        require(
            level == 1 || levels.contains_key(&(level - 1)),
            "beam level gap",
        )?;
        if level > 1 {
            let parent = levels[&(level - 1)];
            require(
                match edge {
                    "begin" | "forward hook" => matches!(parent, "begin" | "continue"),
                    "continue" => parent == "continue",
                    "end" | "backward hook" => matches!(parent, "continue" | "end"),
                    _ => false,
                },
                "beam hierarchy",
            )?;
        }
        Ok(())
    }
    fn beam_edge(
        &mut self,
        out: &mut Score,
        id: Id,
        slot: &(Lane, bool, u8),
        edge: &str,
        levels: &Map<u8, &str>,
    ) -> Outcome<()> {
        let level = slot.2;
        require(
            level == 1 || levels.contains_key(&(level - 1)),
            "beam level gap",
        )?;
        let key = slot.clone();
        if let Some((action, events)) = self.certified.remove(&(id, level)) {
            require(
                edge == action && !self.beams.contains_key(&key),
                "beam evidence mismatch",
            )?;
            if !events.is_empty() {
                groups::checked_members(out, level, &events)?;
                out.connect(LinkKind::Beam(level), events);
            }
            return Ok(());
        }
        Self::hierarchy(level, edge, levels)?;
        match edge {
            "begin" => {
                // A duplicate must first be reported against the prior group.
                require(!self.beams.contains_key(&key), "duplicate beam")?;
                self.beams.insert(key, vec![id]);
            }
            "continue" | "end" => {
                let group = self
                    .beams
                    .get_mut(&key)
                    .ok_or_else(|| bad("missing beam start"))?;
                let previous = *group.last().ok_or_else(|| bad("beam"))?;
                groups::bind_pair(out, level, previous, id)?;
                group.push(id);
                if edge == "end" {
                    out.connect(
                        LinkKind::Beam(level),
                        self.beams.remove(&key).ok_or_else(|| bad("beam end"))?,
                    )
                }
            }
            "forward hook" | "backward hook" => {
                require(level > 1 && !self.beams.contains_key(&key), "hook context")?;
                let direction = if edge == "forward hook" {
                    "forward"
                } else {
                    "backward"
                };
                out.connect(
                    LinkKind::Other(format!("hook:{level}:{direction}")),
                    vec![id],
                );
            }
            _ => return Err(bad("beam action")),
        }
        Ok(())
    }
}
