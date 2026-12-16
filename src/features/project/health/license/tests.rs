use super::*;

#[test]
fn detects_mit_license() {
    assert_eq!(detect_license("MIT License\n\nPermission is hereby granted, free of charge"), Some("MIT".to_string()));
}
