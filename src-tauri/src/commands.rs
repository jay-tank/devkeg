use crate::detect::detect_tool;
use crate::model::{DetectState, ToolInfo, ToolStatus, UpdateInfo};
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

pub fn list_tools_core(runner: &dyn CommandRunner, defs: &[ToolDef]) -> Vec<ToolStatus> {
    defs.iter().map(|d| detect_tool(runner, d)).collect()
}

/// Build the rich, UI-facing `ToolInfo` from a `ToolDef` and its detected status.
pub fn tool_info_from(def: &ToolDef, status: &ToolStatus) -> ToolInfo {
    let (detect, installed) = match &status.detect {
        DetectState::Installed { current } => ("installed", Some(current.0.clone())),
        DetectState::NotInstalled => ("not_installed", None),
        DetectState::NeedsReview { .. } => ("needs_review", None),
    };
    ToolInfo {
        name: def.name.clone(),
        category: def.category.clone(),
        manager: def.backend.clone(),
        installed,
        detect: detect.to_string(),
    }
}

/// FAST local list: detect each tool and map to the rich `ToolInfo` shape. No network.
pub fn list_tool_infos_core(runner: &dyn CommandRunner, defs: &[ToolDef]) -> Vec<ToolInfo> {
    defs.iter()
        .map(|d| tool_info_from(d, &detect_tool(runner, d)))
        .collect()
}

/// Pure status logic for update checks (kept separate so it is trivially testable).
///
/// - installed == None                     → "not_installed"
/// - latest known and != installed         → "update_available"
/// - latest known and == installed         → "up_to_date"
/// - otherwise (latest unknown)            → "unknown"
pub fn update_status(installed: &Option<String>, latest: &Option<String>) -> String {
    match (installed, latest) {
        (None, _) => "not_installed",
        (Some(_), None) => "unknown",
        (Some(i), Some(l)) if i == l => "up_to_date",
        (Some(_), Some(_)) => "update_available",
    }
    .to_string()
}

/// Core update check: detect the installed version locally, and — for mise-backed
/// tools only — query the backend adapter's `latest()`. Distro tools never query
/// latest (`latest = None`, status "unknown" unless not installed).
pub fn check_update_core(
    runner: &dyn CommandRunner,
    mise: &dyn crate::adapter::BackendAdapter,
    def: &ToolDef,
) -> UpdateInfo {
    let installed = match detect_tool(runner, def).detect {
        DetectState::Installed { current } => Some(current.0),
        _ => None,
    };
    let latest = if def.backend == "mise" {
        mise.latest(def).ok().map(|v| v.0)
    } else {
        None
    };
    let status = update_status(&installed, &latest);
    UpdateInfo { name: def.name.clone(), installed, latest, status }
}

use crate::osinfo::probe_os;
use crate::registry::load_registry;
use crate::runner::RealRunner;
use tauri::Manager;

/// Resolve the registry directory at RUNTIME.
///
/// Packaged builds: the registry TOMLs are bundled as Tauri resources (see
/// `tauri.conf.json` `bundle.resources`) and land in the app's resource dir under
/// `registry/`. We resolve that via `app.path().resource_dir()`.
///
/// Dev / `cargo test`: the resource dir won't contain the registry, so under
/// `#[cfg(debug_assertions)]` only we fall back to the compile-time repo path.
fn registry_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    match app.path().resource_dir() {
        Ok(dir) => {
            let candidate = dir.join("registry");
            if candidate.is_dir() {
                return Ok(candidate);
            }
            #[cfg(debug_assertions)]
            {
                let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../registry");
                if dev.is_dir() {
                    return Ok(dev);
                }
            }
            Err(format!(
                "registry not found at resource dir '{}'",
                candidate.display()
            ))
        }
        Err(e) => {
            #[cfg(debug_assertions)]
            {
                let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../registry");
                if dev.is_dir() {
                    return Ok(dev);
                }
            }
            Err(format!("could not resolve resource dir: {e}"))
        }
    }
}

use crate::adapter::{select_adapter, BackendAdapter};
use crate::distro::{pm_for_family, DistroAdapter};
use crate::envsafe::preview_env_changes;
use crate::mise::MiseAdapter;
use crate::model::{DevkegError, EnvDiff, OperationResult};
use crate::operations::{run_action, Action};

fn find_def(app: &tauri::AppHandle, name: &str) -> Result<ToolDef, String> {
    let defs = load_registry(&registry_dir(app)?)?;
    defs.into_iter()
        .find(|d| d.name == name)
        .ok_or_else(|| format!("unknown tool '{name}'"))
}
fn is_root() -> bool {
    // Real effective-uid check; root == euid 0.
    unsafe { libc::geteuid() == 0 }
}

fn dispatch(app: &tauri::AppHandle, action: Action, name: &str) -> OperationResult {
    let def = match find_def(app, name) {
        Ok(d) => d,
        Err(e) => return OperationResult::Failed { tool: name.into(), error: DevkegError::Unsupported { reason: e.clone() }, log: e },
    };
    let runner = RealRunner;
    let mise = MiseAdapter { runner: &runner };
    let distro = DistroAdapter { runner: &runner, pm: pm_for_family(&probe_os().family), is_root: is_root() };
    let adapter: &dyn BackendAdapter = match select_adapter(&def, &mise, &distro) {
        Ok(a) => a,
        Err(e) => return OperationResult::Failed { tool: name.into(), error: e, log: "no adapter".into() },
    };
    run_action(action, &def, adapter, &runner, None)
}

#[tauri::command]
pub fn list_tools(app: tauri::AppHandle) -> Result<Vec<ToolInfo>, String> {
    let _os = probe_os(); // reserved for backend selection in Plan 2
    let defs = load_registry(&registry_dir(&app)?)?;
    Ok(list_tool_infos_core(&RealRunner, &defs))
}

#[tauri::command]
pub fn check_update(app: tauri::AppHandle, name: String) -> Result<UpdateInfo, String> {
    let def = find_def(&app, &name)?;
    let runner = RealRunner;
    let mise = MiseAdapter { runner: &runner };
    Ok(check_update_core(&runner, &mise, &def))
}

#[tauri::command]
pub fn install_tool(app: tauri::AppHandle, name: String) -> OperationResult { dispatch(&app, Action::Install, &name) }
#[tauri::command]
pub fn update_tool(app: tauri::AppHandle, name: String) -> OperationResult { dispatch(&app, Action::Update, &name) }
#[tauri::command]
pub fn uninstall_tool(app: tauri::AppHandle, name: String) -> OperationResult { dispatch(&app, Action::Uninstall, &name) }

#[tauri::command]
pub fn refresh_tool(app: tauri::AppHandle, name: String) -> Result<ToolInfo, String> {
    let def = find_def(&app, &name)?;
    let status = crate::detect::detect_tool(&RealRunner, &def);
    Ok(tool_info_from(&def, &status))
}

#[tauri::command]
pub fn preview_env(app: tauri::AppHandle, name: String) -> Result<EnvDiff, String> {
    Ok(preview_env_changes(&find_def(&app, &name)?))
}

use crate::envmanifest::{build_export, from_toml, to_toml, EnvManifest};
use crate::model::Version;

/// Pure, testable batch-install core. For each tool in the manifest, find its
/// `ToolDef` in `defs`; unknown names become a `Failed` result (the batch is
/// NOT aborted); known tools are installed via the SAME `run_action` +
/// `select_adapter` path that `install_tool` uses.
pub fn import_env_core(
    runner: &dyn CommandRunner,
    mise: &dyn BackendAdapter,
    distro: &dyn BackendAdapter,
    defs: &[ToolDef],
    manifest: &EnvManifest,
) -> Vec<OperationResult> {
    manifest
        .tools
        .iter()
        .map(|mt| {
            let def = match defs.iter().find(|d| d.name == mt.name) {
                Some(d) => d,
                None => {
                    let reason = format!("unknown tool '{}'", mt.name);
                    return OperationResult::Failed {
                        tool: mt.name.clone(),
                        error: DevkegError::Unsupported { reason: reason.clone() },
                        log: reason,
                    };
                }
            };
            let adapter = match select_adapter(def, mise, distro) {
                Ok(a) => a,
                Err(e) => {
                    return OperationResult::Failed { tool: def.name.clone(), error: e, log: "no adapter".into() }
                }
            };
            let version = mt.version.clone().map(Version);
            run_action(Action::Install, def, adapter, runner, version.as_ref())
        })
        .collect()
}

#[tauri::command]
pub fn export_env(app: tauri::AppHandle) -> Result<String, String> {
    let defs = load_registry(&registry_dir(&app)?)?;
    let infos = list_tool_infos_core(&RealRunner, &defs);
    let manifest = build_export(&infos);
    to_toml(&manifest).map_err(|e| format!("{e:?}"))
}

#[tauri::command]
pub fn import_env(app: tauri::AppHandle, manifest: String) -> Result<Vec<OperationResult>, String> {
    let parsed = from_toml(&manifest).map_err(|e| format!("{e:?}"))?;
    let defs = load_registry(&registry_dir(&app)?)?;
    let runner = RealRunner;
    let mise = MiseAdapter { runner: &runner };
    let distro = DistroAdapter { runner: &runner, pm: pm_for_family(&probe_os().family), is_root: is_root() };
    Ok(import_env_core(&runner, &mise, &distro, &defs, &parsed))
}

// ============================================================
// Environment Profiles
// ============================================================
use crate::profiles::{install_profile_core, load_profiles, Profile};

/// Resolve the profiles directory (holding `profiles.toml`) at RUNTIME, using
/// the SAME resource-dir mechanism as the registry, with a debug-only fallback
/// to the repo root for `cargo test` / dev.
fn profiles_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    match app.path().resource_dir() {
        Ok(dir) => {
            if dir.join("profiles.toml").is_file() {
                return Ok(dir);
            }
            #[cfg(debug_assertions)]
            {
                let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                if dev.join("profiles.toml").is_file() {
                    return Ok(dev);
                }
            }
            Err(format!("profiles.toml not found in resource dir '{}'", dir.display()))
        }
        Err(e) => {
            #[cfg(debug_assertions)]
            {
                let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
                if dev.join("profiles.toml").is_file() {
                    return Ok(dev);
                }
            }
            Err(format!("could not resolve resource dir: {e}"))
        }
    }
}

#[tauri::command]
pub fn list_profiles(app: tauri::AppHandle) -> Result<Vec<Profile>, String> {
    load_profiles(&profiles_dir(&app)?).map_err(|e| format!("{e:?}"))
}

#[tauri::command]
pub fn install_profile(app: tauri::AppHandle, name: String) -> Result<Vec<OperationResult>, String> {
    let defs = load_registry(&registry_dir(&app)?)?;
    let profiles = load_profiles(&profiles_dir(&app)?).map_err(|e| format!("{e:?}"))?;
    let runner = RealRunner;
    let mise = MiseAdapter { runner: &runner };
    let distro = DistroAdapter { runner: &runner, pm: pm_for_family(&probe_os().family), is_root: is_root() };
    install_profile_core(&runner, &mise, &distro, &defs, &profiles, &name).map_err(|e| format!("{e:?}"))
}

// ============================================================
// Bulk Actions
// ============================================================

/// Map a UI action string to an `Action`. Unknown → `Err`.
pub fn action_from_str(action: &str) -> Result<Action, DevkegError> {
    match action {
        "install" => Ok(Action::Install),
        "update" => Ok(Action::Update),
        "uninstall" => Ok(Action::Uninstall),
        other => Err(DevkegError::Unsupported { reason: format!("unknown action '{other}'") }),
    }
}

/// Pure, testable core for a bulk action across many tool names. Unknown action
/// → `Err`. Each name is resolved to its `ToolDef` + adapter and run through the
/// SAME `run_action` path as `install_tool`/`update_tool`/`uninstall_tool`; an
/// unknown tool name becomes a `Failed` result WITHOUT aborting the batch.
pub fn bulk_action_core(
    runner: &dyn CommandRunner,
    mise: &dyn BackendAdapter,
    distro: &dyn BackendAdapter,
    defs: &[ToolDef],
    names: &[String],
    action: &str,
) -> Result<Vec<OperationResult>, DevkegError> {
    let act = action_from_str(action)?;
    Ok(names
        .iter()
        .map(|name| {
            let def = match defs.iter().find(|d| &d.name == name) {
                Some(d) => d,
                None => {
                    let reason = format!("unknown tool '{name}'");
                    return OperationResult::Failed {
                        tool: name.clone(),
                        error: DevkegError::Unsupported { reason: reason.clone() },
                        log: reason,
                    };
                }
            };
            let adapter = match select_adapter(def, mise, distro) {
                Ok(a) => a,
                Err(e) => {
                    return OperationResult::Failed { tool: def.name.clone(), error: e, log: "no adapter".into() }
                }
            };
            run_action(act, def, adapter, runner, None)
        })
        .collect())
}

#[tauri::command]
pub fn bulk_action(app: tauri::AppHandle, names: Vec<String>, action: String) -> Result<Vec<OperationResult>, String> {
    let defs = load_registry(&registry_dir(&app)?)?;
    let runner = RealRunner;
    let mise = MiseAdapter { runner: &runner };
    let distro = DistroAdapter { runner: &runner, pm: pm_for_family(&probe_os().family), is_root: is_root() };
    bulk_action_core(&runner, &mise, &distro, &defs, &names, &action).map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::{CmdOutput, MockRunner};
    use std::collections::HashMap;
    #[test]
    fn lists_status_for_each_def() {
        let defs = vec![
            ToolDef { name: "python".into(), category: "language".into(), detect_cmd: "python3".into(), detect_args: vec!["--version".into()], backend: "mise".into() },
            ToolDef { name: "go".into(), category: "language".into(), detect_cmd: "go".into(), detect_args: vec!["version".into()], backend: "mise".into() },
        ];
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.12.4".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec!["go".into()] };
        let out = list_tools_core(&m, &defs);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].name, "python");
        assert_eq!(out[1].name, "go");
    }

    #[test]
    fn end_to_end_real_registry_and_runner() {
        use crate::model::DetectState;
        use crate::runner::RealRunner;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../registry");
        let defs = load_registry(&dir).expect("load registry");
        let out = list_tools_core(&RealRunner, &defs);
        assert_eq!(out.len(), 17, "expected the curated 17-tool registry");

        let names: Vec<&str> = out.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"python"), "python entry must exist");
        assert!(names.contains(&"node"), "node entry must exist");
        assert!(names.contains(&"git"), "git entry must exist");

        for s in &out {
            eprintln!("E2E DETECTED: {} => {:?}", s.name, s.detect);
        }

        let node = out.iter().find(|s| s.name == "node").unwrap();
        assert!(matches!(node.detect, DetectState::Installed { .. }), "node should be Installed on this container, got {:?}", node.detect);
        let git = out.iter().find(|s| s.name == "git").unwrap();
        assert!(matches!(git.detect, DetectState::Installed { .. }), "git should be Installed on this container, got {:?}", git.detect);
    }

    fn py_def() -> ToolDef {
        ToolDef { name: "python".into(), category: "language".into(), detect_cmd: "python3".into(), detect_args: vec!["--version".into()], backend: "mise".into() }
    }
    fn git_def() -> ToolDef {
        ToolDef { name: "git".into(), category: "base".into(), detect_cmd: "git".into(), detect_args: vec!["--version".into()], backend: "distro".into() }
    }

    #[test]
    fn tool_info_maps_installed_and_carries_manager() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.12.4".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        let infos = list_tool_infos_core(&m, &[py_def()]);
        assert_eq!(infos.len(), 1);
        let info = &infos[0];
        assert_eq!(info.name, "python");
        assert_eq!(info.category, "language");
        assert_eq!(info.manager, "mise");
        assert_eq!(info.installed.as_deref(), Some("3.12.4"));
        assert_eq!(info.detect, "installed");
    }

    #[test]
    fn tool_info_not_installed_has_null_version() {
        let m = MockRunner { responses: HashMap::new(), missing: vec!["python3".into()] };
        let infos = list_tool_infos_core(&m, &[py_def()]);
        assert_eq!(infos[0].installed, None);
        assert_eq!(infos[0].detect, "not_installed");
    }

    #[test]
    fn tool_info_needs_review_maps_string() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 2, stdout: String::new(), stderr: "usage error".into() });
        let m = MockRunner { responses: r, missing: vec![] };
        let infos = list_tool_infos_core(&m, &[py_def()]);
        assert_eq!(infos[0].detect, "needs_review");
        assert_eq!(infos[0].installed, None);
    }

    #[test]
    fn tool_info_serializes_snake_case() {
        let info = tool_info_from(&py_def(), &crate::model::ToolStatus {
            name: "python".into(), category: "language".into(),
            detect: DetectState::Installed { current: crate::model::Version("3.12.4".into()) },
        });
        let j = serde_json::to_value(&info).unwrap();
        assert_eq!(j["manager"], "mise");
        assert_eq!(j["installed"], "3.12.4");
        assert_eq!(j["detect"], "installed");
    }

    #[test]
    fn update_status_logic() {
        assert_eq!(update_status(&None, &Some("1.0".into())), "not_installed");
        assert_eq!(update_status(&None, &None), "not_installed");
        assert_eq!(update_status(&Some("1.0".into()), &Some("2.0".into())), "update_available");
        assert_eq!(update_status(&Some("2.0".into()), &Some("2.0".into())), "up_to_date");
        assert_eq!(update_status(&Some("1.0".into()), &None), "unknown");
    }

    // A mise adapter double that returns a fixed latest.
    struct FakeMise(&'static str);
    impl crate::adapter::BackendAdapter for FakeMise {
        fn name(&self) -> &'static str { "mise" }
        fn is_available(&self) -> bool { true }
        fn latest(&self, _: &ToolDef) -> Result<crate::model::Version, DevkegError> { Ok(crate::model::Version(self.0.into())) }
        fn install(&self, _: &ToolDef, _: Option<&crate::model::Version>) -> Result<crate::model::Outcome, DevkegError> { unimplemented!() }
        fn update(&self, _: &ToolDef) -> Result<crate::model::Outcome, DevkegError> { unimplemented!() }
        fn uninstall(&self, _: &ToolDef) -> Result<crate::model::Outcome, DevkegError> { unimplemented!() }
    }

    #[test]
    fn check_update_mise_update_available() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.11.0".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        let info = check_update_core(&m, &FakeMise("3.12.4"), &py_def());
        assert_eq!(info.installed.as_deref(), Some("3.11.0"));
        assert_eq!(info.latest.as_deref(), Some("3.12.4"));
        assert_eq!(info.status, "update_available");
    }

    #[test]
    fn check_update_mise_up_to_date() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.12.4".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        let info = check_update_core(&m, &FakeMise("3.12.4"), &py_def());
        assert_eq!(info.status, "up_to_date");
    }

    #[test]
    fn check_update_not_installed() {
        let m = MockRunner { responses: HashMap::new(), missing: vec!["python3".into()] };
        let info = check_update_core(&m, &FakeMise("3.12.4"), &py_def());
        assert_eq!(info.installed, None);
        assert_eq!(info.status, "not_installed");
    }

    // A backend adapter double whose install always succeeds and that verifies
    // the tool as present afterward (so run_action returns Ok).
    struct OkAdapter(&'static str);
    impl crate::adapter::BackendAdapter for OkAdapter {
        fn name(&self) -> &'static str { self.0 }
        fn is_available(&self) -> bool { true }
        fn latest(&self, _: &ToolDef) -> Result<crate::model::Version, DevkegError> { Ok(crate::model::Version("1".into())) }
        fn install(&self, _: &ToolDef, _: Option<&crate::model::Version>) -> Result<crate::model::Outcome, DevkegError> { Ok(crate::model::Outcome { code: 0, stdout: "installed".into(), stderr: String::new() }) }
        fn update(&self, _: &ToolDef) -> Result<crate::model::Outcome, DevkegError> { unimplemented!() }
        fn uninstall(&self, _: &ToolDef) -> Result<crate::model::Outcome, DevkegError> { unimplemented!() }
        fn verify(&self, def: &ToolDef, _r: &dyn CommandRunner) -> Option<crate::model::Version> {
            Some(crate::model::Version(format!("v-{}", def.name)))
        }
    }

    #[test]
    fn import_env_core_two_tools_two_results() {
        use crate::envmanifest::{EnvManifest, ManifestTool};
        let defs = vec![py_def(), git_def()];
        let m = EnvManifest {
            tools: vec![
                ManifestTool { name: "python".into(), version: Some("3.12.4".into()) },
                ManifestTool { name: "git".into(), version: None },
            ],
        };
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let results = import_env_core(&runner, &mise, &distro, &defs, &m);
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| matches!(r, OperationResult::Ok { .. })));
    }

    #[test]
    fn import_env_core_unknown_tool_is_failed_not_aborted() {
        use crate::envmanifest::{EnvManifest, ManifestTool};
        let defs = vec![py_def()];
        let m = EnvManifest {
            tools: vec![
                ManifestTool { name: "nope".into(), version: None },
                ManifestTool { name: "python".into(), version: None },
            ],
        };
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let results = import_env_core(&runner, &mise, &distro, &defs, &m);
        assert_eq!(results.len(), 2);
        assert!(matches!(results[0], OperationResult::Failed { .. }), "unknown tool → Failed");
        assert!(matches!(results[1], OperationResult::Ok { .. }), "known tool still installed after unknown");
    }

    #[test]
    fn import_env_malformed_manifest_errs() {
        assert!(crate::envmanifest::from_toml("this is = not [valid").is_err());
    }

    #[test]
    fn check_update_distro_never_queries_latest() {
        let mut r = HashMap::new();
        r.insert("git".to_string(), CmdOutput { code: 0, stdout: "git version 2.45.1".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        // FakeMise would return a version, but distro backend must NOT use it.
        let info = check_update_core(&m, &FakeMise("9.9.9"), &git_def());
        assert_eq!(info.installed.as_deref(), Some("2.45.1"));
        assert_eq!(info.latest, None);
        assert_eq!(info.status, "unknown");
    }

    #[test]
    fn action_from_str_maps_known_and_rejects_unknown() {
        assert_eq!(action_from_str("install").unwrap(), Action::Install);
        assert_eq!(action_from_str("update").unwrap(), Action::Update);
        assert_eq!(action_from_str("uninstall").unwrap(), Action::Uninstall);
        assert!(matches!(action_from_str("frobnicate"), Err(DevkegError::Unsupported { .. })));
    }

    #[test]
    fn bulk_action_two_names_install_two_results() {
        // Reuses OkAdapter (defined above for import_env_core tests).
        let defs = vec![py_def(), git_def()];
        let names = vec!["python".to_string(), "git".to_string()];
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let results = bulk_action_core(&runner, &mise, &distro, &defs, &names, "install").expect("ok");
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| matches!(r, OperationResult::Ok { .. })));
    }

    #[test]
    fn bulk_action_bad_action_errs() {
        let defs = vec![py_def()];
        let names = vec!["python".to_string()];
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let r = bulk_action_core(&runner, &mise, &distro, &defs, &names, "explode");
        assert!(matches!(r, Err(DevkegError::Unsupported { .. })));
    }

    #[test]
    fn bulk_action_unknown_tool_is_failed_not_aborted() {
        let defs = vec![py_def()];
        let names = vec!["nope".to_string(), "python".to_string()];
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let results = bulk_action_core(&runner, &mise, &distro, &defs, &names, "install").expect("ok");
        assert_eq!(results.len(), 2);
        assert!(matches!(results[0], OperationResult::Failed { .. }));
        assert!(matches!(results[1], OperationResult::Ok { .. }));
    }
}
