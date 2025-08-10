use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};


// --- NEW: pretty timestamp via chrono ---
use chrono::{SecondsFormat, Utc};

// ===== Logging (readable TSV) =====

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Open logfile.txt safely and write header if empty/new.

fn open_log() -> io::Result<File> {
    let log_path = Path::new("logfile.txt");
    if fs::symlink_metadata(log_path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
    {
        eprintln!("[warn] logfile.txt is a symlink; logging disabled.");
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "logfile is a symlink",
        ));
    }

    // Create/append and add header if file is empty
    let mut f = OpenOptions::new().create(true).append(true).open(log_path)?;
    let need_header = fs::metadata(log_path).map(|m| m.len() == 0).unwrap_or(true);
    if need_header {
        writeln!(f, "time\tlevel\taction\tsrc\tdst\tstatus\tdetail")?;
    }
    Ok(f)
}

/// Write a single TSV line. Tabs/newlines in detail are normalized.
fn log_tsv(
    level: &str,
    action: &str,
    src: Option<&Path>,
    dst: Option<&Path>,
    status: &str,
    detail: &str,
) {
    let src_s = src.map(|p| p.display().to_string()).unwrap_or_default();
    let dst_s = dst.map(|p| p.display().to_string()).unwrap_or_default();
    let clean = detail.replace('\t', " ").replace('\n', " ").replace('\r', " ");
    if let Ok(mut f) = open_log() {
        let _ = writeln!(
            f,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            now_iso(),
            level,
            action,
            src_s,
            dst_s,
            status,
            clean
        );
    }
}

// ===== Filename / path validation =====

/// Accept only a *simple file name* (no directories, no prefixes, no `..`).
fn validate_filename_only(input: &str) -> io::Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty filename"));
    }
    if trimmed.len() > 200 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "filename too long",
        ));
    }
    let p = Path::new(trimmed);
    let mut comps = p.components();

    // First and only component must be Normal("name")
    let first = match comps.next() {
        Some(Component::Normal(os)) => os.to_string_lossy().into_owned(),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "filename must not contain directories or prefixes",
            ))
        }
    };
    if comps.next().is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "filename must not contain path separators",
        ));
    }
    if first == "." || first == ".." {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid filename",
        ));
    }
    Ok(first)
}

/// Resolve into current directory after validation.
fn in_cwd(name: &str) -> io::Result<PathBuf> {
    let cwd = env::current_dir()?.canonicalize()?;
    Ok(cwd.join(name))
}
