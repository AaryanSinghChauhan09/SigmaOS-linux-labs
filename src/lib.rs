//! SigmaOS-linux-labs — kernel self-test & debugging tooling inventory.
//!
//! Inspired by kernel selftests (tools/testing/selftests) and
//! linux-tools packages: reports available perf, bpftool, kselftest,
//! and per-kernel-version tool dirs.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct Tool {
    pub name: String,
    pub path: String,
    pub kind: &'static str, // "perf" | "bpf" | "selftest" | "debug"
}

/// Scan a tools root (e.g. /usr/lib/linux-tools/<ver>) for binaries.
pub fn scan_tools_dir(dir: &Path) -> Vec<Tool> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        // skip libs/.so/debug files
        if name.contains('.') || name.starts_with("lib") {
            continue;
        }
        let kind = if name.starts_with("perf") {
            "perf"
        } else if name.contains("bpf") {
            "bpf"
        } else if name.contains("test") || name.contains("selftest") {
            "selftest"
        } else {
            "debug"
        };
        out.push(Tool {
            name,
            path: p.to_string_lossy().to_string(),
            kind,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// List linux-tools version dirs.
pub fn tools_versions(root: &Path) -> Vec<String> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                v.push(e.file_name().to_string_lossy().to_string());
            }
        }
    }
    v.sort();
    v
}

/// Check for kselftest presence for a kernel release.
pub fn kselftest_path(root: &Path, kver: &str) -> Option<String> {
    for base in ["/usr/lib/linux-kselftest-", "/usr/src/linux-headers-"] {
        let d = format!("{base}{kver}");
        if root.join(d.trim_start_matches('/')).is_dir() {
            return Some(d);
        }
    }
    // fallback: tools/testing/selftests under headers build dir
    let h = format!("/lib/modules/{kver}/build/tools/testing/selftests");
    if root.join(h.trim_start_matches('/')).is_dir() {
        Some(h)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn scans_tools() {
        let d = std::env::temp_dir().join("ll-tools");
        fs::remove_dir_all(&d).ok();
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("perf"), "").unwrap();
        fs::write(d.join("bpftool"), "").unwrap();
        fs::write(d.join("libperf.so"), "").unwrap();
        let t = scan_tools_dir(&d);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].kind, "bpf");
        fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn versions_sorted() {
        let d = std::env::temp_dir().join("ll-versions");
        fs::remove_dir_all(&d).ok();
        fs::create_dir_all(d.join("7.0.0-30")).unwrap();
        fs::create_dir_all(d.join("7.0.0-28")).unwrap();
        assert_eq!(tools_versions(&d), vec!["7.0.0-28", "7.0.0-30"]);
        fs::remove_dir_all(&d).ok();
    }
}
