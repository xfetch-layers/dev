pub(super) fn detect_license(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("gnu affero general public license") {
        Some("AGPL".to_string())
    } else if lower.contains("gnu lesser general public license") {
        Some("LGPL".to_string())
    } else if lower.contains("gnu general public license") {
        Some("GPL".to_string())
    } else if lower.contains("apache license") {
        Some("Apache-2.0".to_string())
    } else if lower.contains("mozilla public license") {
        Some("MPL-2.0".to_string())
    } else if lower.contains("mit license")
        || lower.contains("permission is hereby granted, free of charge")
    {
        Some("MIT".to_string())
    } else if lower.contains("bsd 3-clause")
        || lower.contains("redistribution and use in source and binary forms")
    {
        Some("BSD".to_string())
    } else if lower.contains("isc license")
        || lower.contains("permission to use, copy, modify, and/or distribute")
    {
        Some("ISC".to_string())
    } else if lower.contains("this is free and unencumbered software released into the public domain")
    {
        Some("Unlicense".to_string())
    } else {
        None
    }
}
