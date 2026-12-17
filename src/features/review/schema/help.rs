pub(super) fn help() -> String {
    "Usage: xfetch dev review schema check <doc> --schema <file> [--json]\n\nValidate JSON against a JSON Schema subset (JSON or YAML schema; type, required, properties, additionalProperties, enum, const, items, minLength, maxLength, minimum, maximum).\n\nOptions:\n  --schema <file>  Schema to validate against (--schema=<file> also accepted)\n  --json           Print a JSON object\n  -h, --help\n".to_string()
}
