use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[test]
fn owner_map_binds_functions_and_covers_the_writer_inventory() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let guide = root.join("docs/assistant_memory");
    let map = fs::read_to_string(guide.join("AGENTS.md")).expect("owner map");
    assert_eq!(
        fs::read_to_string(guide.join("CLAUDE.md")).expect("Claude entry").trim(),
        "@AGENTS.md",
    );
    let inventory = fs::read_to_string(root.join(
        "src/build_gate/destructive_transformation_population_v1.tsv",
    ))
    .expect("writer inventory");
    let writers: BTreeSet<_> = inventory
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (id, rest) = line.split_once('\t').expect("writer inventory row");
            let (owner, _) = rest.split_once('\t').expect("writer identity");
            assert!(!owner.trim().is_empty(), "writer {id} needs an owner");
            id.parse::<u32>().expect("writer ID")
        })
        .collect();
    let mut covered = BTreeSet::new();
    let mut rows = 0;
    for line in map.lines().filter(|line| line.starts_with("| ") && line.contains(".rs::")) {
        let fields: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(fields.len(), 7, "malformed owner row: {line}");
        assert!(fields.iter().all(|field| !field.is_empty()), "empty owner field: {line}");
        let (file, function) = fields[1].trim_matches('`').rsplit_once("::").expect("first writer");
        let text = fs::read_to_string(root.join(file)).expect("first writer source");
        assert!(
            text.split_whitespace().collect::<Vec<_>>().windows(2).any(|words| {
                words[0] == "fn" && words[1].strip_prefix(function)
                    .is_some_and(|tail| tail.starts_with(['(', '<']))
            }),
            "missing first writer {file}::{function}",
        );
        for field in fields[6].split(',').map(str::trim).filter(|field| *field != "keine") {
            let id = field.parse::<u32>().expect("late writer ID");
            assert!(covered.insert(id), "duplicate assigned writer {id}");
        }
        rows += 1;
    }
    assert!(rows >= 8, "owner map has no complete decision rows");
    assert_eq!(covered, writers, "owner map and writer inventory drifted");
    for line in map.lines().filter(|line| line.starts_with("- [")) {
        if let Some((_, target)) = line.rsplit_once("](") {
            let target = target.strip_suffix(')').expect("bound document link");
            assert!(guide.join(target).is_file(), "missing bound document {target}");
        }
    }
}
