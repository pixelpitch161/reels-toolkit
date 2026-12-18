//! Every `.npz` under `studio/reference` opens, has a sidecar that parses, and holds every array its cases name.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use bf_testdata::{Vectors, reference_dir};

/// The `.npz` files under `dir`, in path order, skipping the git-ignored `.cache` folder (episode copies and the
/// kit's own caches, not reference files). A file another export is writing at this moment is a `.tmp` until it
/// is complete, so it is not picked up.
fn npz_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut entries: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != ".cache") {
                npz_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "npz") {
            out.push(path);
        }
    }
}

fn check(rel: &str) -> String {
    let v = Vectors::open(rel);
    let mut roles = 0;
    for case in &v.index.cases {
        for role in case.arrays.keys() {
            v.array(case, role);
            roles += 1;
        }
    }
    format!(
        "{} arrays, {} cases, {roles} case arrays, tool {}",
        v.npz.names().len(),
        v.index.cases.len(),
        v.index.tool
    )
}

fn panic_text(e: &(dyn std::any::Any + Send)) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "a panic without a message".into())
}

#[test]
fn every_reference_npz_reads() {
    let root = reference_dir();
    let mut files = Vec::new();
    npz_files(&root, &mut files);
    println!("{} .npz file(s) under {}", files.len(), root.display());
    let mut failed = Vec::new();
    for path in &files {
        let rel = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        match catch_unwind(AssertUnwindSafe(|| check(&rel))) {
            Ok(summary) => println!("ok   studio/reference/{rel}: {summary}"),
            Err(e) => {
                let why = panic_text(&*e);
                println!("FAIL studio/reference/{rel}: {why}");
                failed.push(format!("studio/reference/{rel}: {why}"));
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} reference file(s) failed:\n{}",
        failed.len(),
        failed.join("\n")
    );
}
