use crate::detect::detect_tool;
use crate::model::{DetectState, DevkegError, Outcome, Version};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

/// Uniform contract the operations layer calls; each backend implements it.
pub trait BackendAdapter {
    fn name(&self) -> &'static str;
    fn is_available(&self) -> bool;
    fn latest(&self, def: &ToolDef) -> Result<Version, DevkegError>;
    fn install(&self, def: &ToolDef, version: Option<&Version>) -> Result<Outcome, DevkegError>;
    fn update(&self, def: &ToolDef) -> Result<Outcome, DevkegError>;
    fn uninstall(&self, def: &ToolDef) -> Result<Outcome, DevkegError>;

    /// Verify presence after an action and return the detected version, if any.
    /// `None` means "not present".
    ///
    /// Default (used by distro / system installs): detect via bare PATH, since
    /// system packages land on PATH. The mise backend overrides this because its
    /// shims are usually NOT on a GUI process's PATH — it verifies via mise itself.
    fn verify(&self, def: &ToolDef, verify_runner: &dyn CommandRunner) -> Option<Version> {
        match detect_tool(verify_runner, def).detect {
            DetectState::Installed { current } => Some(current),
            _ => None,
        }
    }
}

/// Pick an adapter by the registry entry's `backend` field.
pub fn select_adapter<'a>(
    def: &ToolDef,
    mise: &'a dyn BackendAdapter,
    distro: &'a dyn BackendAdapter,
) -> Result<&'a dyn BackendAdapter, DevkegError> {
    match def.backend.as_str() {
        "mise" => Ok(mise),
        "distro" => Ok(distro),
        other => Err(DevkegError::Unsupported { reason: format!("unknown backend '{other}'") }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dummy(&'static str);
    impl BackendAdapter for Dummy {
        fn name(&self) -> &'static str { self.0 }
        fn is_available(&self) -> bool { true }
        fn latest(&self, _: &ToolDef) -> Result<Version, DevkegError> { Ok(Version("0".into())) }
        fn install(&self, _: &ToolDef, _: Option<&Version>) -> Result<Outcome, DevkegError> { unimplemented!() }
        fn update(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { unimplemented!() }
        fn uninstall(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { unimplemented!() }
    }
    fn def(backend: &str) -> ToolDef {
        ToolDef { name: "x".into(), category: "c".into(), detect_cmd: "x".into(), detect_args: vec![], backend: backend.into() }
    }
    #[test]
    fn selects_mise() {
        let m = Dummy("mise"); let d = Dummy("distro");
        assert_eq!(select_adapter(&def("mise"), &m, &d).unwrap().name(), "mise");
    }
    #[test]
    fn selects_distro() {
        let m = Dummy("mise"); let d = Dummy("distro");
        assert_eq!(select_adapter(&def("distro"), &m, &d).unwrap().name(), "distro");
    }
    #[test]
    fn rejects_unknown_backend() {
        let m = Dummy("mise"); let d = Dummy("distro");
        assert!(select_adapter(&def("brew"), &m, &d).is_err());
    }
}
