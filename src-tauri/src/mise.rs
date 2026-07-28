use crate::adapter::BackendAdapter;
use crate::model::{DevkegError, Outcome, Version};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

pub struct MiseAdapter<'a> { pub runner: &'a dyn CommandRunner }

impl<'a> MiseAdapter<'a> {
    fn run(&self, args: &[&str]) -> Result<Outcome, DevkegError> {
        let out = self.runner.run("mise", args);
        if out.code == 127 { return Err(DevkegError::BackendUnavailable { backend: "mise".into() }); }
        if out.code != 0 { return Err(DevkegError::CommandFailed { stderr: out.stderr }); }
        Ok(Outcome { code: out.code, stdout: out.stdout, stderr: out.stderr })
    }
}

impl<'a> BackendAdapter for MiseAdapter<'a> {
    fn name(&self) -> &'static str { "mise" }
    fn is_available(&self) -> bool { self.runner.run("mise", &["--version"]).code == 0 }
    fn latest(&self, def: &ToolDef) -> Result<Version, DevkegError> {
        let out = self.run(&["latest", &def.name])?;
        let v = out.stdout.trim();
        if v.is_empty() { return Err(DevkegError::ParseFailed { detail: "empty latest".into() }); }
        Ok(Version(v.to_string()))
    }
    fn install(&self, def: &ToolDef, version: Option<&Version>) -> Result<Outcome, DevkegError> {
        let spec = match version { Some(v) => format!("{}@{}", def.name, v.0), None => format!("{}@latest", def.name) };
        // install then activate globally so the tool is on PATH via mise shims (user-space)
        self.run(&["install", &spec])?;
        self.run(&["use", "-g", &spec])
    }
    fn update(&self, def: &ToolDef) -> Result<Outcome, DevkegError> {
        let spec = format!("{}@latest", def.name);
        self.run(&["install", &spec])?;
        self.run(&["use", "-g", &spec])
    }
    fn uninstall(&self, def: &ToolDef) -> Result<Outcome, DevkegError> {
        self.run(&["uninstall", &def.name])
    }

    /// Source of truth for mise-managed tools is mise itself, not bare PATH:
    /// mise shims usually aren't on a GUI process's PATH, so a PATH probe gives
    /// false "not installed" (or reads a different pre-existing binary).
    fn verify(&self, def: &ToolDef, _verify_runner: &dyn CommandRunner) -> Option<Version> {
        // Presence: `mise which <tool>` exits 0 and prints the resolved path.
        let which = self.runner.run("mise", &["which", &def.name]);
        if which.code == 0 {
            // Best-effort version: run the mise-resolved binary with the detect args.
            let path = which.stdout.trim();
            if !path.is_empty() {
                let args: Vec<&str> = def.detect_args.iter().map(|s| s.as_str()).collect();
                let out = self.runner.run(path, &args);
                if let Some(v) = crate::detect::parse_version(&format!("{} {}", out.stdout, out.stderr)) {
                    return Some(v);
                }
            }
            return Some(Version("installed".into()));
        }
        // Secondary presence signal: `mise ls --installed <tool>`.
        let ls = self.runner.run("mise", &["ls", "--installed", &def.name]);
        if ls.code == 0 && !ls.stdout.trim().is_empty() {
            return crate::detect::parse_version(&ls.stdout).or(Some(Version("installed".into())));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{CmdOutput, MockRunner};
    use std::collections::HashMap;

    fn def() -> ToolDef {
        ToolDef { name: "node".into(), category: "language".into(), detect_cmd: "node".into(), detect_args: vec!["--version".into()], backend: "mise".into() }
    }
    fn ok(stdout: &str) -> CmdOutput { CmdOutput { code: 0, stdout: stdout.into(), stderr: String::new() } }

    #[test]
    fn latest_parses_stdout() {
        let mut r = HashMap::new();
        r.insert("mise".to_string(), ok("22.3.0\n"));
        let m = MiseAdapter { runner: &MockRunner { responses: r, missing: vec![] } };
        assert_eq!(m.latest(&def()).unwrap(), Version("22.3.0".into()));
    }
    #[test]
    fn is_available_true_when_version_ok() {
        let mut r = HashMap::new();
        r.insert("mise".to_string(), ok("2026.7.1"));
        let m = MiseAdapter { runner: &MockRunner { responses: r, missing: vec![] } };
        assert!(m.is_available());
    }
    #[test]
    fn install_errs_when_mise_missing() {
        let m = MiseAdapter { runner: &MockRunner { responses: HashMap::new(), missing: vec!["mise".into()] } };
        assert!(matches!(m.install(&def(), None), Err(DevkegError::BackendUnavailable { .. })));
    }
    #[test]
    fn verify_present_via_mise_which() {
        // `mise which node` exits 0 → present (version best-effort).
        let mut r = HashMap::new();
        r.insert("mise".to_string(), ok("/root/.local/share/mise/installs/node/22.3.0/bin/node\n"));
        let m = MiseAdapter { runner: &MockRunner { responses: r, missing: vec![] } };
        let mock = MockRunner { responses: HashMap::new(), missing: vec![] };
        assert!(m.verify(&def(), &mock).is_some(), "mise which exit 0 must count as present");
    }
    #[test]
    fn verify_absent_when_mise_missing() {
        let m = MiseAdapter { runner: &MockRunner { responses: HashMap::new(), missing: vec!["mise".into()] } };
        let mock = MockRunner { responses: HashMap::new(), missing: vec![] };
        assert!(m.verify(&def(), &mock).is_none());
    }
    #[test]
    fn install_ok_returns_outcome() {
        let mut r = HashMap::new();
        r.insert("mise".to_string(), ok("installed"));
        let m = MiseAdapter { runner: &MockRunner { responses: r, missing: vec![] } };
        assert!(m.install(&def(), Some(&Version("22.3.0".into()))).is_ok());
    }
}
