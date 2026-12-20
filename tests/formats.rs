//! 集成测试：JSONL 格式的行级 diff。

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_table-diff")
}

#[test]
fn ndjson_diff_detects_changes() {
    let dir = std::env::temp_dir().join(format!("td_ndjson_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let a = dir.join("a.jsonl");
    let b = dir.join("b.jsonl");
    std::fs::write(&a, "{\"id\":1,\"name\":\"a\"}\n{\"id\":2,\"name\":\"b\"}\n").unwrap();
    std::fs::write(&b, "{\"id\":1,\"name\":\"a\"}\n{\"id\":2,\"name\":\"c\"}\n").unwrap();

    let out = Command::new(bin()).arg(&a).arg(&b).output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("+ [") && s.contains("2 | c"), "stdout: {s}");
    assert!(s.contains("- [") && s.contains("2 | b"), "stdout: {s}");
    assert_eq!(out.status.code(), Some(1), "差异应退出码 1");
    std::fs::remove_dir_all(&dir).ok();
}
