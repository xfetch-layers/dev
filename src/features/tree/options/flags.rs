use super::Options;

pub(super) fn parse_flag(arg: &str, options: &mut Options) -> bool {
    match arg {
        "--json" => options.json = true,
        "--jsonl" | "--ndjson" => options.jsonl = true,
        "-l" | "--details" | "--info" => options.details = true,
        "--glyphs" => options.glyphs = true,
        "--no-glyphs" | "--ascii" => options.glyphs = false,
        "--icons" => options.icons = true,
        "--all" | "--unlimited" => {
            options.all = true;
            options.hidden = true;
            options.icons = true;
        }
        "-a" | "--hidden" => options.hidden = true,
        "-d" | "--dirs-only" => options.dirs_only = true,
        "--size" => options.size = true,
        "--metadata" => options.metadata = true,
        "--stats" => options.stats = true,
        "--no-ignore" => options.no_ignore = true,
        "--dirs-first" => options.dirs_first = true,
        "--follow-symlinks" => options.follow_symlinks = true,
        "--no-root" => options.show_root = false,
        _ => return false,
    }
    true
}
