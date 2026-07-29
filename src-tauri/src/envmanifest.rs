//! Portable environment manifest: export the currently-installed tools to a
//! TOML document, and parse such a document back for a batch re-install.
use crate::model::{DevkegError, ToolInfo};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
pub struct ManifestTool {
    pub name: String,
    pub version: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct EnvManifest {
    #[serde(default)]
    pub tools: Vec<ManifestTool>,
}

/// Build an export manifest from a list of tool infos. Only tools whose
/// `detect` is exactly `"installed"` are included; `version` carries the
/// detected installed version.
pub fn build_export(tools: &[ToolInfo]) -> EnvManifest {
    EnvManifest {
        tools: tools
            .iter()
            .filter(|t| t.detect == "installed")
            .map(|t| ManifestTool { name: t.name.clone(), version: t.installed.clone() })
            .collect(),
    }
}

pub fn to_toml(m: &EnvManifest) -> Result<String, DevkegError> {
    toml::to_string(m).map_err(|e| DevkegError::ParseFailed { detail: e.to_string() })
}

pub fn from_toml(s: &str) -> Result<EnvManifest, DevkegError> {
    toml::from_str::<EnvManifest>(s).map_err(|e| DevkegError::ParseFailed { detail: e.to_string() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, detect: &str, installed: Option<&str>) -> ToolInfo {
        ToolInfo {
            name: name.into(),
            category: "language".into(),
            manager: "mise".into(),
            installed: installed.map(|s| s.into()),
            detect: detect.into(),
        }
    }

    #[test]
    fn build_export_filters_to_installed_and_keeps_versions() {
        let tools = vec![
            info("python", "installed", Some("3.12.4")),
            info("go", "not_installed", None),
            info("ruby", "needs_review", None),
            info("node", "installed", Some("22.3.0")),
        ];
        let m = build_export(&tools);
        assert_eq!(m.tools.len(), 2);
        assert_eq!(m.tools[0], ManifestTool { name: "python".into(), version: Some("3.12.4".into()) });
        assert_eq!(m.tools[1], ManifestTool { name: "node".into(), version: Some("22.3.0".into()) });
    }

    #[test]
    fn to_toml_from_toml_round_trips() {
        let m = EnvManifest {
            tools: vec![
                ManifestTool { name: "python".into(), version: Some("3.12.4".into()) },
                ManifestTool { name: "git".into(), version: None },
            ],
        };
        let s = to_toml(&m).expect("serialize");
        let back = from_toml(&s).expect("parse");
        assert_eq!(m, back);
    }

    #[test]
    fn from_toml_on_garbage_returns_err_not_panic() {
        let r = from_toml("this is = not [valid toml");
        assert!(matches!(r, Err(DevkegError::ParseFailed { .. })));
    }
}
