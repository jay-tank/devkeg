use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Version(pub String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum DetectState {
    Installed { current: Version },
    NotInstalled,
    NeedsReview { reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolStatus {
    pub name: String,
    pub category: String,
    pub detect: DetectState,
}

/// Rich, UI-facing view of a tool's local status (FAST — local detection only, no network).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ToolInfo {
    pub name: String,
    /// from `ToolDef.category`
    pub category: String,
    /// the installing backend: `ToolDef.backend` ("mise" | "distro")
    pub manager: String,
    /// current version string, or null if not installed
    pub installed: Option<String>,
    /// "installed" | "not_installed" | "needs_review"
    pub detect: String,
}

/// Result of an on-demand update check (may hit the network via the backend adapter).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct UpdateInfo {
    pub name: String,
    pub installed: Option<String>,
    /// best-effort latest version via the tool's backend adapter; null if unknown/distro
    pub latest: Option<String>,
    /// "up_to_date" | "update_available" | "not_installed" | "unknown"
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "error")]
pub enum DevkegError {
    BackendUnavailable { backend: String },
    CommandFailed { stderr: String },
    ParseFailed { detail: String },
    Unsupported { reason: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status")]
pub enum OperationResult {
    Ok { tool: String, version: Option<Version>, log: String },
    Failed { tool: String, error: DevkegError, log: String },
}

/// A previewed, reversible environment change (e.g. a PATH/profile edit).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvDiff {
    pub tool: String,
    /// human-readable lines describing exactly what would change (empty = nothing to change)
    pub changes: Vec<String>,
    /// true when the install stays in user space and needs no shell-profile edit
    pub user_space: bool,
}

#[cfg(test)]
mod op_result_tests {
    use super::*;
    #[test]
    fn ok_result_serializes_with_status_tag() {
        let r = OperationResult::Ok { tool: "python".into(), version: Some(Version("3.12.4".into())), log: "done".into() };
        let j = serde_json::to_value(&r).unwrap();
        assert_eq!(j["status"], "ok");
        assert_eq!(j["tool"], "python");
        assert_eq!(j["version"], "3.12.4");
    }
    #[test]
    fn env_diff_defaults() {
        let d = EnvDiff { tool: "go".into(), changes: vec![], user_space: true };
        let j = serde_json::to_value(&d).unwrap();
        assert_eq!(j["user_space"], true);
        assert_eq!(j["changes"].as_array().unwrap().len(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tool_status_serializes_installed() {
        let s = ToolStatus {
            name: "python".into(),
            category: "language".into(),
            detect: DetectState::Installed { current: Version("3.12.4".into()) },
        };
        let j = serde_json::to_value(&s).unwrap();
        assert_eq!(j["name"], "python");
        assert_eq!(j["detect"]["state"], "installed");
        assert_eq!(j["detect"]["current"], "3.12.4");
    }
}
