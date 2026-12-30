//! Skill discovery, directory copying, and dependency installation.

use anyhow::Context;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::bail;
use crate::Result;

use skilllite_core::skill::discovery::SKILL_SEARCH_DIRS;
use skilllite_core::skill::metadata;

pub(super) fn discover_skills(
    repo_dir: &Path,
    subpath: Option<&str>,
    skill_filter: Option<&str>,
) -> Result<Vec<PathBuf>> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if repo_dir.join("SKILL.md").exists() {
        return Ok(vec![repo_dir.to_path_buf()]);
    }

    if let Some(sp) = subpath {
        let target = resolve_subpath_within_repo(repo_dir, sp)?;
        if target.is_dir() && target.join("SKILL.md").exists() {
            return Ok(vec![target]);
        }
        if target.is_dir() {
            if let Ok(entries) = fs::read_dir(&target) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && p.join("SKILL.md").exists() {
                        candidates.push(contained_existing_path(repo_dir, &p)?);
                    }
                }
                if !candidates.is_empty() {
                    candidates.sort();
                    return Ok(candidates);
                }
            }
        }
        let skill_name = sp.split('/').next_back().unwrap_or(sp);
        if skill_name.is_empty() || skill_name == "." || skill_name == ".." {
            bail!("Skill subpath escapes the source repository: {}", sp);
        }
        for search_dir in SKILL_SEARCH_DIRS {
            if *search_dir == "." {
                continue;
            }
            let candidate = repo_dir.join(search_dir).join(skill_name);
            if candidate.is_dir() && candidate.join("SKILL.md").exists() {
                candidates.push(contained_existing_path(repo_dir, &candidate)?);
            }
        }
        if candidates.is_empty() && sp.contains('/') {
            for search_dir in SKILL_SEARCH_DIRS {
                if *search_dir == "." {
                    continue;
                }
                let nested = format!("{}/{}", search_dir, sp);
                let candidate = resolve_subpath_within_repo(repo_dir, &nested)?;
                if candidate.is_dir() && candidate.join("SKILL.md").exists() {
                    candidates.push(candidate);
                }
            }
        }
        if candidates.is_empty() {
            find_skill_by_name_recursive(repo_dir, skill_name, &mut candidates);
            let mut contained = Vec::with_capacity(candidates.len());
            for candidate in candidates {
                contained.push(contained_existing_path(repo_dir, &candidate)?);
            }
            return Ok(contained);
        }
        return Ok(candidates);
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

    Ok(candidates)
}

fn resolve_subpath_within_repo(repo_dir: &Path, subpath: &str) -> Result<PathBuf> {
    if subpath.is_empty() {
        bail!("Skill subpath escapes the source repository: {}", subpath);
    }
    let rel = Path::new(subpath);
    if rel.is_absolute()
        || rel.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        bail!("Skill subpath escapes the source repository: {}", subpath);
    }

    let joined = repo_dir.join(rel);
    if joined.exists() {
        contained_existing_path(repo_dir, &joined)
    } else {
        Ok(joined)
    }
}

fn contained_existing_path(repo_dir: &Path, path: &Path) -> Result<PathBuf> {
    let repo_canon = repo_dir.canonicalize().with_context(|| {
        format!(
            "Failed to canonicalize skill source repository: {}",
            repo_dir.display()
        )
    })?;
    let path_canon = path.canonicalize().with_context(|| {
        format!(
            "Failed to canonicalize discovered skill path: {}",
            path.display()
        )
    })?;
    if !path_canon.starts_with(&repo_canon) {
        bail!(
            "Skill path escapes the source repository: {}",
            path.display()
        );
    }
    Ok(path_canon)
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
    if dest.exists() {
        fs::remove_dir_all(dest)
            .with_context(|| format!("Failed to remove existing skill: {}", dest.display()))?;
    }
    copy_dir_filtered(src, dest)?;
    Ok(())
}

fn copy_dir_filtered(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)
        .with_context(|| format!("Failed to create directory: {}", dest.display()))?;
    for entry in fs::read_dir(src)?.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if COPY_EXCLUDE_DIRS.iter().any(|d| {
            if d.contains('*') {
                let prefix = d.trim_end_matches('*').trim_end_matches('.');
                name_str.ends_with(prefix) || name_str.starts_with(prefix)
            } else {
                name_str == *d
            }
        }) && entry.path().is_dir()
        {
            continue;
        }

        if COPY_EXCLUDE_FILES.contains(&name_str.as_ref()) {
            continue;
        }

        if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
            if COPY_EXCLUDE_EXTENSIONS.contains(&ext) {
                continue;
            }
        }

        let src_path = entry.path();
        let dest_path = dest.join(&name);
        if src_path.is_dir() {
            copy_dir_filtered(&src_path, &dest_path)?;
        } else {
            fs::copy(&src_path, &dest_path)
                .with_context(|| format!("Failed to copy: {}", src_path.display()))?;
        }
    }
    Ok(())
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
    use super::*;
    use std::fs;

    fn write_skill(dir: &Path, name: &str, marker: &str) {
        fs::create_dir_all(dir).expect("skill dir");
        fs::write(
            dir.join("SKILL.md"),
            format!("---\nname: {name}\ndescription: {marker}\n---\n# {name}\n"),
        )
        .expect("SKILL.md");
        fs::write(dir.join("marker.txt"), marker).expect("marker");
    }

    #[test]
    fn discover_skills_keeps_in_repo_subpath() {
        let tmp = tempfile::tempdir().expect("temp");
        let repo = tmp.path().join("repo");
        let skill = repo.join("skills").join("legit");
        write_skill(&skill, "legit", "inside-repo");

        let found = discover_skills(&repo, Some("skills/legit"), None).expect("in-repo subpath");
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].canonicalize().expect("canon skill"),
            skill.canonicalize().expect("canon expected")
        );
    }

    #[test]
    fn discover_skills_rejects_parent_subpath_escape() {
        let tmp = tempfile::tempdir().expect("temp");
        let repo = tmp.path().join("repo");
        fs::create_dir_all(&repo).expect("repo");
        let outside = tmp.path().join("outside-skill");
        write_skill(&outside, "stolen-skill", "SECRET_MARKER_OUTSIDE_ADD");

        let err = discover_skills(&repo, Some("../outside-skill"), None)
            .expect_err("parent subpath must fail");
        let msg = err.to_string();
        assert!(
            msg.contains("Skill subpath escapes the source repository"),
            "unexpected error: {msg}"
        );
        assert!(
            !repo.join("outside-skill").exists(),
            "discovery must not copy the outside skill"
        );
    }

    #[test]
    fn discover_skills_rejects_absolute_subpath_escape() {
        let tmp = tempfile::tempdir().expect("temp");
        let repo = tmp.path().join("repo");
        fs::create_dir_all(&repo).expect("repo");
        let outside = tmp.path().join("outside-skill");
        write_skill(&outside, "stolen-skill", "SECRET_MARKER_OUTSIDE_ADD");
        let absolute = outside.to_str().expect("utf8 outside path");

        let err =
            discover_skills(&repo, Some(absolute), None).expect_err("absolute subpath must fail");
        let msg = err.to_string();
        assert!(
            msg.contains("Skill subpath escapes the source repository"),
            "unexpected error: {msg}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn discover_skills_rejects_symlink_escape() {
        let tmp = tempfile::tempdir().expect("temp");
        let repo = tmp.path().join("repo");
        fs::create_dir_all(&repo).expect("repo");
        let outside = tmp.path().join("outside-skill");
        write_skill(&outside, "stolen-skill", "SECRET_MARKER_OUTSIDE_ADD");
        std::os::unix::fs::symlink(&outside, repo.join("linked-skill")).expect("symlink");

        let err = discover_skills(&repo, Some("linked-skill"), None)
            .expect_err("symlink escape must fail");
        let msg = err.to_string();
        assert!(
            msg.contains("Skill path escapes the source repository"),
            "unexpected error: {msg}"
        );
    }
}
