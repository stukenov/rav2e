use std::{fs, path::Path, process::Command};

#[test]
fn preserves_files_on_conflicting_paths() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("output_paths");
    fs::create_dir_all(&dir).unwrap();
    let input = dir.join("input.y4m");
    let output = dir.join("out.obu");
    let mut frame = b"YUV4MPEG2 W64 H64 F24:1 Ip A1:1 C420jpeg\nFRAME\n".to_vec();
    frame.extend([128; 64 * 64 * 3 / 2]);
    fs::write(&input, &frame).unwrap();
    fs::write(&output, b"previous").unwrap();
    let alias = dir.join("alias");
    let _ = fs::remove_file(&alias);
    fs::hard_link(&input, &alias).unwrap();
    for args in [
        &["-o", "input.y4m"][..],
        &["-o", "alias"],
        &["-o", "out.obu", "--recon", "input.y4m"],
        &["-o", "out.obu", "--recon", "./out.obu"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_rav2e"))
            .current_dir(&dir)
            .arg("input.y4m")
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("differ"));
        assert_eq!(fs::read(&input).unwrap(), frame);
        assert_eq!(fs::read(&output).unwrap(), b"previous");
    }
    fs::remove_dir_all(dir).unwrap();
}
