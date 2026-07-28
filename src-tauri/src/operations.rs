use crate::adapter::BackendAdapter;
use crate::model::{DevkegError, OperationResult, Version};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action { Install, Update, Uninstall }

/// Run an action through the adapter, then VERIFY presence via the adapter's
/// verify strategy (mise verifies via mise; distro/system verifies via PATH).
pub fn run_action(
    action: Action,
    def: &ToolDef,
    adapter: &dyn BackendAdapter,
    verify_runner: &dyn CommandRunner,
    version: Option<&Version>,
) -> OperationResult {
    if !adapter.is_available() {
        return OperationResult::Failed {
            tool: def.name.clone(),
            error: DevkegError::BackendUnavailable { backend: adapter.name().to_string() },
            log: format!("{} backend unavailable", adapter.name()),
        };
    }
    // M3: for an update, capture the version BEFORE acting so we can report accurately.
    let before = if action == Action::Update { adapter.verify(def, verify_runner) } else { None };

    let exec = match action {
        Action::Install => adapter.install(def, version),
        Action::Update => adapter.update(def),
        Action::Uninstall => adapter.uninstall(def),
    };
    let outcome = match exec {
        Ok(o) => o,
        Err(e) => return OperationResult::Failed { tool: def.name.clone(), error: e, log: "action failed".into() },
    };
    // Verify via the adapter's own strategy.
    let present = adapter.verify(def, verify_runner);
    match action {
        Action::Uninstall => match present {
            None => OperationResult::Ok { tool: def.name.clone(), version: None, log: outcome.stdout },
            Some(_) => OperationResult::Failed { tool: def.name.clone(), error: DevkegError::CommandFailed { stderr: "still present after uninstall".into() }, log: outcome.stdout },
        },
        Action::Install => match present {
            Some(current) => OperationResult::Ok { tool: def.name.clone(), version: Some(current), log: outcome.stdout },
            None => OperationResult::Failed { tool: def.name.clone(), error: DevkegError::CommandFailed { stderr: "not detected after install".into() }, log: outcome.stdout },
        },
        Action::Update => match present {
            Some(current) => {
                let log = match &before {
                    Some(b) if b.0 == current.0 => format!("{} already up to date at {}", def.name, current.0),
                    Some(b) => format!("{} updated {} → {}", def.name, b.0, current.0),
                    None => format!("{} updated to {}", def.name, current.0),
                };
                OperationResult::Ok { tool: def.name.clone(), version: Some(current), log }
            }
            None => OperationResult::Failed { tool: def.name.clone(), error: DevkegError::CommandFailed { stderr: "not detected after update".into() }, log: outcome.stdout },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Outcome;
    use crate::runner::{CmdOutput, MockRunner};
    use std::collections::HashMap;

    struct OkAdapter;
    impl BackendAdapter for OkAdapter {
        fn name(&self) -> &'static str { "mise" }
        fn is_available(&self) -> bool { true }
        fn latest(&self, _: &ToolDef) -> Result<Version, DevkegError> { Ok(Version("1".into())) }
        fn install(&self, _: &ToolDef, _: Option<&Version>) -> Result<Outcome, DevkegError> { Ok(Outcome { code: 0, stdout: "installed".into(), stderr: String::new() }) }
        fn update(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { Ok(Outcome { code: 0, stdout: "updated".into(), stderr: String::new() }) }
        fn uninstall(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { Ok(Outcome { code: 0, stdout: "removed".into(), stderr: String::new() }) }
    }
    struct DeadAdapter;
    impl BackendAdapter for DeadAdapter {
        fn name(&self) -> &'static str { "mise" }
        fn is_available(&self) -> bool { false }
        fn latest(&self, _: &ToolDef) -> Result<Version, DevkegError> { unimplemented!() }
        fn install(&self, _: &ToolDef, _: Option<&Version>) -> Result<Outcome, DevkegError> { unimplemented!() }
        fn update(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { unimplemented!() }
        fn uninstall(&self, _: &ToolDef) -> Result<Outcome, DevkegError> { unimplemented!() }
    }
    fn def() -> ToolDef {
        ToolDef { name: "node".into(), category: "language".into(), detect_cmd: "node".into(), detect_args: vec!["--version".into()], backend: "mise".into() }
    }

    #[test]
    fn install_ok_when_detected_after() {
        let mut r = HashMap::new();
        r.insert("node".to_string(), CmdOutput { code: 0, stdout: "v22.3.0".into(), stderr: String::new() });
        let verify = MockRunner { responses: r, missing: vec![] };
        let res = run_action(Action::Install, &def(), &OkAdapter, &verify, None);
        assert!(matches!(res, OperationResult::Ok { .. }));
    }
    #[test]
    fn install_fails_when_not_detected_after() {
        let verify = MockRunner { responses: HashMap::new(), missing: vec!["node".into()] };
        let res = run_action(Action::Install, &def(), &OkAdapter, &verify, None);
        assert!(matches!(res, OperationResult::Failed { .. }));
    }
    #[test]
    fn uninstall_ok_when_absent_after() {
        let verify = MockRunner { responses: HashMap::new(), missing: vec!["node".into()] };
        let res = run_action(Action::Uninstall, &def(), &OkAdapter, &verify, None);
        assert!(matches!(res, OperationResult::Ok { .. }));
    }
    #[test]
    fn update_unchanged_reports_already_up_to_date() {
        // before == after (same MockRunner response) → Ok with "already up to date".
        let mut r = HashMap::new();
        r.insert("node".to_string(), CmdOutput { code: 0, stdout: "v22.3.0".into(), stderr: String::new() });
        let verify = MockRunner { responses: r, missing: vec![] };
        let res = run_action(Action::Update, &def(), &OkAdapter, &verify, None);
        match res {
            OperationResult::Ok { log, version, .. } => {
                assert!(log.contains("already up to date"), "log was: {log}");
                assert_eq!(version, Some(Version("22.3.0".into())));
            }
            other => panic!("expected Ok, got {other:?}"),
        }
    }
    #[test]
    fn update_fails_when_not_detected_after() {
        let verify = MockRunner { responses: HashMap::new(), missing: vec!["node".into()] };
        let res = run_action(Action::Update, &def(), &OkAdapter, &verify, None);
        assert!(matches!(res, OperationResult::Failed { .. }));
    }
    #[test]
    fn fails_fast_when_backend_unavailable() {
        let verify = MockRunner { responses: HashMap::new(), missing: vec![] };
        let res = run_action(Action::Install, &def(), &DeadAdapter, &verify, None);
        assert!(matches!(res, OperationResult::Failed { error: DevkegError::BackendUnavailable { .. }, .. }));
    }
}
