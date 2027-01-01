//! Bounded, tolerant parsing of the update `version.json` and semver
//! comparison. The original scanned past the buffer on malformed JSON;
//! here every access is checked and the input is capped by the caller.

/// Extract `"version": "x.y.z"` from a small JSON document.
/// Returns None on anything unexpected (including an unterminated
/// string); never panics.
pub fn parse_version_json(body: &str) -> Option<String> {
    let key_at = body.find("\"version\"")?;
    let rest = &body[key_at + "\"version\"".len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let mut chars = after.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut version = String::new();
    let mut terminated = false;
    for c in chars {
        if c == '"' {
            terminated = true;
            break;
        }
        if version.len() >= 64 {
            return None;
        }
        version.push(c);
    }
    if !terminated
        || version.is_empty()
        || !version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
    {
        return None;
    }
    Some(version)
}

struct Parsed<'a> {
    core: Vec<u64>,
    prerelease: Option<&'a str>,
}

fn parse_version(version: &str) -> Parsed<'_> {
    // Build metadata (+...) never affects precedence (semver section
    // 10); a hyphen inside it is not a prerelease marker (QA M8).
    let without_build = version.split('+').next().unwrap_or("");
    let (core, prerelease) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (without_build, None),
    };
    Parsed {
        core: core
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect(),
        prerelease,
    }
}

/// Compare two prerelease strings by semver section 11: dot-separated
/// identifiers, numeric ones compare numerically and rank below
/// alphanumeric ones, alphanumeric compare in ASCII order, and a
/// shorter list ranks below a longer one it prefixes.
fn cmp_prerelease(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut a_parts = a.split('.');
    let mut b_parts = b.split('.');
    loop {
        match (a_parts.next(), b_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let x_num = !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
                let y_num = !y.is_empty() && y.bytes().all(|c| c.is_ascii_digit());
                let ord = match (x_num, y_num) {
                    // Numeric compare without overflow: strip leading
                    // zeros, then longer means larger.
                    (true, true) => {
                        let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                        x.len().cmp(&y.len()).then_with(|| x.cmp(y))
                    }
                    (true, false) => Ordering::Less,
                    (false, true) => Ordering::Greater,
                    (false, false) => x.cmp(y),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

/// True when `remote` is strictly newer than `current`, following
/// semver precedence: core numbers first, a release beats a
/// prerelease of the same core, prereleases compare segment by
/// segment (so 2.0.0-alpha.2 > 2.0.0-alpha.1, QA M8), and build
/// metadata is ignored.
pub fn is_newer(remote: &str, current: &str) -> bool {
    use std::cmp::Ordering;
    let r = parse_version(remote);
    let c = parse_version(current);
    let len = r.core.len().max(c.core.len());
    for i in 0..len {
        let rv = r.core.get(i).copied().unwrap_or(0);
        let cv = c.core.get(i).copied().unwrap_or(0);
        if rv != cv {
            return rv > cv;
        }
    }
    match (r.prerelease, c.prerelease) {
        (None, Some(_)) => true,
        (Some(_), None) | (None, None) => false,
        (Some(r_pre), Some(c_pre)) => cmp_prerelease(r_pre, c_pre) == Ordering::Greater,
    }
}
