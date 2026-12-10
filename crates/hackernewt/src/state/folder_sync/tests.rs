use super::*;

#[test]
fn reads_the_other_computers_newer_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = |name: &str, at: i64| write(&dir.path().join(format!("{name}{SUFFIX}")), &Snapshot { device: name.into(), at, ..Default::default() }).expect("write");
    file("me-0001", 50);
    file("laptop-0002", 100);
    file("desk-0003", 200);
    std::fs::write(dir.path().join(format!("broken{SUFFIX}")), "not json").expect("write");
    std::fs::write(dir.path().join("notes.txt"), "other files are left alone").expect("write");
    let seen = HashMap::from([(format!("desk-0003{SUFFIX}"), 200)]);
    let (count, fresh) = others(dir.path(), &format!("me-0001{SUFFIX}"), &seen).expect("read");
    assert_eq!(count, 3);
    assert_eq!(fresh.iter().map(|(_, s)| s.device.as_str()).collect::<Vec<_>>(), ["laptop-0002"]);
}

#[test]
fn device_names_are_safe_file_names() {
    let name = new_device();
    assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'), "{name}");
}
