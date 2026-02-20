use crate::types::{CompareItem, CompareMode, CompareResult, HashAlgorithm, ItemStatus};
use anyhow::{Context, Result};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const BUF_SIZE: usize = 1024 * 1024;

pub fn run_compare(
    mode: CompareMode,
    algorithm: HashAlgorithm,
    left: PathBuf,
    right: PathBuf,
    mut log: impl FnMut(String),
) -> Result<CompareResult> {
    match mode {
        CompareMode::Files => compare_files(algorithm, left, right, &mut log),
        CompareMode::Directories => compare_directories(algorithm, left, right, &mut log),
    }
}

fn compare_files(
    algorithm: HashAlgorithm,
    left: PathBuf,
    right: PathBuf,
    log: &mut impl FnMut(String),
) -> Result<CompareResult> {
    log(format!("Hashing left: {}", left.display()));
    let left_hash = hash_file(&left, algorithm).context("left hash failed")?;

    log(format!("Hashing right: {}", right.display()));
    let right_hash = hash_file(&right, algorithm).context("right hash failed")?;

    let status = if left_hash == right_hash {
        ItemStatus::Match
    } else {
        ItemStatus::Different
    };

    let matched = usize::from(matches!(status, ItemStatus::Match));
    let different = usize::from(matches!(status, ItemStatus::Different));

    Ok(CompareResult {
        mode: CompareMode::Files,
        algorithm,
        left,
        right,
        items: vec![CompareItem {
            relative_path: "(single file)".to_string(),
            left: None,
            right: None,
            left_hash: Some(left_hash),
            right_hash: Some(right_hash),
            status,
        }],
        matched,
        different,
        missing_left: 0,
        missing_right: 0,
        errors: 0,
    })
}

fn compare_directories(
    algorithm: HashAlgorithm,
    left: PathBuf,
    right: PathBuf,
    log: &mut impl FnMut(String),
) -> Result<CompareResult> {
    let left_map = collect_files(&left).context("failed to scan left directory")?;
    let right_map = collect_files(&right).context("failed to scan right directory")?;

    let mut keys = BTreeSet::new();
    keys.extend(left_map.keys().cloned());
    keys.extend(right_map.keys().cloned());

    let mut items = Vec::with_capacity(keys.len());
    let mut matched = 0;
    let mut different = 0;
    let mut missing_left = 0;
    let mut missing_right = 0;
    let mut errors = 0;

    for rel in keys {
        let left_file = left_map.get(&rel).cloned();
        let right_file = right_map.get(&rel).cloned();

        match (left_file.clone(), right_file.clone()) {
            (None, Some(_)) => {
                missing_left += 1;
                items.push(CompareItem {
                    relative_path: rel.clone(),
                    left: None,
                    right: right_file,
                    left_hash: None,
                    right_hash: None,
                    status: ItemStatus::MissingLeft,
                });
            }
            (Some(_), None) => {
                missing_right += 1;
                items.push(CompareItem {
                    relative_path: rel.clone(),
                    left: left_file,
                    right: None,
                    left_hash: None,
                    right_hash: None,
                    status: ItemStatus::MissingRight,
                });
            }
            (Some(lf), Some(rf)) => {
                log(format!("Hashing: {}", rel));
                let lhash = hash_file(&lf, algorithm);
                let rhash = hash_file(&rf, algorithm);

                match (lhash, rhash) {
                    (Ok(l), Ok(r)) => {
                        if l == r {
                            matched += 1;
                            items.push(CompareItem {
                                relative_path: rel,
                                left: Some(lf),
                                right: Some(rf),
                                left_hash: Some(l),
                                right_hash: Some(r),
                                status: ItemStatus::Match,
                            });
                        } else {
                            different += 1;
                            items.push(CompareItem {
                                relative_path: rel,
                                left: Some(lf),
                                right: Some(rf),
                                left_hash: Some(l),
                                right_hash: Some(r),
                                status: ItemStatus::Different,
                            });
                        }
                    }
                    (Err(le), Err(re)) => {
                        errors += 1;
                        items.push(CompareItem {
                            relative_path: rel,
                            left: Some(lf),
                            right: Some(rf),
                            left_hash: Some(format!("ERROR: {}", le)),
                            right_hash: Some(format!("ERROR: {}", re)),
                            status: ItemStatus::Error,
                        });
                    }
                    (Err(le), Ok(r)) => {
                        errors += 1;
                        items.push(CompareItem {
                            relative_path: rel,
                            left: Some(lf),
                            right: Some(rf),
                            left_hash: Some(format!("ERROR: {}", le)),
                            right_hash: Some(r),
                            status: ItemStatus::Error,
                        });
                    }
                    (Ok(l), Err(re)) => {
                        errors += 1;
                        items.push(CompareItem {
                            relative_path: rel,
                            left: Some(lf),
                            right: Some(rf),
                            left_hash: Some(l),
                            right_hash: Some(format!("ERROR: {}", re)),
                            status: ItemStatus::Error,
                        });
                    }
                }
            }
            (None, None) => {}
        }
    }

    Ok(CompareResult {
        mode: CompareMode::Directories,
        algorithm,
        left,
        right,
        items,
        matched,
        different,
        missing_left,
        missing_right,
        errors,
    })
}

fn collect_files(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut map = BTreeMap::new();

    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }

        let full = entry.path().to_path_buf();
        let rel = full
            .strip_prefix(root)
            .context("failed to strip root prefix")?
            .to_string_lossy()
            .replace('\\', "/");

        map.insert(rel, full);
    }

    Ok(map)
}

pub fn hash_file(path: &Path, algorithm: HashAlgorithm) -> Result<String> {
    let file = File::open(path).with_context(|| format!("open failed: {}", path.display()))?;
    let mut reader = BufReader::new(file);
    let mut buf = vec![0_u8; BUF_SIZE];

    match algorithm {
        HashAlgorithm::Sha256 => {
            let mut hasher = Sha256::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
            }
            Ok(format!("{:x}", hasher.finalize()))
        }
        HashAlgorithm::Sha1 => {
            let mut hasher = Sha1::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
            }
            Ok(format!("{:x}", hasher.finalize()))
        }
        HashAlgorithm::Md5 => {
            let mut hasher = Md5::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
            }
            Ok(format!("{:x}", hasher.finalize()))
        }
        HashAlgorithm::Blake3 => {
            let mut hasher = blake3::Hasher::new();
            loop {
                let n = reader.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
            }
            Ok(hasher.finalize().to_hex().to_string())
        }
    }
}
