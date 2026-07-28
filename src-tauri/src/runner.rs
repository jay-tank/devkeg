use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct CmdOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

pub trait CommandRunner {
    fn run(&self, program: &str, args: &[&str]) -> CmdOutput;
}

/// Test double: returns canned output keyed by program name.
pub struct MockRunner {
    pub responses: HashMap<String, CmdOutput>,
    pub missing: Vec<String>, // programs that "aren't installed"
}

impl CommandRunner for MockRunner {
    fn run(&self, program: &str, _args: &[&str]) -> CmdOutput {
        if self.missing.iter().any(|m| m == program) {
            return CmdOutput { code: 127, stdout: String::new(), stderr: format!("{program}: not found") };
        }
        self.responses.get(program).cloned()
            .unwrap_or(CmdOutput { code: 127, stdout: String::new(), stderr: "no mock".into() })
    }
}

pub struct RealRunner;
impl CommandRunner for RealRunner {
    fn run(&self, program: &str, args: &[&str]) -> CmdOutput {
        match std::process::Command::new(program).args(args).output() {
            Ok(o) => CmdOutput {
                code: o.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
            },
            Err(e) => CmdOutput { code: 127, stdout: String::new(), stderr: e.to_string() },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mock_returns_canned_stdout() {
        let mut r = HashMap::new();
        r.insert("python3".to_string(), CmdOutput { code: 0, stdout: "Python 3.12.4".into(), stderr: String::new() });
        let m = MockRunner { responses: r, missing: vec![] };
        let out = m.run("python3", &["--version"]);
        assert_eq!(out.code, 0);
        assert_eq!(out.stdout, "Python 3.12.4");
    }
    #[test]
    fn mock_reports_missing_as_127() {
        let m = MockRunner { responses: HashMap::new(), missing: vec!["go".into()] };
        assert_eq!(m.run("go", &["version"]).code, 127);
    }
}
