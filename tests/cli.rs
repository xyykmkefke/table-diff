//! 集成测试：通过真实二进制验证 CSV 行级 diff、退出码与 JSON 格式。

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_table-diff")
}

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("td_it_{}_{}", std::process::id(), name));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn csv_diff_detects_added_and_removed() {
    let dir = tmp("csv");
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, "id,name\n1,a\n2,b\n").unwrap();
    std::fs::write(&b, "id,name\n1,a\n2,c\n3,d\n").unwrap();

    let out = Command::new(bin()).arg(&a).arg(&b).output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("+ [") && s.contains("3 | d"), "stdout: {s}");
    assert!(s.contains("- [") && s.contains("2 | b"), "stdout: {s}");
    assert_eq!(out.status.code(), Some(1), "差异应退出码 1");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn identical_files_exit_zero() {
    let dir = tmp("same");
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, "id,name\n1,a\n").unwrap();
    std::fs::write(&b, "id,name\n1,a\n").unwrap();

    let out = Command::new(bin()).arg(&a).arg(&b).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "相同文件应退出码 0");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn json_format_contains_added() {
    let dir = tmp("json");
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, "id\n1\n").unwrap();
    std::fs::write(&b, "id\n1\n2\n").unwrap();

    let out = Command::new(bin())
        .arg(&a)
        .arg(&b)
        .arg("--format")
        .arg("json")
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("\"added\""), "json 应含 added 字段: {s}");
    assert!(s.contains('"'), "应为 json: {s}");
    std::fs::remove_dir_all(&dir).ok();
}
