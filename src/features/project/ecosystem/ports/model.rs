pub(super) struct PortEntry {
    pub(super) source: String,
    pub(super) kind: &'static str,
    pub(super) service: Option<String>,
    pub(super) port: String,
}
