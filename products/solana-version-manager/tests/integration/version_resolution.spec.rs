use std::process::Command;

#[test]
fn test_list_versions() {
    let output = Command::new("cargo").args(&["run", "--", "list"])
        .current_dir("../")
        .output()
        .expect("Failed to run command").stdout;

    let stdout = String::from_utf8(output).unwrap();
    assert!(stdout.contains("v1."), "Output: {}", stdout);
}