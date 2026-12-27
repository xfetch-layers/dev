#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScriptType {
    Sh,
    PowerShell,
    Batch,
    VbScript,
    Python,
    Ruby,
    Node,
    Php,
    Perl,
    Lua,
    Nushell,
    R,
    Julia,
    Tcl,
    Awk,
    Sed,
    AppleScript,
    Other,
}

impl ScriptType {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Sh => "sh",
            Self::PowerShell => "ps1",
            Self::Batch => "bat",
            Self::VbScript => "vbs",
            Self::Python => "python",
            Self::Ruby => "ruby",
            Self::Node => "node",
            Self::Php => "php",
            Self::Perl => "perl",
            Self::Lua => "lua",
            Self::Nushell => "nu",
            Self::R => "r",
            Self::Julia => "julia",
            Self::Tcl => "tcl",
            Self::Awk => "awk",
            Self::Sed => "sed",
            Self::AppleScript => "applescript",
            Self::Other => "script",
        }
    }

    pub(super) fn glyph(self) -> char {
        match self {
            Self::Sh | Self::Nushell | Self::Other => '\u{f120}',
            Self::PowerShell | Self::Batch | Self::VbScript => '\u{f17a}',
            Self::Python => '\u{f3e2}',
            Self::Ruby => '\u{f3a5}',
            Self::Node => '\u{f3d3}',
            Self::Php => '\u{f457}',
            Self::R => '\u{f4f7}',
            Self::AppleScript => '\u{f179}',
            Self::Perl | Self::Lua | Self::Julia | Self::Tcl | Self::Awk | Self::Sed => '\u{f121}',
        }
    }
}

#[cfg(test)]
mod tests;
