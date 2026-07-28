#[derive(Debug, Clone, PartialEq)]
pub struct OsInfo { pub id: String, pub family: String }

/// Parse the contents of /etc/os-release into (id, family).
pub fn parse_os_release(contents: &str) -> OsInfo {
    let mut id = String::from("unknown");
    let mut like = String::new();
    for line in contents.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("ID=") { id = unquote(v); }
        else if let Some(v) = line.strip_prefix("ID_LIKE=") { like = unquote(v); }
    }
    let family = classify(&id, &like);
    OsInfo { id, family }
}

fn unquote(s: &str) -> String { s.trim_matches('"').trim().to_string() }

fn classify(id: &str, like: &str) -> String {
    let hay = format!("{id} {like}");
    if hay.contains("debian") || hay.contains("ubuntu") { "debian".into() }
    else if hay.contains("fedora") || hay.contains("rhel") || hay.contains("centos") { "rhel".into() }
    else if hay.contains("arch") { "arch".into() }
    else if hay.contains("suse") { "suse".into() }
    else { "unknown".into() }
}

pub fn probe_os() -> OsInfo {
    let contents = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    parse_os_release(&contents)
}
pub fn probe_arch() -> String { std::env::consts::ARCH.to_string() } // e.g. "x86_64", "aarch64"

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_ubuntu() {
        let c = "NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n";
        let o = parse_os_release(c);
        assert_eq!(o.id, "ubuntu");
        assert_eq!(o.family, "debian");
    }
    #[test]
    fn parses_fedora() {
        let o = parse_os_release("ID=fedora\n");
        assert_eq!(o.family, "rhel");
    }
    #[test]
    fn parses_arch() {
        let o = parse_os_release("ID=arch\n");
        assert_eq!(o.family, "arch");
    }
    #[test]
    fn unknown_when_absent() {
        assert_eq!(parse_os_release("").family, "unknown");
    }
}
