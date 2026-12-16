use super::*;

#[test]
fn matches_deps_and_tokens() {
    assert!(dep_matches("react", "react"));
    assert!(!dep_matches("react-dom", "react"));
    assert!(dep_matches(
        "github.com/gin-gonic/gin/v2",
        "github.com/gin-gonic/gin"
    ));
    assert!(contains_token("com.android.application", "android"));
    assert!(!contains_token("index", "nx"));
    assert!(contains_token("junit-jupiter", "junit"));
}
