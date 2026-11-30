//! Skill discovery, directory copying, and dependency installation.

use anyhow::Context;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::bail;
use crate::Result;

use skilllite_core::skill::discovery::SKILL_SEARCH_DIRS;
use skilllite_core::skill::metadata;

pub(super) fn discover_skills(
    repo_dir: &Path,
    subpath: Option<&str>,
    skill_filter: Option<&str>,
) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if repo_dir.join("SKILL.md").exists() {
        return vec![repo_dir.to_path_buf()];
    }

    if let Some(sp) = subpath {
        let target = repo_dir.join(sp);
        if target.is_dir() && target.join("SKILL.md").exists() {
            return vec![target];
        }
        if target.is_dir() {
            if let Ok(entries) = fs::read_dir(&target) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && p.join("SKILL.md").exists() {
                        candidates.push(p);
                    }
                }
                if !candidates.is_empty() {
                    candidates.sort();
                    return candidates;
                }
            }
        }
        let skill_name = sp.split('/').next_back().unwrap_or(sp);
        for search_dir in SKILL_SEARCH_DIRS {
            if *search_dir == "." {
                continue;
            }
            let candidate = repo_dir.join(search_dir).join(skill_name);
            if candidate.is_dir() && candidate.join("SKILL.md").exists() {
                candidates.push(candidate);
            }
        }
        if candidates.is_empty() && sp.contains('/') {
            for search_dir in SKILL_SEARCH_DIRS {
                if *search_dir == "." {
                    continue;
                }
                let candidate = repo_dir.join(search_dir).join(sp);
                if candidate.is_dir() && candidate.join("SKILL.md").exists() {
                    candidates.push(candidate);
                }
            }
        }
        if candidates.is_empty() {
            find_skill_by_name_recursive(repo_dir, skill_name, &mut candidates);
        }
        return candidates;
    }

    let mut candidates =
        skilllite_core::skill::discovery::discover_skills_in_workspace(repo_dir, None);

    if let Some(filter) = skill_filter {
        candidates.retain(|c| {
            c.file_name()
                .map(|n| n.to_string_lossy() == filter)
                .unwrap_or(false)
        });
    }

    candidates
}

fn find_skill_by_name_recursive(dir: &Path, name: &str, results: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let dir_name = p.file_name().unwrap_or_default().to_string_lossy();
            if dir_name.starts_with('.') || dir_name == "node_modules" || dir_name == "__pycache__"
            {
                continue;
            }
            if dir_name == name && p.join("SKILL.md").exists() {
                results.push(p.clone());
            }
            find_skill_by_name_recursive(&p, name, results);
        }
    }
}

// ─── Skill Copy ─────────────────────────────────────────────────────────────

const COPY_EXCLUDE_DIRS: &[&str] = &[
    ".git",
    "__pycache__",
    "node_modules",
    "venv",
    ".venv",
    ".tox",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    "dist",
    "build",
    "*.egg-info",
];

const COPY_EXCLUDE_FILES: &[&str] = &[".DS_Store", "Thumbs.db"];

const COPY_EXCLUDE_EXTENSIONS: &[&str] = &["pyc", "pyo"];

pub(in crate::skill) fn copy_skill(src: &Path, dest: &Path) -> Result<()> {
    let src_root = fs::canonicalize(src)
        .with_context(|| format!("Failed to resolve skill directory: {}", src.display()))?;
    // Reject an escaping or dangling symlink before replacing an existing install.
    walk_skill_tree(src, &src_root, &mut HashSet::new(), None)?;
    if dest.exists() {
        fs::remove_dir_all(dest)
            .with_context(|| format!("Failed to remove existing skill: {}", dest.display()))?;
    }
    walk_skill_tree(src, &src_root, &mut HashSet::new(), Some(dest))?;
    Ok(())
}

/// Copy `src` into `dest`, or only validate when `dest` is `None`.
///
/// Symlinks are canonicalized. A target outside `src_root` is refused. Directory
/// cycles are stopped with `visiting` so a link back to an ancestor cannot recurse.
fn walk_skill_tree(
    src: &Path,
    src_root: &Path,
    visiting: &mut HashSet<PathBuf>,
    dest: Option<&Path>,
) -> Result<()> {
    let here =
        fs::canonicalize(src).with_context(|| format!("Failed to resolve {}", src.display()))?;
    if !here.starts_with(src_root) {
        bail!(
            "Refusing to copy a symlink that escapes the skill directory: {} -> {}",
            src.display(),
            here.display()
        );
    }
    if !visiting.insert(here.clone()) {
        return Ok(());
    }
    if let Some(dest) = dest {
        fs::create_dir_all(dest)
            .with_context(|| format!("Failed to create directory: {}", dest.display()))?;
    }
    for entry in fs::read_dir(src)?.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let src_path = entry.path();

        if excluded_dir_name(&name_str) && src_path.is_dir() {
            continue;
        }
        if COPY_EXCLUDE_FILES.contains(&name_str.as_ref()) {
            continue;
        }
        if let Some(ext) = src_path.extension().and_then(|e| e.to_str()) {
            if COPY_EXCLUDE_EXTENSIONS.contains(&ext) {
                continue;
            }
        }

        let file_type = entry
            .file_type()
            .with_context(|| format!("Failed to read file type: {}", src_path.display()))?;
        let dest_path = dest.map(|dir| dir.join(&name));
        if file_type.is_symlink() {
            let canon = fs::canonicalize(&src_path).with_context(|| {
                format!(
                    "Refusing to copy a dangling symlink: {}",
                    src_path.display()
                )
            })?;
            if !canon.starts_with(src_root) {
                bail!(
                    "Refusing to copy a symlink that escapes the skill directory: {} -> {}",
                    src_path.display(),
                    canon.display()
                );
            }
            if canon.is_dir() {
                walk_skill_tree(&canon, src_root, visiting, dest_path.as_deref())?;
            } else if let Some(dest_path) = dest_path.as_deref() {
                fs::copy(&canon, dest_path)
                    .with_context(|| format!("Failed to copy: {}", src_path.display()))?;
            }
            continue;
        }
        if file_type.is_dir() {
            walk_skill_tree(&src_path, src_root, visiting, dest_path.as_deref())?;
        } else if let Some(dest_path) = dest_path.as_deref() {
            fs::copy(&src_path, dest_path)
                .with_context(|| format!("Failed to copy: {}", src_path.display()))?;
        }
    }
    visiting.remove(&here);
    Ok(())
}

fn excluded_dir_name(name: &str) -> bool {
    COPY_EXCLUDE_DIRS.iter().any(|pattern| {
        if pattern.contains('*') {
            let prefix = pattern.trim_end_matches('*').trim_end_matches('.');
            name.ends_with(prefix) || name.starts_with(prefix)
        } else {
            name == *pattern
        }
    })
}

// ─── Dependency Installation ────────────────────────────────────────────────

pub(in crate::skill) fn install_skill_deps(skills_dir: &Path, installed: &[String]) -> Vec<String> {
    let mut messages = Vec::new();
    for name in installed {
        let skill_path = skills_dir.join(name);
        if !skill_path.join("SKILL.md").exists() {
            continue;
        }
        match metadata::parse_skill_metadata(&skill_path) {
            Ok(meta) => {
                let cache_dir: Option<&str> = None;
                let env_spec = skilllite_core::EnvSpec::from_metadata(&skill_path, &meta);
                match skilllite_sandbox::env::builder::ensure_environment(
                    &skill_path,
                    &env_spec,
                    cache_dir,
                    None,
                    skilllite_sandbox::cli_confirm_download(),
                ) {
                    Ok(_) => {
                        let lang = &env_spec.language;
                        messages.push(format!("   ✓ {} [{}]: dependencies installed", name, lang));
                    }
                    Err(e) => {
                        messages.push(format!("   ✗ {}: dependency error: {}", name, e));
                    }
                }
            }
            Err(e) => {
                messages.push(format!("   ✗ {}: parse error: {}", name, e));
            }
        }
    }
    messages
}

#[cfg(test)]
mod tests {
    use super::copy_skill;
    use std::fs;

    fn skill_with_readme(dir: &std::path::Path) {
        fs::write(dir.join("SKILL.md"), "---\nname: demo\n---\n中文说明\n").expect("skill md");
        let scripts = dir.join("scripts");
        fs::create_dir_all(&scripts).expect("scripts");
        fs::write(scripts.join("报告.py"), "print('中文')\n").expect("script");
    }

    #[test]
    fn copy_skill_keeps_unicode_script_inside_the_skill_directory() {
        let src = tempfile::tempdir().expect("src");
        let dest_root = tempfile::tempdir().expect("dest");
        skill_with_readme(src.path());

        copy_skill(src.path(), &dest_root.path().join("demo")).expect("copy");

        assert_eq!(
            fs::read_to_string(dest_root.path().join("demo/scripts/报告.py")).expect("read"),
            "print('中文')\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn copy_skill_rejects_symlink_file_that_points_outside_the_skill_directory() {
        let src = tempfile::tempdir().expect("src");
        let dest_root = tempfile::tempdir().expect("dest");
        let dest = dest_root.path().join("demo");
        fs::create_dir_all(&dest).expect("existing dest");
        fs::write(dest.join("keep.txt"), "已安装").expect("existing file");
        skill_with_readme(src.path());
        let outside = tempfile::NamedTempFile::new().expect("outside");
        fs::write(outside.path(), "保留 中文").expect("seed outside");
        std::os::unix::fs::symlink(outside.path(), src.path().join("leak")).expect("symlink");

        let err = copy_skill(src.path(), &dest).expect_err("symlink file must fail");

        assert!(err.to_string().contains("symlink"), "err={err}");
        assert_eq!(
            fs::read_to_string(outside.path()).expect("outside unchanged"),
            "保留 中文"
        );
        assert_eq!(
            fs::read_to_string(dest.join("keep.txt")).expect("dest unchanged"),
            "已安装"
        );
        assert!(!dest.join("leak").exists());
    }

    #[cfg(unix)]
    #[test]
    fn copy_skill_rejects_symlink_directory_that_points_outside_the_skill_directory() {
        let src = tempfile::tempdir().expect("src");
        let dest_root = tempfile::tempdir().expect("dest");
        skill_with_readme(src.path());
        let outside = tempfile::tempdir().expect("outside dir");
        fs::write(outside.path().join("secret.txt"), "保留 中文").expect("secret");
        std::os::unix::fs::symlink(outside.path(), src.path().join("linked")).expect("symlink dir");

        let err = copy_skill(src.path(), &dest_root.path().join("demo"))
            .expect_err("symlink dir must fail");

        assert!(err.to_string().contains("symlink"), "err={err}");
        assert_eq!(
            fs::read_to_string(outside.path().join("secret.txt")).expect("secret unchanged"),
            "保留 中文"
        );
        assert!(!dest_root.path().join("demo/linked/secret.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn copy_skill_copies_an_in_tree_symlink_and_stops_a_directory_cycle() {
        let src = tempfile::tempdir().expect("src");
        let dest_root = tempfile::tempdir().expect("dest");
        skill_with_readme(src.path());
        std::os::unix::fs::symlink("报告.py", src.path().join("scripts/alias.py")).expect("alias");
        std::os::unix::fs::symlink(".", src.path().join("loop")).expect("cycle");

        copy_skill(src.path(), &dest_root.path().join("demo")).expect("copy");

        let dest = dest_root.path().join("demo");
        assert_eq!(
            fs::read_to_string(dest.join("scripts/alias.py")).expect("alias bytes"),
            "print('中文')\n"
        );
        assert!(dest.join("SKILL.md").is_file());
        assert!(!dest.join("loop/loop/loop/SKILL.md").exists());
    }
}
