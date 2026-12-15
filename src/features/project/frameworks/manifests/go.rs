pub(super) fn deps(text: &str) -> Vec<(String, Option<String>)> {
    let mut out = Vec::new();
    let mut in_block = false;
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or(raw).trim();
        if line.is_empty() {
            continue;
        }
        if in_block {
            if line == ")" {
                in_block = false;
            } else {
                push_require(line, &mut out);
            }
            continue;
        }
        if line == "require (" || line.starts_with("require(") {
            in_block = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("require ") {
            let rest = rest.trim();
            if rest.starts_with('(') {
                in_block = true;
            } else {
                push_require(rest, &mut out);
            }
        }
    }
    out
}

fn push_require(line: &str, out: &mut Vec<(String, Option<String>)>) {
    let mut parts = line.split_whitespace();
    let Some(module) = parts.next() else {
        return;
    };
    let module = module.trim_matches('"').to_ascii_lowercase();
    if module.is_empty() {
        return;
    }
    let version = parts
        .next()
        .map(|value| value.trim_matches('"').to_string());
    out.push((module, version));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gomod() {
        let go = "module example.com/app\n\nrequire (\n  github.com/gin-gonic/gin v1.10.0\n  github.com/gin-gonic/gin/v2 v2.0.0 // indirect\n)\n";
        let deps = deps(go);
        assert!(deps.contains(&(
            "github.com/gin-gonic/gin".to_string(),
            Some("v1.10.0".to_string())
        )));
        assert!(deps.contains(&(
            "github.com/gin-gonic/gin/v2".to_string(),
            Some("v2.0.0".to_string())
        )));
    }
}
