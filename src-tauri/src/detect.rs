use crate::model::{DetectState, ToolStatus, Version};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

/// Extract a version-looking sequence from a single token.
///
/// Strips any leading non-digit prefix (e.g. `go`, `v`) and captures the run of
/// version characters starting at the first digit. Requires at least
/// `major.minor` (both numeric) so hashes ("8bab26f4f") and dateish tokens
/// ("2026-07-14") are rejected.
fn extract_version(token: &str) -> Option<String> {
    let chars: Vec<char> = token.chars().collect();
    let start = chars.iter().position(|c| c.is_ascii_digit())?;
    let mut end = start;
    while end < chars.len() {
        let c = chars[end];
        if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '+' {
            end += 1;
        } else {
            break;
        }
    }
    let cand: String = chars[start..end].iter().collect();
    // Validate leading major.minor from the numeric-dotted core (before any pre-release).
    let core = cand.split(|c| c == '-' || c == '+').next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    let numeric = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if parts.len() >= 2 && numeric(parts[0]) && numeric(parts[1]) {
        Some(cand)
    } else {
        None
    }
}

/// Extract the first version-looking token from arbitrary --version output.
/// Handles go-style (`go1.22.1`), `v`-prefixed, and version-embedded-in-line forms.
pub fn parse_version(output: &str) -> Option<Version> {
    output
        .split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == ')')
        .find_map(extract_version)
        .map(Version)
}

pub fn detect_tool(runner: &dyn CommandRunner, def: &ToolDef) -> ToolStatus {
    let args: Vec<&str> = def.detect_args.iter().map(|s| s.as_str()).collect();
    let out = runner.run(&def.detect_cmd, &args);
    // Parse combined stdout+stderr FIRST: many tools print --version to stderr
    // or exit non-zero yet still emit a usable version string.
    let detect = match parse_version(&format!("{} {}", out.stdout, out.stderr)) {
        Some(v) => DetectState::Installed { current: v },
        None if out.code == 127 => DetectState::NotInstalled,
        None if out.code != 0 => DetectState::NeedsReview { reason: format!("exit {}", out.code) },
        None => DetectState::NeedsReview { reason: "could not parse version".into() },
    };
    ToolStatus { name: def.name.clone(), category: def.category.clone(), detect }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_python() { assert_eq!(parse_version("Python 3.12.4"), Some(Version("3.12.4".into()))); }
    #[test]
    fn parses_node_with_v() { assert_eq!(parse_version("v22.3.0"), Some(Version("22.3.0".into()))); }
    #[test]
    fn parses_git() { assert_eq!(parse_version("git version 2.45.1"), Some(Version("2.45.1".into()))); }
    #[test]
    fn none_when_absent() { assert_eq!(parse_version("command not found"), None); }
    #[test]
    fn parses_go_style() { assert_eq!(parse_version("go version go1.22.1 linux/amd64"), Some(Version("1.22.1".into()))); }
    #[test]
    fn prefers_real_version_over_dateish_and_hash() {
        // rustc prints a build hash and a date; the real version must win.
        assert_eq!(parse_version("rustc 1.97.1 (8bab26f4f 2026-07-14)"), Some(Version("1.97.1".into())));
    }
    #[test]
    fn ignores_leading_date_line() {
        // A dateish leading token (no dot) must not latch; the real version wins.
        assert_eq!(parse_version("2026-07-14 build tool 4.9.2"), Some(Version("4.9.2".into())));
    }
    #[test]
    fn parses_prerelease() { assert_eq!(parse_version("mytool v1.2.0-rc1"), Some(Version("1.2.0-rc1".into()))); }
}

#[cfg(test)]
mod detect_tool_tests {
    use super::*;
    use crate::runner::{CmdOutput, MockRunner};
    use std::collections::HashMap;

    fn python_def() -> ToolDef {
        ToolDef { name: "python".into(), category: "language".into(),
                  detect_cmd: "python3".into(), detect_args: vec!["--version".into()], backend: "mise".into() }
    }

    #[test]
    fn installed_when_version_parses() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.12.4".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        let s = detect_tool(&m, &python_def());
        assert_eq!(s.detect, DetectState::Installed { current: Version("3.12.4".into()) });
    }
    #[test]
    fn not_installed_when_missing() {
        let m = MockRunner { responses: HashMap::new(), missing: vec!["python3".into()] };
        let s = detect_tool(&m, &python_def());
        assert_eq!(s.detect, DetectState::NotInstalled);
    }
    #[test]
    fn installed_when_version_on_stderr_and_nonzero_exit() {
        // e.g. a tool that writes --version to stderr and exits 1.
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 1, stdout: String::new(), stderr: "Python 3.11.9".into() });
        let m = MockRunner { responses: r, missing: vec![] };
        let s = detect_tool(&m, &python_def());
        assert_eq!(s.detect, DetectState::Installed { current: Version("3.11.9".into()) });
    }
    #[test]
    fn needs_review_when_nonzero_and_no_version() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 2, stdout: String::new(), stderr: "usage error".into() });
        let m = MockRunner { responses: r, missing: vec![] };
        let s = detect_tool(&m, &python_def());
        assert!(matches!(s.detect, DetectState::NeedsReview { .. }));
    }
}
