use std::fs;

use super::super::options::parse;
use super::super::run;
use super::fixtures::temp_dir;

#[test]
fn prints_one_block_per_file() {
    let dir = temp_dir("blocks");
    fs::write(dir.join("main.py"), "# c\nprint('x')\n").unwrap();
    fs::write(dir.join("lib.rs"), "// c\nfn x() {}\n").unwrap();

    let file = dir.join("main.py");
    let output = run(&[file.to_string_lossy().to_string()], Some(dir.to_str().unwrap()))
        .expect("single file result");
    assert_eq!(output.stdout, "main.py\ncode: 1\ncomments: 1");

    let output = run(
        &[dir.to_string_lossy().to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("directory result");
    assert_eq!(
        output.stdout,
        "lib.rs\ncode: 1\ncomments: 1\n\nmain.py\ncode: 1\ncomments: 1"
    );

    let output = run(
        &["--all".to_string()],
        Some(dir.to_str().unwrap()),
    )
    .expect("all result");
    assert_eq!(output.stdout, "lib.rs\ncode: 1\ncomments: 1\n\nmain.py\ncode: 1\ncomments: 1");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn filters_by_language_and_prints_totals() {
    let dir = temp_dir("languages");
    fs::write(dir.join("main.rs"), "// c\nfn main() {}\n").unwrap();
    fs::write(dir.join("main.py"), "# c\nprint('x')\n").unwrap();
    fs::write(dir.join("notes.txt"), "one\ntwo\n").unwrap();

    let output = run(
        &[
            dir.to_string_lossy().to_string(),
            "--language=rust,python".to_string(),
            "--total".to_string(),
        ],
        Some(dir.to_str().unwrap()),
    )
    .expect("filtered result");
    assert_eq!(
        output.stdout,
        "main.py\ncode: 1\ncomments: 1\n\nmain.rs\ncode: 1\ncomments: 1\n\ntotal\ncode: 2\ncomments: 2"
    );

    assert!(parse(&["--language=unknown".to_string()]).is_err());
    assert!(parse(&["--language".to_string()]).is_err());

    let _ = fs::remove_dir_all(dir);
}
