//! 集成测试：主键对齐的单元格级 diff。

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_table-diff")
}

#[test]
fn key_cell_diff_detects_changed_and_added() {
    let dir = std::env::temp_dir().join(format!("td_key_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, "id,name,amount\n1,a,10\n2,b,20\n").unwrap();
    std::fs::write(&b, "id,name,amount\n1,a,10\n2,b,25\n3,c,30\n").unwrap();

    let out = Command::new(bin())
        .arg(&a)
        .arg(&b)
        .arg("--key")
        .arg("id")
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("amount: 20 -> 25"), "stdout: {s}");
    assert!(
        s.contains("新增") && s.contains("3 | c | 30"),
        "stdout: {s}"
    );
    assert_eq!(out.status.code(), Some(1), "差异应退出码 1");
    std::fs::remove_dir_all(&dir).ok();
}
