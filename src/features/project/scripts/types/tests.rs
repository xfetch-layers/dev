use super::*;

#[test]
fn parses_types_and_glyphs() {
    assert_eq!(ScriptType::from_key("ps1"), Some(ScriptType::PowerShell));
    assert_eq!(ScriptType::from_key("nope"), None);
    assert_eq!(ScriptType::from_extension("rs"), None);
    assert_ne!(ScriptType::Sh.glyph(), ScriptType::PowerShell.glyph());
}
