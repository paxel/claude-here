//! Each project's own part of the container's `~/.claude` (here-1046).
//!
//! The container home (`HostPaths::container_home`) is shared by every
//! session: settings, skills, plugins and `.claude.json`. What a session
//! leaves behind about its work, the transcripts, the prompt history, file
//! history, pastes, shell snapshots and session environments, lives per
//! project under `HostPaths::project_state` and is mounted over the shared
//! paths, so a session sees its own project's state and nothing of another's.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::docker::Mount;
use crate::paths::HostPaths;
use crate::run::{claude_project_dir_name, has_conversation};

/// Directories of `~/.claude` that are kept per project.
pub const DIRS: &[&str] = &[
    "projects",
    "file-history",
    "paste-cache",
    "shell-snapshots",
    "session-env",
];

/// Files of `~/.claude` that are kept per project.
pub const FILES: &[&str] = &["history.jsonl"];

/// The host directory holding the state of the project at container path `cwd`.
pub fn dir(paths: &HostPaths, cwd: &Path) -> PathBuf {
    paths.project_state(&claude_project_dir_name(cwd))
}

/// The mounts that lay the project's state over the shared `~/.claude` at
/// `claude_dir` (the container path). Pure: [`prepare`] creates the sources.
pub fn mounts(paths: &HostPaths, cwd: &Path, claude_dir: &Path) -> Vec<Mount> {
    let state = dir(paths, cwd);
    DIRS.iter()
        .chain(FILES)
        .map(|name| Mount::rw(state.join(name), claude_dir.join(name)))
        .collect()
}

/// Whether the project at container path `cwd` has a conversation to resume,
/// in its own state or, before its first run with per-project state, in the
/// shared home.
pub fn has_project_conversation(paths: &HostPaths, cwd: &Path) -> bool {
    has_conversation(&dir(paths, cwd), cwd) || has_conversation(&paths.container_home(), cwd)
}

/// Create the project's state, moving what the shared home holds about the
/// project into it on the first run: its transcript directory moves, and its
/// lines of `history.jsonl` are copied. Directories keyed by session stay in
/// the shared home, hidden by the mounts. Nothing is deleted.
pub fn prepare(paths: &HostPaths, cwd: &Path) -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    let state = dir(paths, cwd);
    let first = !state.exists();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&state)
        .with_context(|| format!("creating {}", state.display()))?;
    for name in DIRS {
        fs::create_dir_all(state.join(name))
            .with_context(|| format!("creating {}", state.join(name).display()))?;
    }
    let home = paths.container_home();
    fs::create_dir_all(&home).with_context(|| format!("creating {}", home.display()))?;
    if first {
        let key = claude_project_dir_name(cwd);
        let old = home.join("projects").join(&key);
        if old.is_dir() {
            fs::rename(&old, state.join("projects").join(&key))
                .with_context(|| format!("moving {}", old.display()))?;
        }
        copy_history(
            &home.join("history.jsonl"),
            &state.join("history.jsonl"),
            cwd,
        )?;
    }
    for name in FILES {
        // A bind-mounted file needs a file as its source and its target.
        for file in [state.join(name), home.join(name)] {
            if !file.exists() {
                fs::write(&file, "").with_context(|| format!("creating {}", file.display()))?;
            }
        }
    }
    Ok(())
}

/// Append the lines of the shared `history.jsonl` whose `project` is `cwd`.
fn copy_history(shared: &Path, own: &Path, cwd: &Path) -> Result<()> {
    let Ok(text) = fs::read_to_string(shared) else {
        return Ok(());
    };
    let project = cwd.to_string_lossy();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            serde_json::from_str::<serde_json::Value>(line).is_ok_and(|v| {
                v.get("project").and_then(serde_json::Value::as_str) == Some(project.as_ref())
            })
        })
        .collect();
    if lines.is_empty() {
        return Ok(());
    }
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(own)
        .with_context(|| format!("opening {}", own.display()))?;
    for line in lines {
        writeln!(f, "{line}").with_context(|| format!("writing {}", own.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(home: &Path) -> HostPaths {
        HostPaths::new(home.to_path_buf(), home.join("cfg"))
    }

    #[test]
    fn the_state_is_laid_over_the_shared_paths() {
        let p = HostPaths::new("/home/axel".into(), "/home/axel/.config/claude_here".into());
        let m = mounts(
            &p,
            Path::new("/home/ni/src/foo"),
            Path::new("/home/ni/.claude"),
        );
        let pairs: Vec<(String, String)> = m
            .iter()
            .map(|m| {
                (
                    m.host.display().to_string(),
                    m.container.display().to_string(),
                )
            })
            .collect();
        let state = "/home/axel/.config/claude_here/state/-home-ni-src-foo";
        for name in [
            "projects",
            "file-history",
            "paste-cache",
            "shell-snapshots",
            "session-env",
            "history.jsonl",
        ] {
            assert!(
                pairs.contains(&(
                    format!("{state}/{name}"),
                    format!("/home/ni/.claude/{name}")
                )),
                "{name} not mounted"
            );
        }
        assert!(m.iter().all(|m| !m.read_only));
    }

    #[test]
    fn the_first_run_moves_the_transcripts_and_copies_the_history() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let p = paths(tmp.path());
        let home = p.container_home();
        let cwd = Path::new("/home/ni/src/foo");
        let mine = home.join("projects/-home-ni-src-foo");
        let other = home.join("projects/-home-ni-src-bar");
        fs::create_dir_all(&mine)?;
        fs::create_dir_all(&other)?;
        fs::write(mine.join("a.jsonl"), "{}\n")?;
        fs::write(
            home.join("history.jsonl"),
            "{\"display\":\"one\",\"project\":\"/home/ni/src/foo\"}\n\
             {\"display\":\"two\",\"project\":\"/home/ni/src/bar\"}\n\
             not json\n\
             {\"display\":\"three\",\"project\":\"/home/ni/src/foo\"}\n",
        )?;
        assert!(has_project_conversation(&p, cwd));

        prepare(&p, cwd)?;
        let state = dir(&p, cwd);
        assert!(state.join("projects/-home-ni-src-foo/a.jsonl").exists());
        assert!(!mine.exists());
        assert!(other.exists(), "another project's transcripts stay");
        let history = fs::read_to_string(state.join("history.jsonl"))?;
        assert!(history.contains("\"one\"") && history.contains("\"three\""));
        assert!(!history.contains("\"two\""));
        assert!(
            fs::read_to_string(home.join("history.jsonl"))?.contains("\"one\""),
            "the shared history is copied, not cut"
        );
        for name in DIRS {
            assert!(state.join(name).is_dir());
        }
        assert!(has_project_conversation(&p, cwd));

        // Later runs leave everything where it is.
        fs::create_dir_all(&mine)?;
        fs::write(mine.join("late.jsonl"), "{}\n")?;
        prepare(&p, cwd)?;
        assert!(mine.join("late.jsonl").exists());
        assert_eq!(fs::read_to_string(state.join("history.jsonl"))?, history);
        Ok(())
    }

    #[test]
    fn a_new_project_gets_empty_state_and_files_to_mount() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir()?;
        let p = paths(tmp.path());
        let cwd = Path::new("/home/ni/new");
        assert!(!has_project_conversation(&p, cwd));
        prepare(&p, cwd)?;
        let state = dir(&p, cwd);
        assert_eq!(fs::read_to_string(state.join("history.jsonl"))?, "");
        assert!(p.container_home().join("history.jsonl").is_file());
        assert_eq!(fs::metadata(&state)?.permissions().mode() & 0o777, 0o700);
        Ok(())
    }
}
