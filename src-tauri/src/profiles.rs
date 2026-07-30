//! Environment Profiles: curated bundles of tools (e.g. "Frontend", "Backend")
//! that a user can install in one action. Profiles are parsed from a bundled
//! `profiles.toml` resource and installed by REUSING the verified batch-install
//! core (`import_env_core`) — no install logic is reinvented here.
use crate::model::DevkegError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub tools: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ProfilesFile {
    #[serde(default)]
    profile: Vec<Profile>,
}

/// Parse a `profiles.toml` document into a list of `Profile`s.
/// Malformed TOML returns `Err(DevkegError::ParseFailed)` (never panics).
pub fn parse_profiles(toml_str: &str) -> Result<Vec<Profile>, DevkegError> {
    toml::from_str::<ProfilesFile>(toml_str)
        .map(|f| f.profile)
        .map_err(|e| DevkegError::ParseFailed { detail: e.to_string() })
}

/// Load `profiles.toml` from `dir`.
pub fn load_profiles(dir: &std::path::Path) -> Result<Vec<Profile>, DevkegError> {
    let path = dir.join("profiles.toml");
    let s = std::fs::read_to_string(&path)
        .map_err(|e| DevkegError::ParseFailed { detail: format!("{}: {e}", path.display()) })?;
    parse_profiles(&s)
}

use crate::adapter::BackendAdapter;
use crate::commands::import_env_core;
use crate::envmanifest::{EnvManifest, ManifestTool};
use crate::model::OperationResult;
use crate::registry::ToolDef;
use crate::runner::CommandRunner;

/// Pure, testable core for installing a profile. Find the named profile, build an
/// `EnvManifest` from its tool names (version = None), and install every tool via
/// the SAME verified path `import_env` uses (`import_env_core`). Unknown profile
/// name → `Err`.
pub fn install_profile_core(
    runner: &dyn CommandRunner,
    mise: &dyn BackendAdapter,
    distro: &dyn BackendAdapter,
    defs: &[ToolDef],
    profiles: &[Profile],
    name: &str,
) -> Result<Vec<OperationResult>, DevkegError> {
    let profile = profiles
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| DevkegError::Unsupported { reason: format!("unknown profile '{name}'") })?;
    let manifest = EnvManifest {
        tools: profile
            .tools
            .iter()
            .map(|t| ManifestTool { name: t.clone(), version: None })
            .collect(),
    };
    Ok(import_env_core(runner, mise, distro, defs, &manifest))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[[profile]]
name = "Frontend"
tools = ["node", "pnpm", "yarn", "bun", "deno"]
[[profile]]
name = "Backend"
tools = ["python", "go", "rust", "docker", "curl"]
[[profile]]
name = "DevOps"
tools = ["docker", "kubectl", "helm", "terraform", "awscli"]
[[profile]]
name = "AI/ML"
tools = ["python", "rust", "docker", "jq"]
[[profile]]
name = "Data"
tools = ["python", "jq", "make", "curl"]
"#;

    #[test]
    fn parses_the_five_profiles() {
        let profiles = parse_profiles(SAMPLE).expect("parse");
        assert_eq!(profiles.len(), 5);
        assert_eq!(profiles[0].name, "Frontend");
        assert_eq!(profiles[0].tools, vec!["node", "pnpm", "yarn", "bun", "deno"]);
        assert_eq!(profiles[3].name, "AI/ML");
        assert_eq!(profiles[4].tools, vec!["python", "jq", "make", "curl"]);
    }

    #[test]
    fn bad_toml_is_err_not_panic() {
        let r = parse_profiles("this is = not [valid toml");
        assert!(matches!(r, Err(DevkegError::ParseFailed { .. })));
    }

    #[test]
    fn loads_bundled_profiles_toml_from_repo() {
        // The real repo-root profiles.toml must exist and hold the 5 profiles.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let profiles = load_profiles(&dir).expect("load profiles.toml");
        assert_eq!(profiles.len(), 5);
        let names: Vec<&str> = profiles.iter().map(|p| p.name.as_str()).collect();
        assert!(names.contains(&"Frontend"));
        assert!(names.contains(&"DevOps"));
    }

    // A backend adapter double whose install always succeeds and verifies present.
    struct OkAdapter(&'static str);
    impl BackendAdapter for OkAdapter {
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

    fn def(name: &str, backend: &str) -> ToolDef {
        ToolDef { name: name.into(), category: "c".into(), detect_cmd: name.into(), detect_args: vec![], backend: backend.into() }
    }

    #[test]
    fn install_profile_known_returns_n_results() {
        use crate::runner::MockRunner;
        use std::collections::HashMap;
        let defs = vec![def("node", "mise"), def("pnpm", "mise"), def("yarn", "mise")];
        let profiles = vec![Profile { name: "Frontend".into(), tools: vec!["node".into(), "pnpm".into(), "yarn".into()] }];
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let results = install_profile_core(&runner, &mise, &distro, &defs, &profiles, "Frontend").expect("ok");
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| matches!(r, OperationResult::Ok { .. })));
    }

    #[test]
    fn install_profile_unknown_is_err() {
        use crate::runner::MockRunner;
        use std::collections::HashMap;
        let runner = MockRunner { responses: HashMap::new(), missing: vec![] };
        let mise = OkAdapter("mise");
        let distro = OkAdapter("distro");
        let r = install_profile_core(&runner, &mise, &distro, &[], &[], "Nope");
        assert!(matches!(r, Err(DevkegError::Unsupported { .. })));
    }
}
