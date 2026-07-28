use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ToolDef {
    pub name: String,
    pub category: String,
    /// program to run for detection, e.g. "python3"
    pub detect_cmd: String,
    /// args for detection, e.g. ["--version"]
    #[serde(default)]
    pub detect_args: Vec<String>,
    /// which backend installs it (used in Plan 2)
    pub backend: String,
}

pub fn parse_tool_def(toml_str: &str) -> Result<ToolDef, String> {
    toml::from_str::<ToolDef>(toml_str).map_err(|e| e.to_string())
}

/// Load every `*.toml` tool definition in `dir`.
///
/// Robustness (M4): a single malformed / non-UTF8 / duplicate file is skipped and
/// soft-reported to stderr rather than failing the whole load. Only a failure to
/// read the directory itself is a hard error.
pub fn load_registry(dir: &std::path::Path) -> Result<Vec<ToolDef>, String> {
    let mut out: Vec<ToolDef> = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|e| e.to_string())?;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("toml") {
            continue;
        }
        let s = match std::fs::read_to_string(&p) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("registry: skipping unreadable/non-UTF8 file {}: {err}", p.display());
                continue;
            }
        };
        match parse_tool_def(&s) {
            Ok(def) => {
                if out.iter().any(|d| d.name == def.name) {
                    eprintln!("registry: skipping duplicate tool name '{}' from {}", def.name, p.display());
                    continue;
                }
                out.push(def);
            }
            Err(err) => {
                eprintln!("registry: skipping malformed TOML {}: {err}", p.display());
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_python_def() {
        let t = r#"
name = "python"
category = "language"
detect_cmd = "python3"
detect_args = ["--version"]
backend = "mise"
"#;
        let d = parse_tool_def(t).unwrap();
        assert_eq!(d.name, "python");
        assert_eq!(d.detect_cmd, "python3");
        assert_eq!(d.detect_args, vec!["--version"]);
        assert_eq!(d.backend, "mise");
    }
    #[test]
    fn detect_args_defaults_empty() {
        let t = "name=\"git\"\ncategory=\"base\"\ndetect_cmd=\"git\"\nbackend=\"distro\"\n";
        let d = parse_tool_def(t).unwrap();
        assert!(d.detect_args.is_empty());
    }
}

#[cfg(test)]
mod load_tests {
    use super::*;
    #[test]
    fn loads_and_sorts_defs_from_dir() {
        let dir = std::env::temp_dir().join("devkeg_reg_test");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("b.toml"), "name=\"node\"\ncategory=\"language\"\ndetect_cmd=\"node\"\nbackend=\"mise\"\n").unwrap();
        std::fs::write(dir.join("a.toml"), "name=\"git\"\ncategory=\"base\"\ndetect_cmd=\"git\"\nbackend=\"distro\"\n").unwrap();
        let defs = load_registry(&dir).unwrap();
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0].name, "git"); // sorted
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_broken_file_is_skipped_good_one_returned() {
        let dir = std::env::temp_dir().join("devkeg_reg_broken_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("good.toml"), "name=\"git\"\ncategory=\"base\"\ndetect_cmd=\"git\"\nbackend=\"distro\"\n").unwrap();
        std::fs::write(dir.join("broken.toml"), "this is = not [valid toml").unwrap();
        let defs = load_registry(&dir).unwrap();
        assert_eq!(defs.len(), 1);
        assert_eq!(defs[0].name, "git");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn duplicate_names_are_deduped() {
        let dir = std::env::temp_dir().join("devkeg_reg_dupe_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.toml"), "name=\"node\"\ncategory=\"language\"\ndetect_cmd=\"node\"\nbackend=\"mise\"\n").unwrap();
        std::fs::write(dir.join("b.toml"), "name=\"node\"\ncategory=\"language\"\ndetect_cmd=\"nodejs\"\nbackend=\"mise\"\n").unwrap();
        let defs = load_registry(&dir).unwrap();
        assert_eq!(defs.len(), 1);
        assert_eq!(defs[0].name, "node");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
