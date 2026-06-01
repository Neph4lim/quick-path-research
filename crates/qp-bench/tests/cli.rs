use std::fs;
use std::process::Command;

#[test]
fn movingai_cli_emits_stable_csv_header() {
    let root = std::env::temp_dir().join(format!("qp-bench-test-{}", std::process::id()));
    let maps = root.join("maps");
    let scens = root.join("scens");
    fs::create_dir_all(&maps).unwrap();
    fs::create_dir_all(&scens).unwrap();
    fs::write(
        maps.join("test.map"),
        "type octile\nheight 3\nwidth 3\nmap\n...\n...\n...\n",
    )
    .unwrap();
    fs::write(
        scens.join("test.scen"),
        "version 1\n0 test.map 3 3 0 0 2 2 2.828427\n",
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_qp-bench"))
        .arg("movingai")
        .arg("--maps")
        .arg(&maps)
        .arg("--scens")
        .arg(&scens)
        .arg("--scenario-limit")
        .arg("1")
        .arg("--widths")
        .arg("1,2")
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.starts_with("scenario_file,scenario_index,map,start,goal"));
    assert!(stdout.contains("papr_positive_density_by_width"));
    assert!(stdout.contains("true") || stdout.contains("false"));

    let _ = fs::remove_dir_all(root);
}
