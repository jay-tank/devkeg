use crate::adapter::BackendAdapter;
use crate::model::{DevkegError, Outcome, Version};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pm { Apt, Dnf, Pacman, None }

/// Choose the package manager from the OS family (from osinfo).
pub fn pm_for_family(family: &str) -> Pm {
    match family {
        "debian" => Pm::Apt,
        "rhel" => Pm::Dnf,
        "arch" => Pm::Pacman,
        _ => Pm::None,
    }
}

pub struct DistroAdapter<'a> {
    pub runner: &'a dyn CommandRunner,
    pub pm: Pm,
    pub is_root: bool, // when false, root actions are prefixed with pkexec
}

impl<'a> DistroAdapter<'a> {
    /// Build the argv for an action. Returns (program, args_owned).
    fn argv(&self, verb: &str, pkg: &str) -> Result<(String, Vec<String>), DevkegError> {
        let base: Vec<String> = match (self.pm, verb) {
            (Pm::Apt, "install") => vec!["apt-get".into(), "install".into(), "-y".into(), pkg.into()],
            (Pm::Apt, "uninstall") => vec!["apt-get".into(), "remove".into(), "-y".into(), pkg.into()],
            (Pm::Apt, "update") => vec!["apt-get".into(), "install".into(), "--only-upgrade".into(), "-y".into(), pkg.into()],
            (Pm::Dnf, "install") => vec!["dnf".into(), "install".into(), "-y".into(), pkg.into()],
            (Pm::Dnf, "uninstall") => vec!["dnf".into(), "remove".into(), "-y".into(), pkg.into()],
            (Pm::Dnf, "update") => vec!["dnf".into(), "upgrade".into(), "-y".into(), pkg.into()],
            (Pm::Pacman, "install") => vec!["pacman".into(), "-S".into(), "--noconfirm".into(), pkg.into()],
            (Pm::Pacman, "uninstall") => vec!["pacman".into(), "-R".into(), "--noconfirm".into(), pkg.into()],
            (Pm::Pacman, "update") => vec!["pacman".into(), "-S".into(), "--noconfirm".into(), pkg.into()],
            (Pm::None, _) => return Err(DevkegError::Unsupported { reason: "no supported package manager".into() }),
            _ => return Err(DevkegError::Unsupported { reason: format!("unsupported verb '{verb}'") }),
        };
        if self.is_root {
            Ok((base[0].clone(), base[1..].to_vec()))
        } else {
            // pkexec <pm> <args...>  — explicit privilege prompt, no silent sudo
            Ok(("pkexec".into(), base))
        }
    }
    fn exec(&self, verb: &str, pkg: &str) -> Result<Outcome, DevkegError> {
        let (prog, args) = self.argv(verb, pkg)?;
        let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let out = self.runner.run(&prog, &refs);
        if out.code == 127 { return Err(DevkegError::BackendUnavailable { backend: prog }); }
        if out.code != 0 { return Err(DevkegError::CommandFailed { stderr: out.stderr }); }
        Ok(Outcome { code: out.code, stdout: out.stdout, stderr: out.stderr })
    }
}

impl<'a> BackendAdapter for DistroAdapter<'a> {
    fn name(&self) -> &'static str { "distro" }
    fn is_available(&self) -> bool { self.pm != Pm::None }
    fn latest(&self, _def: &ToolDef) -> Result<Version, DevkegError> {
        // Distro "latest" == whatever the repo ships; not queried in P1.
        Err(DevkegError::Unsupported { reason: "distro latest not queried in P1".into() })
    }
    fn install(&self, def: &ToolDef, _v: Option<&Version>) -> Result<Outcome, DevkegError> { self.exec("install", &def.name) }
    fn update(&self, def: &ToolDef) -> Result<Outcome, DevkegError> { self.exec("update", &def.name) }
    fn uninstall(&self, def: &ToolDef) -> Result<Outcome, DevkegError> { self.exec("uninstall", &def.name) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{CmdOutput, MockRunner};
    use std::collections::HashMap;

    fn def() -> ToolDef {
        ToolDef { name: "git".into(), category: "base".into(), detect_cmd: "git".into(), detect_args: vec![], backend: "distro".into() }
    }

    #[test]
    fn pm_mapping() {
        assert_eq!(pm_for_family("debian"), Pm::Apt);
        assert_eq!(pm_for_family("rhel"), Pm::Dnf);
        assert_eq!(pm_for_family("arch"), Pm::Pacman);
        assert_eq!(pm_for_family("unknown"), Pm::None);
    }
    #[test]
    fn root_apt_install_argv_has_no_pkexec() {
        let a = DistroAdapter { runner: &MockRunner { responses: HashMap::new(), missing: vec![] }, pm: Pm::Apt, is_root: true };
        let (prog, args) = a.argv("install", "git").unwrap();
        assert_eq!(prog, "apt-get");
        assert_eq!(args, vec!["install", "-y", "git"]);
    }
    #[test]
    fn nonroot_prefixes_pkexec() {
        let a = DistroAdapter { runner: &MockRunner { responses: HashMap::new(), missing: vec![] }, pm: Pm::Apt, is_root: false };
        let (prog, args) = a.argv("install", "git").unwrap();
        assert_eq!(prog, "pkexec");
        assert_eq!(args[0], "apt-get");
    }
    #[test]
    fn install_success_via_mock() {
        let mut r = HashMap::new();
        r.insert("apt-get".to_string(), CmdOutput { code: 0, stdout: "ok".into(), stderr: String::new() });
        let a = DistroAdapter { runner: &MockRunner { responses: r, missing: vec![] }, pm: Pm::Apt, is_root: true };
        assert!(a.install(&def(), None).is_ok());
    }
    #[test]
    fn none_pm_unsupported() {
        let a = DistroAdapter { runner: &MockRunner { responses: HashMap::new(), missing: vec![] }, pm: Pm::None, is_root: true };
        assert!(matches!(a.install(&def(), None), Err(DevkegError::Unsupported { .. })));
    }
}
