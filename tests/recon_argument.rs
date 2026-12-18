use std::process::Command;

#[test]
fn recon_requires_a_filename() {
    for tail in [vec![], vec!["--qidx", "32"], vec!["--help"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_rav2e"))
            .args(["input.y4m", "-o", "output.obu", "--recon"])
            .args(tail)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("--recon requires a filename"));
    }
}
