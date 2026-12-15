#![cfg(feature = "desktop")]

#[test]
fn version_works_without_a_display() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_oxypaint"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        concat!("OxyPaint ", env!("CARGO_PKG_VERSION"))
    );
}
