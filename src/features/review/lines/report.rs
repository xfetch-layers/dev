use reviewers::Counts;

pub(crate) struct FileCount {
    pub(super) path: String,
    pub(super) counts: Counts,
}

pub(crate) struct DirCount {
    pub(super) path: String,
    pub(super) files: usize,
    pub(super) counts: Counts,
}

pub(crate) struct Report {
    pub(super) scanned: usize,
    pub(super) files: Vec<FileCount>,
    pub(super) directories: Vec<DirCount>,
    pub(super) totals: Counts,
}
