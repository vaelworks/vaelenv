//! Behavioural tests for ordered discovery: validation, portable table,
//! probe translation, absolute/lexical search and error paths.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use vaelenv::{
    DiscoveryError, DiscoveryErrorKind, EntryNames, EntryNamesError, Format, probe_regular_file,
    probe_regular_file_following_links,
};

fn not_found() -> io::Error {
    io::Error::from(io::ErrorKind::NotFound)
}

/// Platform-absolute root without consulting the process current
/// directory: `/` on Unix, the system drive (`C:\` by default) on
/// Windows. A Unix-style `/project` is only root-relative on Windows
/// and would correctly be rejected as non-absolute there.
fn absolute_root() -> PathBuf {
    if cfg!(windows) {
        let drive = std::env::var_os("SystemDrive").unwrap_or_else(|| "C:".into());
        let mut root = PathBuf::from(drive);
        root.push("\\");
        root
    } else {
        PathBuf::from("/")
    }
}

/// Build a platform-absolute path from segments (`.`/`..` preserved).
fn abs(segments: &[&str]) -> PathBuf {
    segments
        .iter()
        .fold(absolute_root(), |path, segment| path.join(segment))
}

/// Set-backed probe: paths in `existing` are eligible regular files,
/// everything else is missing.
fn set_probe(existing: &HashSet<PathBuf>) -> impl FnMut(&Path) -> io::Result<bool> + '_ {
    move |path| Ok(existing.contains(path))
}

struct TempTree {
    root: PathBuf,
}

impl TempTree {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "vaelenv-discovery-test-{}-{label}-{sequence}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create temp tree");
        Self { root }
    }

    fn file(&self, relative: &str) -> PathBuf {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(&path, "packages: []\n").expect("write fixture file");
        path
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn portable_v1_is_the_ten_ordered_names() {
    let expected: [(&str, Format); 10] = [
        ("vaelenv.vts", Format::Vts),
        (".vaelenv.vts", Format::Vts),
        ("vaelenv.ts", Format::Ts),
        (".vaelenv.ts", Format::Ts),
        ("vaelenv.toml", Format::Toml),
        (".vaelenv.toml", Format::Toml),
        ("vaelenv.yaml", Format::Yaml),
        (".vaelenv.yaml", Format::Yaml),
        ("vaelenv.yml", Format::Yml),
        (".vaelenv.yml", Format::Yml),
    ];
    let names = EntryNames::PORTABLE_V1;
    assert_eq!(names.len(), 10);
    assert!(!names.is_empty());
    let actual: Vec<(&str, Format)> = names
        .entries()
        .iter()
        .map(|spec| (spec.basename(), spec.format()))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn classify_matches_basename_not_suffix() {
    let names = EntryNames::PORTABLE_V1;
    assert_eq!(
        names.classify(&abs(&["x", "vaelenv.toml"])),
        Some(Format::Toml)
    );
    assert_eq!(
        names.classify(&abs(&["x", ".vaelenv.yml"])),
        Some(Format::Yml)
    );
    // Supported suffix, unlisted basename: no classification.
    assert_eq!(names.classify(&abs(&["x", "other.toml"])), None);
    assert_eq!(names.classify(&abs(&["x", "vaelenv.toml.bak"])), None);
    assert_eq!(names.classify(&abs(&["x", "vaelenv"])), None);
    assert_eq!(names.classify(&absolute_root()), None);
    // Portable table has no bare-dotenv entry.
    assert_eq!(names.classify(&abs(&["x", ".vaelenv"])), None);
}

#[test]
fn custom_table_classifies_dotenv_by_pairing() {
    let names = EntryNames::new([("vaelenv.yaml", Format::Yaml), (".vaelenv", Format::Dotenv)])
        .expect("valid table");
    assert_eq!(
        names.classify(Path::new("p/.vaelenv")),
        Some(Format::Dotenv)
    );
    assert_eq!(
        names.classify(Path::new("p/vaelenv.yaml")),
        Some(Format::Yaml)
    );
    assert_eq!(names.classify(Path::new("p/plain.env")), None);
    assert_eq!(Format::Dotenv.extension(), None);
    assert_eq!(Format::Dotenv.as_str(), "dotenv");
    assert_eq!(Format::from_extension("dotenv"), None);
    assert_eq!(Format::from_extension("jsonc"), Some(Format::Jsonc));
}

#[test]
fn new_rejects_invalid_tables() {
    assert_eq!(EntryNames::new::<&str>([]), Err(EntryNamesError::Empty));

    assert!(matches!(
        EntryNames::new([("vaelenv.toml", Format::Toml), ("vaelenv.toml", Format::Yaml)]),
        Err(EntryNamesError::Duplicate { basename }) if basename == "vaelenv.toml"
    ));

    for bad in [
        "",
        ".",
        "..",
        "dir/vaelenv.toml",
        "dir\\vaelenv.toml",
        "/abs.toml",
        "a\u{0}b",
        "a\nb",
    ] {
        assert!(
            matches!(
                EntryNames::new([(bad, Format::Toml)]),
                Err(EntryNamesError::InvalidBasename { .. })
            ),
            "expected rejection for {bad:?}"
        );
    }
}

#[test]
fn in_dir_missing_first_candidate_continues() {
    // First candidate errors NotFound, second is a non-regular file
    // (Ok(false)), third is eligible. Table order is vts, ts, toml.
    let probed: std::cell::RefCell<Vec<PathBuf>> = std::cell::RefCell::new(Vec::new());
    let probe = |path: &Path| -> io::Result<bool> {
        probed.borrow_mut().push(path.to_path_buf());
        match path.file_name().and_then(|name| name.to_str()) {
            Some("vaelenv.vts") => Err(not_found()),
            Some("vaelenv.toml") => Ok(true),
            // vaelenv.ts and everything else: not an eligible regular file.
            _ => Ok(false),
        }
    };
    let project = abs(&["project"]);
    let entry = EntryNames::PORTABLE_V1
        .in_dir(&project, probe)
        .expect("search succeeds")
        .expect("toml entry found");
    assert_eq!(entry.root, project);
    assert_eq!(entry.path, project.join("vaelenv.toml"));
    assert_eq!(entry.format, Format::Toml);
    assert_eq!(entry.basename(), "vaelenv.toml");
    assert_eq!(probed.borrow().len(), 5); // vts, .vts, ts, .ts, toml
}

#[test]
fn in_dir_other_probe_error_stops_with_candidate_path() {
    let mut probed: Vec<PathBuf> = Vec::new();
    let probe = |path: &Path| -> io::Result<bool> {
        probed.push(path.to_path_buf());
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    };
    let project = abs(&["project"]);
    let first_candidate = project.join("vaelenv.vts");
    let error = EntryNames::PORTABLE_V1
        .in_dir(&project, probe)
        .expect_err("denied probe must fail the search");
    assert_eq!(error.kind(), DiscoveryErrorKind::Probe);
    assert_eq!(error.path(), first_candidate.as_path());
    assert_eq!(
        error.source().map(io::Error::kind),
        Some(io::ErrorKind::PermissionDenied)
    );
    match &error {
        DiscoveryError::Probe { path, .. } => assert_eq!(path, &first_candidate),
        DiscoveryError::RelativePath { path } => {
            panic!("expected Probe error, got RelativePath for {path:?}")
        }
    }
    // Search stopped at the first candidate: nothing else was probed.
    assert_eq!(probed, [first_candidate]);
}

#[test]
fn relative_directories_are_rejected_without_cwd_fallback() {
    let always = |_path: &Path| Ok(true);
    for relative in [Path::new("project"), Path::new("."), Path::new("")] {
        let error = EntryNames::PORTABLE_V1
            .in_dir(relative, always)
            .expect_err("relative in_dir must fail");
        assert_eq!(error.kind(), DiscoveryErrorKind::RelativePath);
        assert_eq!(error.path(), relative);
        let error = EntryNames::PORTABLE_V1
            .find_up(relative, always)
            .expect_err("relative find_up must fail");
        assert_eq!(error.kind(), DiscoveryErrorKind::RelativePath);
        assert_eq!(error.path(), relative);
    }
}

#[test]
fn find_up_nearest_directory_wins_over_table_order() {
    let tree = TempTree::new("nearest");
    // Parent has the first table name; child has a later one. Nearest wins.
    tree.file("vaelenv.vts");
    let child_entry = tree.file("child/vaelenv.yml");
    let hit = EntryNames::PORTABLE_V1
        .find_up(&tree.root.join("child"), probe_regular_file)
        .expect("search succeeds")
        .expect("child entry found");
    assert_eq!(hit.path, child_entry);
    assert_eq!(hit.root, tree.root.join("child"));
    assert_eq!(hit.format, Format::Yml);
}

#[test]
fn find_up_climbs_to_parent_when_child_has_no_entry() {
    let tree = TempTree::new("climb");
    let parent_entry = tree.file("vaelenv.yaml");
    fs::create_dir_all(tree.root.join("a/b")).expect("create nested dirs");
    let hit = EntryNames::PORTABLE_V1
        .find_up(&tree.root.join("a/b"), probe_regular_file)
        .expect("search succeeds")
        .expect("parent entry found");
    assert_eq!(hit.path, parent_entry);
    assert_eq!(hit.root, tree.root);
}

#[test]
fn find_up_is_lexical_and_preserves_dotdot() {
    // Lexical ancestors of <root>/a/b/../c include <root>/a/b/.. before <root>/a.
    let existing: HashSet<PathBuf> = [abs(&["a", "b", "..", "vaelenv.toml"])]
        .into_iter()
        .collect();
    let hit = EntryNames::PORTABLE_V1
        .find_up(&abs(&["a", "b", "..", "c"]), set_probe(&existing))
        .expect("search succeeds")
        .expect("lexical entry found");
    assert_eq!(hit.root, abs(&["a", "b", ".."]));
    assert_eq!(hit.path, abs(&["a", "b", "..", "vaelenv.toml"]));
}

#[test]
fn find_up_no_hit_probes_every_name_in_every_ancestor() {
    let mut calls = 0usize;
    let probe = |_path: &Path| -> io::Result<bool> {
        calls += 1;
        Ok(false)
    };
    let hit = EntryNames::PORTABLE_V1
        .find_up(&abs(&["x", "y"]), probe)
        .expect("search succeeds");
    assert_eq!(hit, None);
    // Ancestors of <root>/x/y: <root>/x/y, <root>/x, <root> — ten names each.
    assert_eq!(calls, 30);
}

#[test]
fn table_order_decides_within_a_directory() {
    let names = EntryNames::new([("zzz.toml", Format::Toml), ("aaa.yaml", Format::Yaml)])
        .expect("valid table");
    let dir = abs(&["p"]);
    let existing: HashSet<PathBuf> = [dir.join("aaa.yaml"), dir.join("zzz.toml")]
        .into_iter()
        .collect();
    let hit = names
        .in_dir(&dir, set_probe(&existing))
        .expect("search succeeds")
        .expect("first table entry wins");
    assert_eq!(hit.path, dir.join("zzz.toml"));
    assert_eq!(hit.format, Format::Toml);
}

#[test]
fn filesystem_probes_distinguish_regular_dir_missing_and_symlink() {
    let tree = TempTree::new("probes");
    let regular = tree.file("vaelenv.toml");
    let dir = tree.root.join("vaelenv.yaml");
    fs::create_dir_all(&dir).expect("create candidate directory");
    let missing = tree.root.join("vaelenv.vts");

    assert!(probe_regular_file(&regular).expect("probe"));
    assert!(!probe_regular_file(&dir).expect("probe"));
    assert!(!probe_regular_file(&missing).expect("probe"));
    assert!(probe_regular_file_following_links(&regular).expect("probe"));
    assert!(!probe_regular_file_following_links(&missing).expect("probe"));

    #[cfg(unix)]
    {
        let link = tree.root.join("vaelenv.ts");
        std::os::unix::fs::symlink(&regular, &link).expect("create symlink leaf");
        // No-follow probe rejects symlink leaves; following probe accepts.
        assert!(!probe_regular_file(&link).expect("probe"));
        assert!(probe_regular_file_following_links(&link).expect("probe"));
    }
}
