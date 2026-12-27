use super::types::ScriptType;

impl ScriptType {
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
