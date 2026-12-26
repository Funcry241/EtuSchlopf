//! Ein Take ist ein vollstaendiger Quellbaum. Geprueft wird nur, was das Einspielen
//! absichert: Vollstaendigkeit, bekannte Pfade, regulaere Dateien und die Kopie selbst.
#[path = "build_gate/managed_source_tree_definition.rs"]
mod managed_source_tree_definition;
pub use managed_source_tree_definition::*;
pub const CHANGE_MANIFEST_RELATIVE_PATH: &str = "src/build_gate/take_change_class.txt";
pub const WATCH_PROJECT_DIR: &str = "tools/etuschlopf_watch";
pub const WATCH_PROJECT_MANIFEST_RELATIVE_PATH: &str = "tools/etuschlopf_watch/Cargo.toml";
pub const WATCH_PROJECT_LOCK_RELATIVE_PATH: &str = "tools/etuschlopf_watch/Cargo.lock";
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub fn validate_complete_incoming_tree(
    source_root: &Path,
    current_root: &Path,
) -> Result<(), String> {
    validate_known_top_level_entries(source_root)?;
    for managed_dir in MANAGED_DIRS {
        let source_dir = source_root.join(managed_dir);
        if !source_dir.is_dir() {
            return Err(format!(
                "Take-Tree-Integrity: verwalteter Quellordner fehlt oder ist kein Ordner: {managed_dir}"
            ));
        }
        validate_regular_tree(&source_dir, managed_dir)?;
    }

    for required in REQUIRED_MANAGED_ROOT_FILES {
        if !source_root.join(required).is_file() {
            return Err(format!(
                "Take-Tree-Integrity: erforderliche verwaltete Root-Datei fehlt: {required}"
            ));
        }
    }

    for managed_file in MANAGED_ROOT_FILES {
        let source_file = source_root.join(managed_file);
        let current_file = current_root.join(managed_file);
        if current_file.exists() && !source_file.is_file() {
            return Err(format!(
                "Take-Tree-Integrity: eingehender Vollbaum laesst vorhandene verwaltete Root-Datei aus: {managed_file}"
            ));
        }
        if source_file.exists() && !source_file.is_file() {
            return Err(format!(
                "Take-Tree-Integrity: verwalteter Root-Pfad ist keine regulaere Datei: {managed_file}"
            ));
        }
    }

    validate_case_insensitive_uniqueness(source_root)?;
    Ok(())
}

fn validate_known_top_level_entries(source_root: &Path) -> Result<(), String> {
    let known_dirs = MANAGED_DIRS.into_iter().collect::<BTreeSet<_>>();
    let known_files = MANAGED_ROOT_FILES.into_iter().collect::<BTreeSet<_>>();
    for entry in fs::read_dir(source_root).map_err(|error| {
        format!(
            "Take-Tree-Integrity: eingehende Wurzel nicht lesbar {}: {error}",
            source_root.display()
        )
    })? {
        let entry = entry.map_err(|error| {
            format!("Take-Tree-Integrity: Root-Directory-entry nicht lesbar: {error}")
        })?;
        let name = entry.file_name().to_string_lossy().to_string();
        let file_type = entry.file_type().map_err(|error| {
            format!(
                "Take-Tree-Integrity: Root-Dateityp nicht lesbar {}: {error}",
                entry.path().display()
            )
        })?;
        let known = if file_type.is_dir() {
            known_dirs.contains(name.as_str())
        } else if file_type.is_file() {
            known_files.contains(name.as_str())
        } else {
            false
        };
        if !known {
            return Err(format!(
                "Take-Tree-Integrity: unbekannter Top-Level-Pfad {name:?}; fail-closed"
            ));
        }
    }
    Ok(())
}

pub fn verify_installed_tree_matches_source(
    source_root: &Path,
    installed_root: &Path,
) -> Result<(), String> {
    for managed_dir in MANAGED_DIRS {
        let source_dir = source_root.join(managed_dir);
        let installed_dir = installed_root.join(managed_dir);
        let source_files = relative_file_set(&source_dir)?;
        let installed_files = relative_file_set(&installed_dir)?;
        if source_files != installed_files {
            let missing = source_files
                .difference(&installed_files)
                .map(|path| path_to_slashes(path))
                .collect::<Vec<_>>();
            let extra = installed_files
                .difference(&source_files)
                .map(|path| path_to_slashes(path))
                .collect::<Vec<_>>();
            return Err(format!(
                "Take-Tree-Integrity: installierter Ordner {managed_dir} stimmt nicht mit dem eingehenden Vollbaum ueberein: missing={missing:?}; extra={extra:?}"
            ));
        }
        for relative in source_files {
            let source_file = source_dir.join(&relative);
            let installed_file = installed_dir.join(&relative);
            if files_differ(&source_file, &installed_file)? {
                return Err(format!(
                    "Take-Tree-Integrity: installierte Datei weicht vom eingehenden Vollbaum ab: {}/{}",
                    managed_dir,
                    path_to_slashes(&relative)
                ));
            }
        }
    }

    for managed_file in MANAGED_ROOT_FILES {
        let source_file = source_root.join(managed_file);
        let installed_file = installed_root.join(managed_file);
        match (source_file.is_file(), installed_file.is_file()) {
            (true, true) => {
                if files_differ(&source_file, &installed_file)? {
                    return Err(format!(
                        "Take-Tree-Integrity: installierte Root-Datei weicht ab: {managed_file}"
                    ));
                }
            }
            (false, false) => {}
            (true, false) => {
                return Err(format!(
                    "Take-Tree-Integrity: installierte Root-Datei fehlt: {managed_file}"
                ));
            }
            (false, true) => {
                return Err(format!(
                    "Take-Tree-Integrity: installierte Root-Datei ist nicht im eingehenden Vollbaum enthalten: {managed_file}"
                ));
            }
        }
    }
    Ok(())
}

fn validate_regular_tree(root: &Path, label: &str) -> Result<(), String> {
    let metadata = fs::symlink_metadata(root).map_err(|error| {
        format!(
            "Take-Tree-Integrity: Metadaten nicht lesbar {}: {error}",
            root.display()
        )
    })?;
    if metadata.file_type().is_symlink() {
        return Err(format!(
            "Take-Tree-Integrity: symbolischer Link im verwalteten Baum verboten: {label}"
        ));
    }
    if !metadata.is_dir() {
        return Err(format!(
            "Take-Tree-Integrity: verwalteter Baum ist kein Ordner: {label}"
        ));
    }
    validate_regular_tree_recursive(root, root, label)
}

fn validate_regular_tree_recursive(root: &Path, dir: &Path, label: &str) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|error| {
        format!(
            "Take-Tree-Integrity: Ordner nicht lesbar {}: {error}",
            dir.display()
        )
    })? {
        let entry = entry
            .map_err(|error| format!("Take-Tree-Integrity: Directory entry unlesbar: {error}"))?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            format!(
                "Take-Tree-Integrity: Metadaten nicht lesbar {}: {error}",
                path.display()
            )
        })?;
        let relative = path.strip_prefix(root).map_err(|error| {
            format!(
                "Take-Tree-Integrity: relativer Pfad fehlgeschlagen {}: {error}",
                path.display()
            )
        })?;
        let shown = format!("{label}/{}", path_to_slashes(relative));
        if metadata.file_type().is_symlink() {
            return Err(format!(
                "Take-Tree-Integrity: symbolischer Link im verwalteten Baum verboten: {shown}"
            ));
        }
        if metadata.is_dir() {
            validate_regular_tree_recursive(root, &path, label)?;
        } else if !metadata.is_file() {
            return Err(format!(
                "Take-Tree-Integrity: nur regulaere Dateien und Ordner erlaubt: {shown}"
            ));
        }
    }
    Ok(())
}

fn validate_case_insensitive_uniqueness(source_root: &Path) -> Result<(), String> {
    let mut seen = BTreeMap::<String, String>::new();
    for managed_dir in MANAGED_DIRS {
        let root = source_root.join(managed_dir);
        for relative in relative_file_set(&root)? {
            let path = path_to_slashes(&Path::new(managed_dir).join(relative));
            let key = path.to_ascii_lowercase();
            if let Some(previous) = seen.insert(key, path.clone())
                && previous != path
            {
                return Err(format!(
                    "Take-Tree-Integrity: Windows-Pfadkollision durch Gross-/Kleinschreibung: {previous:?} und {path:?}"
                ));
            }
        }
    }
    for managed_file in MANAGED_ROOT_FILES {
        if source_root.join(managed_file).is_file() {
            let key = managed_file.to_ascii_lowercase();
            if let Some(previous) = seen.insert(key, managed_file.to_string())
                && previous != managed_file
            {
                return Err(format!(
                    "Take-Tree-Integrity: Windows-Pfadkollision durch Gross-/Kleinschreibung: {previous:?} und {managed_file:?}"
                ));
            }
        }
    }
    Ok(())
}

fn relative_file_set(root: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let mut files = BTreeSet::new();
    collect_relative_files(root, root, &mut files)?;
    Ok(files)
}

fn files_differ(left: &Path, right: &Path) -> Result<bool, String> {
    if !left.is_file() || !right.is_file() {
        return Ok(true);
    }
    let left_meta = fs::metadata(left)
        .map_err(|error| format!("Dateimetadaten nicht lesbar {}: {error}", left.display()))?;
    let right_meta = fs::metadata(right)
        .map_err(|error| format!("Dateimetadaten nicht lesbar {}: {error}", right.display()))?;
    if left_meta.len() != right_meta.len() {
        return Ok(true);
    }
    let left_bytes = fs::read(left)
        .map_err(|error| format!("Datei nicht lesbar {}: {error}", left.display()))?;
    let right_bytes = fs::read(right)
        .map_err(|error| format!("Datei nicht lesbar {}: {error}", right.display()))?;
    Ok(left_bytes != right_bytes)
}

fn path_to_slashes(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn collect_relative_files(
    root: &Path,
    dir: &Path,
    files: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)
        .map_err(|error| format!("Ordner nicht lesbar {}: {error}", dir.display()))?
    {
        let entry = entry.map_err(|error| format!("Directory entry nicht lesbar: {error}"))?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("Dateityp nicht lesbar {}: {error}", path.display()))?;
        if file_type.is_dir() {
            collect_relative_files(root, &path, files)?;
        } else if file_type.is_file() {
            files.insert(
                path.strip_prefix(root)
                    .map_err(|error| {
                        format!("relativer Pfad fehlgeschlagen {}: {error}", path.display())
                    })?
                    .to_path_buf(),
            );
        }
    }
    Ok(())
}
