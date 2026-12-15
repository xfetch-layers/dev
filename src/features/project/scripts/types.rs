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

    pub(super) fn from_extension(extension: &str) -> Option<Self> {
        Some(match extension {
            "sh" | "bash" | "zsh" | "ksh" | "dash" | "csh" | "tcsh" | "fish" => Self::Sh,
            "ps1" | "psm1" | "psd1" => Self::PowerShell,
            "bat" | "cmd" => Self::Batch,
            "vbs" | "vbe" => Self::VbScript,
            "py" | "pyw" => Self::Python,
            "rb" | "rake" => Self::Ruby,
            "js" | "mjs" | "cjs" | "ts" | "mts" | "cts" => Self::Node,
            "php" => Self::Php,
            "pl" | "pm" => Self::Perl,
            "lua" => Self::Lua,
            "nu" => Self::Nushell,
            "r" => Self::R,
            "jl" => Self::Julia,
            "tcl" | "exp" | "expect" => Self::Tcl,
            "awk" => Self::Awk,
            "sed" => Self::Sed,
            "applescript" | "scpt" | "command" => Self::AppleScript,
            _ => return None,
        })
    }

    pub(super) fn from_key(value: &str) -> Option<Self> {
        Some(match value.trim().to_ascii_lowercase().as_str() {
            "sh" | "shell" => Self::Sh,
            "ps1" | "powershell" | "pwsh" => Self::PowerShell,
            "bat" | "batch" | "cmd" => Self::Batch,
            "vbs" | "vbscript" => Self::VbScript,
            "py" | "python" => Self::Python,
            "rb" | "ruby" => Self::Ruby,
            "js" | "ts" | "node" | "javascript" | "typescript" => Self::Node,
            "php" => Self::Php,
            "pl" | "perl" => Self::Perl,
            "lua" => Self::Lua,
            "nu" | "nushell" => Self::Nushell,
            "r" => Self::R,
            "jl" | "julia" => Self::Julia,
            "tcl" | "expect" => Self::Tcl,
            "awk" => Self::Awk,
            "sed" => Self::Sed,
            "applescript" => Self::AppleScript,
            "script" | "other" => Self::Other,
            _ => return None,
        })
    }

    pub(super) fn from_interpreter(program: &str) -> Option<Self> {
        Some(match program.to_ascii_lowercase().as_str() {
            "sh" | "bash" | "zsh" | "ksh" | "dash" | "csh" | "tcsh" | "fish" => Self::Sh,
            "pwsh" | "powershell" => Self::PowerShell,
            "python" | "pythonw" | "pypy" => Self::Python,
            "ruby" | "jruby" => Self::Ruby,
            "node" | "nodejs" | "deno" | "bun" => Self::Node,
            "php" => Self::Php,
            "perl" => Self::Perl,
            "lua" | "luajit" => Self::Lua,
            "nu" => Self::Nushell,
            "rscript" => Self::R,
            "julia" => Self::Julia,
            "tclsh" | "wish" | "expect" => Self::Tcl,
            "awk" | "gawk" | "mawk" | "nawk" => Self::Awk,
            "sed" | "gsed" => Self::Sed,
            "osascript" => Self::AppleScript,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_types_and_glyphs() {
        assert_eq!(ScriptType::from_key("ps1"), Some(ScriptType::PowerShell));
        assert_eq!(ScriptType::from_key("nope"), None);
        assert_eq!(ScriptType::from_extension("rs"), None);
        assert_ne!(ScriptType::Sh.glyph(), ScriptType::PowerShell.glyph());
    }
}
