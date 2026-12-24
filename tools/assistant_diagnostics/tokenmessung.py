"""Measure accepted EtuSchlopf exports locally. Python 3.10+, tiktoken, optional PyMuPDF."""
import argparse
import hashlib
import json
from pathlib import Path
import re
from zipfile import ZipFile

import tiktoken


def check(ok, reason):
    if not ok:
        raise ValueError(reason)


def validate(z):
    names = z.namelist()
    check(len(names) == len(set(names)), "Doppelte ZIP-Einträge")
    life = z.read("take_lifecycle_handover.txt").decode("utf-8-sig")
    fields = dict(line.split("=", 1) for line in life.splitlines() if "=" in line)
    rev = "r" + fields["take_revision"]
    sha = fields["candidate_sha256"]
    check(re.fullmatch("[0-9a-f]{64}", sha) and fields["canonical_verdict"] == "accepted",
          "Kein angenommener Take")
    name = f"accepted-{rev}-{sha}.txt"
    data = z.read(name)
    check(hashlib.sha256(data).hexdigest() == fields["acceptance_sha256"]
          and len(data) == int(fields["acceptance_bytes"]), "Abweichender Übernahmebeleg")
    receipt = data.decode("utf-8-sig")
    check(f"accepted_zip_sha256={sha}" in receipt.splitlines()
          and f"take_revision={rev[1:]}" in receipt.splitlines(), "Falsche Revision")
    return rev, life, receipt


def measure(z, enc, replay=None):
    rev, life, receipt = validate(z)
    def count(s):
        return len(enc.encode_ordinary(s))
    def get(name):
        data = (Path(replay) / rev / name).read_bytes() if replay else z.read(name)
        return data.decode("utf-8-sig")
    delta = get("assistant_delta.json")
    causes = get("assistant_causes.json")
    d = json.loads(delta)
    check(d.get("source") == rev and d.get("schema") in (1, 2), "Unvollständiger Kurzbericht")
    check(d["total"] == sum(d["findings"].values())
          == sum(v[0] for v in json.loads(causes)["groups"].values()), "Abweichende Befundsumme")
    debug = get("assistant_debug.json") if d["schema"] == 2 else ""
    if debug:
        check(json.loads(debug)["source"] == rev, "Falscher Entwicklerbericht")
    shared = count(life) + count(receipt)
    total = shared + count(delta)
    return dict(revision=rev, schema=d["schema"], encoding=enc.name, kurz=count(delta),
                belege=shared, gesamt=total, unter_1000=total < 1000, ursachen_extra=count(causes),
                entwicklung_extra=count(debug), voll=shared+count(z.read("assistant_handoff_latest.txt").decode("utf-8-sig")))


def pixels(before, after):
    import fitz
    def names(z):
        return {n for n in z.namelist() if n.lower().endswith(".pdf")}
    check(names(before) == names(after) and names(after), "PDF-Dateisatz abweichend oder leer")
    result = dict(dpi=144, seiten=0, abweichend=[])
    for name in sorted(names(after)):
        with fitz.open(stream=before.read(name), filetype="pdf") as a, fitz.open(
                stream=after.read(name), filetype="pdf") as b:
            if len(a) != len(b):
                result["abweichend"].append([name, "Seitenzahl", len(a), len(b)])
            for i, (x, y) in enumerate(zip(a, b), 1):
                result["seiten"] += 1
                if x.rect != y.rect or x.get_pixmap(dpi=144).samples != y.get_pixmap(dpi=144).samples:
                    result["abweichend"].append([name, i])
    return result


def brief(z, enc):
    """Validate original evidence locally before emitting the routine read set."""
    metrics = measure(z, enc)
    rev, life, receipt = validate(z)
    pairs = [line.split("=", 1) for line in life.splitlines() if "=" in line]
    fields = dict(pairs)
    check(len(pairs) == len(fields) and fields["schema"] == "1", "Lebenszyklus mehrdeutig")
    for key, filename in [
        ("acceptance_evidence_metadata", "take_acceptance_evidence_metadata.txt"),
        ("candidate_intent", "take_acceptance_candidate_intent.txt"),
        ("semantic_effect_snapshot", "take_acceptance_semantic_effect_snapshot.tsv"),
    ]:
        data = z.read(filename)
        check(len(data) == int(fields[key+"_bytes"])
              and hashlib.sha256(data).hexdigest() == fields[key+"_sha256"], filename)
    sha = fields["candidate_sha256"]
    check("verdict=accepted" in z.read("take_acceptance_evidence_metadata.txt").decode().splitlines(),
          "Unklare Übernahme")
    if "EXPORT_PROFILE.txt" in z.namelist():
        profile = z.read("EXPORT_PROFILE.txt").decode().splitlines()
        check("profile=standard" in profile, "Finalen Standardexport verwenden")
        check("source=embedded" in profile or
              f"source=sha256:{sha} + source_snapshot/Cargo.lock if present" in profile,
              "Falscher Bezugsstand")
    delta = z.read("assistant_delta.json").decode("utf-8-sig")
    out = f"{rev} accepted sha256={sha} evidence=verified delta=advisory\n{delta}"
    return out, metrics["gesamt"], len(enc.encode_ordinary(out))


def rollback(z):
    """Check linked records. Console text is a hint only."""
    names = z.namelist()
    check(len(names) == len(set(names)) and "take_lifecycle_handover.txt" not in names,
          "Mehrdeutige Belege")

    def fields(name):
        lines = z.read(name).decode("utf-8-sig").splitlines()
        pairs = [line.split("=", 1) for line in lines]
        result = dict(pairs)
        check(len(result) == len(lines), name)
        return result

    h = fields("take_failure_handover.txt")
    check(h["schema"] == "1" and h["transaction_state"] == "rolled_back"
          and h["canonical_verdict"] == "rejected" and h["authority"] == "none"
          and h["projection_only"] == "true", "Keine eindeutige Rücknahme")
    for key, name in [
        ("canonical_rejection_metadata", "canonical_rejection_metadata.txt"),
        ("canonical_rejection_reason", "canonical_rejection_reason.txt"),
        ("canonical_rejection_snapshot", "canonical_rejection_semantic_effect_snapshot.tsv"),
        ("canonical_rejection_intent", "canonical_rejection_candidate_intent.txt"),
        ("parent_acceptance_record", "canonical_parent_acceptance.txt"),
        ("source_snapshot_archive", "source_snapshot/EtuSchlopf_failure_parent_source.zip"),
    ]:
        check(hashlib.sha256(z.read(name)).hexdigest() == h[key+"_sha256"], name)
    bad = fields("canonical_rejection_metadata.txt")
    old = fields("canonical_parent_acceptance.txt")
    rev, parent = h["take_revision"], h["parent_acceptance_revision"]
    check(all(re.fullmatch("[0-9]+", v) for v in (rev, parent))
          and all(re.fullmatch("[a-f0-9]{64}", h[k]) for k in
                  ("candidate_sha256", "parent_acceptance_sha256"))
          and bad["schema"] == old["schema"] == "2" and bad["verdict"] == "rejected"
          and bad["zip_sha256"] == h["candidate_sha256"] and bad["take_revision"] == rev
          and bad["rejection_stage"] == h["canonical_rejection_stage"]
          and old["take_revision"] == parent and h["parent_revision"] == "r"+parent
          and old["accepted_zip_sha256"] == h["parent_acceptance_sha256"], "Stand widersprüchlich")
    out = f"r{rev} rejected rolled_back parent=r{parent} sha256={old['accepted_zip_sha256']}"
    if h["child_console_included"] == "true":
        log = z.read("take_failure_child_console.txt")
        if b"Druckfehler Some(-1073741819)" in log or b"SourcePlanPrint: MuseScore 0xC0000005" in log:
            out += " console_hint=0xC0000005"
    return out


def open_items(z, enc):
    """Use only the current run. Never count resolved observations as defects."""
    status = brief(z, enc)[0].splitlines()[0]
    delta = json.loads(z.read("assistant_delta.json").decode("utf-8-sig"))
    counts, groups, dependent = {}, {}, 0
    for line in z.read("corpus_emergence.result.txt").decode("utf-8-sig").splitlines():
        row = line.split("\t")
        if row[0] != "Satzbefund":
            continue
        check(len(row) >= 9 and row[3] in ("Sperre", "Folge"), "Unklares Befundformat")
        if row[3] == "Folge":
            dependent += 1
            continue
        _, piece, stage, _, bar, event, kind, _, _ = row[:9]
        counts[kind] = counts.get(kind, 0) + 1
        item = groups.setdefault(piece, {})
        item[kind] = item.get(kind, 0) + 1
        if kind == "Balkengruppe":
            slot = f"{stage}/{bar}/{event}"
            places = item.setdefault("Balken_Stufe_Takt_Ereignis", {})
            places[slot] = places.get(slot, 0) + 1
    check(dependent == delta["dependent"] and counts == delta["findings"] and sum(counts.values()) == delta["total"],
          "Befunde und Zusammenfassung widersprechen sich")
    return status + "\n" + json.dumps(groups, ensure_ascii=False, sort_keys=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exports", type=Path, nargs="*")
    parser.add_argument("--pdf", action="store_true", help="Bildvergleich aufeinanderfolgender Exporte")
    parser.add_argument("--replay", type=Path, help="Ordner mit den je Revision neu erzeugten Berichten")
    parser.add_argument("--kurz", action="store_true", help="Nur lokal geprüften Kurzstatus ausgeben")
    parser.add_argument("--offen", action="store_true", help="Offene Satzbefunde je Stück ausgeben")
    args = parser.parse_args()
    check(not args.offen or not (args.kurz or args.replay or args.pdf), "Befunde separat aufrufen")
    check(not args.kurz or not (args.replay or args.pdf), "Kurzstatus separat aufrufen")
    paths = args.exports or sorted(Path.cwd().glob("assistant_export_latest*.zip"))
    check(paths, "Export-ZIP fehlt")
    if args.pdf:
        check(len(paths) >= 2, "Für den Bildvergleich mindestens zwei Exporte angeben")
    enc = tiktoken.get_encoding("o200k_base")
    for i, path in enumerate(paths):
        with ZipFile(path) as z:
            if args.offen:
                print(open_items(z, enc))
                continue
            if args.kurz:
                print(rollback(z) if "take_failure_handover.txt" in z.namelist() else brief(z, enc)[0])
                continue
            m = measure(z, enc, args.replay)
            if "EXPORT_PROFILE.txt" in z.namelist():
                _, vorher, nachher = brief(z, enc)
                m.update(zip_bytes=path.stat().st_size, kurz_geprueft=nachher,
                         ersparnis_kurz=vorher-nachher)
            if args.replay:
                old = measure(z, enc)
                m["alt"] = old["gesamt"]
                m["gespart"] = old["gesamt"] - m["gesamt"]
                m["prozent"] = round(100 * m["gespart"] / m["alt"], 2)
                m["alt_ursachen_extra"] = old["ursachen_extra"]
            if args.pdf and i:
                with ZipFile(paths[i-1]) as prior:
                    m["bildvergleich"] = pixels(prior, z)
            print(json.dumps(m, ensure_ascii=False))


if __name__ == "__main__":
    main()
