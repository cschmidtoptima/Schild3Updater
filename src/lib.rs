use regex::Regex;
use semver::Version;

pub mod config;
pub mod install;
pub mod self_update;
pub mod service;
pub mod version_info;

pub fn compatible_servers(notes: &str) -> Option<Vec<Version>> {
    let pattern = Regex::new(
        r"(?im)^\s*[-*]?\s*Lauffähig mit (?:(?:Version )?(?:dem )?SVWS-Server\s*(?:Version\s*)?(v?\d+\.\d+\.\d+(?:[ \t]*&[ \t]*v?\d+\.\d+\.\d+)*)|der Version (\d+\.\d+\.\d+) des SVWS-Servers)\.?\s*$",
    ).unwrap();
    let mut matches = pattern.captures_iter(notes);
    let capture = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    capture
        .get(1)
        .or_else(|| capture.get(2))?
        .as_str()
        .split('&')
        .map(|version| Version::parse(version.trim().trim_start_matches('v')))
        .collect::<Result<Vec<_>, _>>()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_compatibility_only() {
        for text in [
            "Lauffähig mit dem SVWS-Server 1.4.1.",
            "- Lauffähig mit Version SVWS-Server 1.2.2",
            "Lauffähig mit SVWS-Server Version 1.1.1",
            "Lauffähig mit SVWS-Server v1.1.1",
            "Lauffähig mit der Version 1.5.1 des SVWS-Servers.",
        ] {
            assert!(compatible_servers(text).is_some(), "{text}");
        }
        assert!(compatible_servers("Anpassung an SVWS-Server 1.4.1").is_none());
        assert!(compatible_servers("Lauffähig mit SVWS-Server 1.1.1 oder neuer").is_none());
        assert!(compatible_servers("Lauffähig mit SVWS-Server 1.5.1 & 1.5.2 oder neuer").is_none());
        assert!(compatible_servers(
            "Lauffähig mit SVWS-Server 1.1.1\nLauffähig mit SVWS-Server 1.2.2"
        )
        .is_none());
    }
}
