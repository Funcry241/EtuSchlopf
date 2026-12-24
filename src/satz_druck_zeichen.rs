//! Independent receipts for the previously open ink obligations.
//! Geometry, full-page collisions and glyph identity are still checked separately.
use super::*;

fn close(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-8
}
fn stem(scene: &Scene, id: Id) -> Result<(Point, Point, f64)> {
    let mut stems = scene
        .pages
        .iter()
        .flat_map(|x| &x.paths)
        .filter_map(|path| {
            let w = path.stroke_sp?;
            let [Command::Move(a), Command::Line(b)] = path.commands.as_slice() else {
                return None;
            };
            (path.owners == [id]
                && !path.fill
                && w > 0.
                && w < 0.25
                && a.x == b.x
                && (a.y - b.y).abs() > 1.)
                .then_some((*a, *b, w))
        });
    let pair = stems.next().with_context(|| format!("stem {id}"))?;
    ensure!(stems.next().is_none(), "ambiguous stem");
    Ok(pair)
}
pub(super) fn hooks(p: &Plan, scene: &Scene, todo: &mut Vec<String>) -> Result<()> {
    let xml = roxmltree::Document::parse_with_options(
        &p.print_xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )?;
    let notes = xml
        .descendants()
        .filter(|x| x.has_tag_name("note"))
        .collect::<Vec<_>>();
    for link in &p.links {
        let LinkKind::Other(k) = &link.kind else {
            continue;
        };
        let Some(tag) = k.strip_prefix("hook:") else {
            continue;
        };
        let (level, side) = tag.split_once(':').context("hook")?;
        let n = level.parse::<u8>()?;
        let &[id] = link.events.as_slice() else {
            bail!("hook owner")
        };
        let idx = p
            .events
            .iter()
            .find(|e| e.id == id && e.visible && e.chord.is_none())
            .and_then(|e| e.print_note)
            .context("hook index")?;
        let expected = format!("{side} hook");
        let mut beams = notes
            .get(idx)
            .context("hook note")?
            .children()
            .filter(|x| x.has_tag_name("beam") && x.attribute("number") == Some(level));
        let explicit=beams.next();
        let inferred=explicit.is_none() && n==2 && side=="backward" && p.master_xml==p.print_xml
            && crate::z1::projection::dotted_hooks(p).map_err(error)?.contains(&id);
        ensure!(n>1 && (inferred || explicit.and_then(|x|x.text())==Some(&expected))
            && beams.next().is_none(),"hook text");
        let mut parents = p
            .links
            .iter()
            .filter(|g| g.kind == LinkKind::Beam(1) && g.events.contains(&id));
        let group = parents.next().context("hook beam")?;
        ensure!(parents.next().is_none(), "hook parent");
        if inferred{
            let [left,centre,right]=group.events.as_slice() else{bail!("implicit hook parent")};
            ensure!(*centre==id,"implicit hook position");
            let mut lengths=Vec::new();
            for member in [left,centre,right]{
                let pos=p.events.iter().find(|e|e.id==*member).and_then(|e|e.print_note).context("member")?;
                let note=notes.get(pos).context("unbound hook note")?;
                let d=note.children().find(|c|c.has_tag_name("duration")).and_then(|v|v.text()).context("duration")?.parse::<u64>()?;
                lengths.push(u128::from(d));
            }
            ensure!(lengths[1]>0 && lengths[0]==3*lengths[1] && lengths[2]==2*lengths[1],"hook time");
        }
        let step = match side {
            "forward" => 1,
            "backward" => -1,
            _ => bail!("hook side"),
        };
        let other = group
            .events
            .iter()
            .position(|v| *v == id)
            .and_then(|j| j.checked_add_signed(step))
            .and_then(|j| group.events.get(j))
            .context("hook neighbour")?;
        let (base, t, _) = stem(scene, id)?;
        let (_, u, _) = stem(scene, *other)?;
        let dx = u.x - t.x;
        let sign = (base.y - t.y).signum();
        let y = t.y + sign * 0.75 * f64::from(n - 1);
        let z = y + (u.y - t.y) / dx.abs();
        let mut ink = scene
            .pages
            .iter()
            .flat_map(|x| &x.paths)
            .filter(|x| x.link == Some(link.id));
        let band = ink.next().context("missing hook")?;
        ensure!(
            ink.next().is_none()
                && band.fill
                && band.owners == [id]
                && dx * step as f64 > 1.
                && (base.y - y) * sign >= 1. - 1e-8,
            "hook contour"
        );
        let [
            Command::Move(a),
            Command::Line(b),
            Command::Line(c),
            Command::Line(d),
            Command::Close,
        ] = band.commands.as_slice()
        else {
            bail!("hook shape")
        };
        ensure!(
            a.x == t.x
                && d.x == a.x
                && b.x == t.x + dx.signum()
                && c.x == b.x
                && close(a.y, y - 0.25)
                && close(b.y, z - 0.25)
                && close(c.y, z + 0.25)
                && close(d.y, y + 0.25),
            "hook geometry"
        );
        if !inferred{remove(todo, &format!("Balkenhaken {idx}"))?;}
    }
    Ok(())
}

pub(super) fn chords(p: &Plan, scene: &Scene, todo: &mut Vec<String>) -> Result<()> {
    for msg in todo.clone() {
        let Some(pair) = msg.strip_prefix("Überdeckung ") else {
            continue;
        };
        let (x, y) = pair.split_once(" / ").context("contact")?;
        let event = |key: &str| -> Result<&Event> {
            let id = key.parse::<Id>()?;
            p.events
                .iter()
                .find(|e| e.id == id && e.visible && matches!(e.kind, EventKind::Head { .. }))
                .context("chord ink")
        };
        let (a, b) = (event(x)?, event(y)?);
        let root = a.chord.unwrap_or(a.id);
        ensure!(
            root == b.chord.unwrap_or(b.id)
                && a.id != b.id
                && a.heads.iter().all(|h| !b.heads.contains(h)),
            "foreign {msg}"
        );
        let anchor = |id| {
            scene
                .layout
                .anchors
                .iter()
                .find(|u| u.event == id)
                .context("note anchor")
        };
        let (u, v) = (anchor(a.id)?, anchor(b.id)?);
        let (base, tip, w) = stem(scene, root)?;
        let (dx, dy) = ((u.point.x - v.point.x).abs(), (u.point.y - v.point.y).abs());
        let lo = u.point.x.min(v.point.x);
        let hi = u.point.x.max(v.point.x);
        // The stem enters the extreme head 0.168 spaces from its centre.
        let second = close(dy, 0.5) && (1.0..=1.5).contains(&dx) && close(base.x, hi + w / 2.);
        let third = close(dx, 0.) && close(dy, 1.) && (base.x - lo).abs() < 1.5;
        ensure!(
            u.system == v.system
                && (second || third)
                && [u.point.y, v.point.y]
                    .iter()
                    .all(|y| base.y.min(tip.y) - 0.168 - 1e-8 <= *y
                        && *y <= base.y.max(tip.y) + 0.168 + 1e-8),
            "chord {msg} dx={dx} dy={dy} x={lo}..{hi} stem={base:?}..{tip:?}"
        );
        remove(todo, &msg)?;
    }
    Ok(())
}
pub(super) fn silent_anchor(p: &Plan, scene: &Scene, e: &Event, blank_key: bool) -> Result<()> {
    ensure!(
        !scene
            .pages
            .iter()
            .flat_map(|x| &x.paths)
            .any(|x| x.owners == [e.id]),
        "unexpected ink"
    );
    if blank_key {
        let previous = p
            .events
            .iter()
            .take_while(|x| x.id != e.id)
            .filter_map(|x| match &x.kind {
                EventKind::Key(v) if x.staff == e.staff => Some(v),
                _ => None,
            })
            .last();
        ensure!(previous.is_none_or(|v| v == "0"), "key cancellation");
    } else {
        ensure!(
            p.links
                .iter()
                .filter(|g| matches!(g.kind, LinkKind::Octave(_))
                    && g.events.len() > 2
                    && g.events[1..g.events.len() - 1].contains(&e.id))
                .count()
                == 1,
            "missing continuation"
        );
    }
    Ok(())
}

pub(super) fn octave(p: &Plan, scene: &Scene, e: &Event) -> Result<()> {
    let anchor = |id| {
        scene
            .layout
            .anchors
            .iter()
            .find(|x| x.event == id)
            .context("octave anchor")
    };
    let g = p
        .links
        .iter()
        .find(|g| {
            matches!(g.kind, LinkKind::Octave(_))
                && g.events.len() >= 2
                && g.events.last() == Some(&e.id)
        })
        .context("octave span")?;
    let LinkKind::Octave(delta) = g.kind else {
        bail!("octave")
    };
    let (first, last) = (anchor(g.events[0])?, anchor(e.id)?);
    let lane = usize::from(e.staff.checked_sub(1).context("staff")?);
    let systems = &scene.layout.systems;
    let mid = |i: usize| {
        systems
            .get(i)
            .and_then(|s| s.staff_mid_y.get(lane))
            .copied()
            .context("octave staff")
    };
    let dy = first.point.y - mid(first.system)?;
    let mut ink = scene
        .pages
        .iter()
        .enumerate()
        .flat_map(|(page, x)| {
            x.paths
                .iter()
                .filter(|r| r.link == Some(g.id))
                .map(move |r| (page, r))
        })
        .collect::<Vec<_>>();
    ensure!(
        first.system <= last.system
            && ink.len() == last.system - first.system + 1
            && close(last.point.y, mid(last.system)? + dy),
        "octave count"
    );
    for (i, sys) in systems
        .iter()
        .enumerate()
        .take(last.system + 1)
        .skip(first.system)
    {
        let y = mid(i)? + dy;
        let j = ink
            .iter()
            .position(|(page, r)| {
                *page == sys.page
                    && matches!(r.commands.first(),Some(Command::Move(u)) if close(u.y,y))
            })
            .context("octave segment")?;
        let (_, r) = ink.swap_remove(j);
        ensure!(
            !r.fill && r.stroke_sp == Some(0.1) && r.owners == g.events,
            "octave path"
        );
        let mut cmds = r.commands.as_slice();
        if i == last.system {
            let (body, hook) = cmds.split_at(cmds.len().checked_sub(2).context("missing end")?);
            ensure!(
                matches!(hook,[Command::Move(u),Command::Line(v)] if u.x==last.point.x && close(u.y,y) && u.x==v.x && close(v.y,y+f64::from(delta.signum()))),
                "octave hook"
            );
            cmds = body;
        }
        let mut x = if i == first.system {
            first.point.x
        } else {
            let Some(Command::Move(start))=cmds.first() else {bail!("missing octave repeat")};
            // First pen position is the upper tip, not the left edge of '('.
            let (prefix,after)=crate::z3::octave_prefix(delta,start.x-3.*0.078,y);
            ensure!(start.x>sys.bounds.left && cmds.len()>prefix.len() &&
                cmds.iter().zip(&prefix).all(|(a,b)| match (a,b) {
                    (Command::Move(u),Command::Move(v)) | (Command::Line(u),Command::Line(v)) =>
                        close(u.x,v.x) && close(u.y,v.y),
                    _=>false,
                }),"octave repeat");
            cmds=&cmds[prefix.len()..];
            after-0.01
        };
        let right = if i == last.system {
            last.point.x
        } else {
            sys.bounds.right
        };
        ensure!(
            !cmds.is_empty() && cmds.len().is_multiple_of(2),
            "missing dashes"
        );
        for pair in cmds.as_chunks::<2>().0 {
            let [Command::Move(u), Command::Line(v)] = pair else {
                bail!("octave dash")
            };
            ensure!(
                x < u.x
                    && u.x < v.x
                    && v.x <= right
                    && v.x - u.x <= 0.65 + 1e-8
                    && close(u.y, y)
                    && v.y == u.y,
                "dash sequence"
            );
            x = v.x;
        }
    }
    Ok(())
}
