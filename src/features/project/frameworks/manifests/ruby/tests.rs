use super::*;

#[test]
fn parses_gemfile() {
    let gemfile = "gem \"rails\", \"~> 7.1\"\ngem 'rspec'\n";
    let deps = deps(gemfile);
    assert!(deps.contains(&("rails".to_string(), Some("7.1".to_string()))));
    assert!(deps.contains(&("rspec".to_string(), None)));
}
