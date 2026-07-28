use crate::model::EnvDiff;
use crate::registry::ToolDef;

/// Preview what environment changes an install would make.
/// P1 policy: mise-backed tools stay in user space (no root); mise manages the tool
/// via its shim dir, which may require `mise activate` / the shim dir on PATH for new shells.
/// distro-backed tools install to system paths already on PATH → no profile edits.
/// The field exists so the UI can surface this and future backends (official installers
/// writing to ~/.local/bin) can populate real changes.
pub fn preview_env_changes(def: &ToolDef) -> EnvDiff {
    match def.backend.as_str() {
        "mise" => EnvDiff {
            tool: def.name.clone(),
            changes: vec![format!(
                "{} will be managed by mise (user-space, no root); the mise shim dir / `mise activate` may be required for new shells.",
                def.name
            )],
            user_space: true,
        },
        _ => EnvDiff {
            tool: def.name.clone(),
            changes: vec![format!("{} installs to a system path already on PATH; no shell-profile edit.", def.name)],
            user_space: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn def(backend: &str) -> ToolDef {
        ToolDef { name: "go".into(), category: "language".into(), detect_cmd: "go".into(), detect_args: vec![], backend: backend.into() }
    }
    #[test]
    fn mise_is_user_space_no_profile_edit() {
        let d = preview_env_changes(&def("mise"));
        assert!(d.user_space);
        assert_eq!(d.changes.len(), 1);
        // Must NOT falsely claim shims are already on PATH.
        assert!(!d.changes[0].contains("already on PATH"));
        assert!(d.changes[0].contains("mise"));
    }
    #[test]
    fn distro_reports_not_user_space() {
        let d = preview_env_changes(&def("distro"));
        assert!(!d.user_space);
    }
}
