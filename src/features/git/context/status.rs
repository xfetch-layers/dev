#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct StatusCounts {
    pub staged: usize,
    pub modified: usize,
    pub untracked: usize,
    pub conflicted: usize,
}

impl StatusCounts {
    pub(crate) fn dirty(&self) -> bool {
        self.staged + self.modified + self.untracked + self.conflicted > 0
    }
}

pub(crate) fn parse_status(output: &str) -> StatusCounts {
    let mut counts = StatusCounts::default();
    for line in output.lines() {
        let Some(bytes) = line.as_bytes().get(0..2) else {
            continue;
        };
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        if x == '?' && y == '?' {
            counts.untracked += 1;
            continue;
        }
        if matches!((x, y), ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D')) {
            counts.conflicted += 1;
            continue;
        }
        if x != ' ' {
            counts.staged += 1;
        }
        if y != ' ' {
            counts.modified += 1;
        }
    }
    counts
}

pub(crate) fn parse_counts(output: &str) -> (u64, u64) {
    let mut parts = output.split_whitespace();
    let ahead = parts.next().and_then(|value| value.parse().ok()).unwrap_or(0);
    let behind = parts.next().and_then(|value| value.parse().ok()).unwrap_or(0);
    (ahead, behind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_status_entries() {
        let counts = parse_status("M  staged\n M modified\n?? new\nUU conflict\nA  added\n");
        assert_eq!(
            counts,
            StatusCounts {
                staged: 2,
                modified: 1,
                untracked: 1,
                conflicted: 1,
            }
        );
    }

    #[test]
    fn parses_upstream_counts() {
        assert_eq!(parse_counts("2\t3"), (2, 3));
        assert_eq!(parse_counts(""), (0, 0));
    }
}
