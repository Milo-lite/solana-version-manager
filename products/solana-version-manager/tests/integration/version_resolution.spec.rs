use std::process::Command;

#[test]
fn test_version_output() {
    let output = Command::new("cargo").args(&["run", "--", "--version"])
        .current_dir("../")
        .output()
        .expect("Failed to run command").stdout;

    assert!(std::str::from_utf8(&output).unwrap().contains("svm 0.1.0"));
}