//! Corpus preflight. Use the existing bounded project planner in isolated
//! output directories. Exit 77 identifies a stopped diagnostic child only.
//! No receipt or drawing is carried into the publishing process.
use super::{BatchProjectTask, CorpusExecutionPlan, batch_project_arguments};
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

#[path = "partition_proof.rs"]
pub(super) mod partition_proof;
#[path = "rest_account.rs"]
pub(super) mod rest_account;

const SCAN: &str = "ETUSCHLOPF_INTERNAL_SOURCE_CENSUS";
pub(super) const EXPECTED: &str = "ETUSCHLOPF_SOURCE_CENSUS_DIGEST";
const LINE: &str = "SourceCensusRow\t";
const END: &str = "SourceCensusEnd\t";
pub(super) const STOP: i32 = 77;

#[derive(Debug)]
pub(super) struct Finished;
impl std::fmt::Display for Finished {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Quellprüfung beendet, keine Veröffentlichung")
    }
}
impl std::error::Error for Finished {}

fn seal(inputs: [Option<&str>;3], decision: &str, rows: &[String]) -> String {
    let hashes = inputs.map(|s| s.map_or_else(|| "-".into(), |text| crate::sha256::hex(text.as_bytes())));
    crate::sha256::hex(format!("{hashes:?}\n{decision}\n{}",rows.join("\n")).as_bytes())
}

pub(super) fn observe(
    inputs: [Option<&str>;3], decision: &str, mut rows: Vec<String>,
    no_pdf: bool, prepared: bool, report: &mut String,
) -> Result<()> {
    if !prepared {
        if !rows.iter().any(|r| r.contains("\tSperre\t")) {
            rows.push(format!("Plan\tSperre\t-\t-\tPlanprüfung\tSatzplan\t{}",
                decision.replace(['\n','\r','\t']," ")));
        }
        let (phase, dependency) = if decision.contains("blocked Geometrie") {
            ("Drucknachweis","Geometrie")
        } else {
            ("Geometrie und Drucknachweis","Quellplan")
        };
        rows.push(format!("Plan\tFolge\t-\t-\t{phase}\tSatzplan\t{dependency} gesperrt"));
    }
    let digest = seal(inputs, decision, &rows);
    let status = if prepared { "vorbereitet" } else { "gesperrt" };
    let expected = std::env::var(EXPECTED).ok();
    let comparison = expected.as_deref().map_or("single",
        |h| if h == digest { "equal" } else { "different" });
    let text = rows.iter().map(|r| format!("{LINE}{r}\n")).collect::<String>();
    let summary = format!("{END}{digest}\t{status}\t{}\t{comparison}\tauthority=none\n",rows.len());
    report.push_str(&text);
    report.push_str(&summary);
    if no_pdf && std::env::var(SCAN).as_deref()==Ok("read") {
        eprint!("{text}{summary}");
        return Err(Finished.into());
    }
    eprint!("{summary}");
    Ok(())
}

#[derive(Default)]
pub(super) struct Ledger {
    pub(super) checks: BTreeMap<usize, String>,
    pub(super) report: String,
}

struct Workspace(PathBuf);
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Reading {
    digest: String,
    status: String,
    rows: Vec<String>,
}

fn read_child(text: &str, code: Option<i32>) -> Result<Reading> {
    ensure!(code == Some(STOP) && !text.contains("RendererProcessInput:"),
        "unvollständige Quellprüfung, Exit {code:?}");
    let mut ends = text.lines().filter_map(|s| s.strip_prefix(END));
    let end = ends.next().context("Kein Abschluss der Quellprüfung")?;
    let fields = end.split('\t').collect::<Vec<_>>();
    ensure!(ends.next().is_none() && fields.len()==5 && fields[0].len()==64
        && fields[0].bytes().all(|b| b.is_ascii_hexdigit()) && matches!(fields[1],"gesperrt"|"vorbereitet")
        && fields[3]=="single" && fields[4]=="authority=none", "fremde Quellprüfung");
    let rows = text.lines().filter_map(|s| s.strip_prefix(LINE)).map(str::to_owned).collect::<Vec<_>>();
    ensure!(fields[2].parse::<usize>()? == rows.len() && rows.iter().all(|r| {
        let f = r.split('\t').collect::<Vec<_>>();
        f.len()==7 && matches!(f[1], "Sperre" | "Folge" | "Belegt")
    }), "unvollständige Sperrliste");
    Ok(Reading {digest: fields[0].into(),status: fields[1].into(),rows})
}

fn probe(exe: &Path, task: &BatchProjectTask, jobs: usize, run_id: &str) -> Result<Reading> {
    let path = std::env::temp_dir().join(format!("etu-{run_id}-{}",task.project_index));
    std::fs::create_dir(&path)?;
    let dir = Workspace(path);
    let output = std::process::Command::new(exe)
        .args(batch_project_arguments(&task.project, jobs, Some(&dir.0), task.source.bound_wav()))
        .arg("--no-pdf").arg("--internal-work-dir").arg(&dir.0)
        .env(SCAN, "read").env_remove(EXPECTED)
        .env("ETUSCHLOPF_PERFORMANCE_TRACE", "1")
        .env_remove(super::observation::SESSION_ENV)
        .env_remove(super::observation::SOURCE_ENV)
        .env_remove(super::observation::PARENT_SOURCE_ENV)
        .stdout(std::process::Stdio::null()).output()?;
    read_child(std::str::from_utf8(&output.stderr)?,output.status.code())
}

pub(super) fn collect(exe: &Path, tasks: &VecDeque<BatchProjectTask>, plan: &CorpusExecutionPlan,
                      run_id: &str) -> Ledger {
    let all = tasks.iter().collect::<Vec<_>>();
    let mut out = Ledger::default();
    let mut counts = BTreeMap::<(String,String),usize>::new();
    let mut prepared = 0;
    let mut follow = 0;
    let mut proved = 0usize;
    let mut shapes=BTreeMap::<(String,String,String),usize>::new();
    let mut notation = BTreeMap::<String,usize>::new();
    let mut lines = String::new();
    for group in all.chunks(plan.concurrent_projects.max(1)) {
        let results = std::thread::scope(|s| {
            let handles = group.iter().map(|&task| {
                (task,s.spawn(move || probe(exe,task,plan.solver_workers_per_project,run_id)))
            }).collect::<Vec<_>>();
            handles.into_iter().map(|(task, handle)| (task,handle.join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Prüfprozess abgebrochen"))))).collect::<Vec<_>>()
        });
        for (task, result) in results {
            let name = task.project.replace(['\r','\n','\t'], " ");
            match result {
                Ok(reading) => {
                    let Reading { digest,status,rows } = reading;
                    prepared += usize::from(status=="vorbereitet");
                    lines.push_str(&format!("Satzstand\t{name}\t{digest}\t{status}\n"));
                    out.checks.insert(task.project_index,digest);
                    for row in rows {
                        let f = row.split('\t').collect::<Vec<_>>();
                        if f[4]=="Kopfform" {
                            *shapes.entry((f[0].into(),f[1].into(),f[5].into())).or_default()+=1;
                        }
                        if f[1]=="Belegt" {
                            if matches!(f[4],"Vorschub"|"Pausenform"|"Bestand") {proved+=1;}
                            else {*notation.entry(f[4].into()).or_default()+=1;}
                            lines.push_str(&format!("Satznachweis\t{name}\t{row}\n"));
                            continue;
                        }
                        if f[1]=="Sperre" {
                            *counts.entry((f[4].into(),f[5].into())).or_default() += 1;
                        } else { follow += 1; }
                        lines.push_str(&format!("Satzbefund\t{name}\t{row}\n"));
                    }
                }
                Err(error) => {
                    let why = format!("{error:#}").replace(['\r','\n','\t'], " ");
                    lines.push_str(&format!("Satzstand\t{name}\t-\tunvollständig\nSatzbefund\t{name}\tPlan\tFolge\t-\t-\tEingang\tVorprüfung\t{why}\n"));
                    follow += 1;
                }
            }
        }
        println!("Satzvorprüfung {}/{} vollständig erfasst",out.checks.len(),all.len());
    }
    let header = format!("SourceCensus: projects={} complete={} prepared={prepared} blocked={} unresolved={} findings={} dependent={follow} proved_silence={proved} proved_notation={} route=checked_existing authority=none",
        all.len(),out.checks.len(),out.checks.len()-prepared,all.len()-out.checks.len(),counts.values().sum::<usize>(),notation.values().sum::<usize>());
    println!("{header}");
    out.report = format!("\n{header}\n");
    for ((stage,status,owner),n) in shapes {
        out.report.push_str(&format!("Kopfformbilanz\t{stage}\t{status}\t{owner}\t{n}\n"));
    }
    for (class,n) in notation {
        out.report.push_str(&format!("Satzbelegklasse\t{class}\t{n}\n"));
    }
    for ((class,owner),n) in counts {
        out.report.push_str(&format!("Satzklasse\t{class}\t{owner}\t{n}\n"));
    }
    out.report.push_str("Satzspalten\tStück\tStufe\tStatus\tTakt\tEreignis\tKlasse\tOwner\tBeleg\n");
    out.report.push_str(&lines);
    out.report.push_str("SourceCensusEndCorpus\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_seals_all_three_documents_and_the_verdict() {
        let original = [Some("a"),Some("b"),None];
        let key = seal(original,"blocked",&[]);
        for i in 0..3 {
            let mut other = original;
            other[i] = Some("x");
            assert_ne!(key,seal(other,"blocked",&[]));
        }
        assert_ne!(key,seal(original,"prepared",&[]));
        assert_ne!(key,seal(original,"blocked",&["extra".into()]));
    }

    #[test]
    fn partial_interleaved_and_rendered_reports_are_ineligible() {
        let header = format!("{END}{}\tgesperrt\t1\tsingle\tauthority=none\n","1".repeat(64));
        let pair = format!("{LINE}O\tSperre\t1\t2\tX\tY\te\n{header}");
        assert!(read_child(&pair,Some(STOP)).is_ok());
        assert!(read_child(&header,Some(STOP)).is_err());
        assert!(read_child(&pair,None).is_err());
        assert!(read_child(&pair,Some(0)).is_err());
        assert!(read_child(&format!("{pair}{header}"),Some(STOP)).is_err());
        assert!(read_child(&format!("RendererProcessInput: test\n{pair}"),Some(STOP)).is_err());
    }

    #[test]
    fn accounted_silence_is_retained_and_sealed() {
        let row="E\tBelegt\t1\tF1\tVorschub\tPausenprojektion\tZeit=0..4/4";
        let digest=seal([None;3],"ready",&[row.to_string()]);
        assert_ne!(digest,seal([None;3],"ready",&[]));
        let input=format!("{LINE}{row}\n{END}{digest}\tvorbereitet\t1\tsingle\tauthority=none\n");
        assert_eq!(read_child(&input,Some(STOP)).unwrap().rows,[row]);
        assert!(read_child(&input.replace("Belegt","Unbekannt"),Some(STOP)).is_err());
    }
}
