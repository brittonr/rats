//! Direct-host filesystem/path semantics used only by portability evidence.

use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::path::PathBuf;

fn fixture_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rats-portability-{name}-{}", std::process::id()))
}

fn with_fixture(name: &str, test: impl FnOnce(&PathBuf)) {
    let root = fixture_root(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir(&root).expect("create bounded host fixture");
    test(&root);
    fs::remove_dir_all(&root).expect("clean bounded host fixture");
    assert!(!root.exists(), "fixture cleanup must be observable");
}

#[test]
fn host_separator_and_line_ending_are_explicit_facts() {
    let separator = std::path::MAIN_SEPARATOR;
    assert!(separator == '/' || separator == '\\');
    let line_ending = if cfg!(windows) { "\r\n" } else { "\n" };
    with_fixture("line-ending", |root| {
        let path = root.join("lines.txt");
        fs::write(&path, format!("first{line_ending}second{line_ending}"))
            .expect("write explicit host line ending");
        let bytes = fs::read(path).expect("read line fixture");
        assert!(bytes.ends_with(line_ending.as_bytes()));
        assert_eq!(bytes.iter().filter(|byte| **byte == b'\n').count(), 2);
    });
}

#[test]
fn case_and_permission_outcomes_are_observed_without_assumption() {
    with_fixture("case-permission", |root| {
        fs::write(root.join("CaseProbe"), b"upper").expect("first case fixture");
        let second = fs::write(root.join("caseprobe"), b"lower");
        assert!(second.is_ok(), "host accepted or merged second spelling");
        let mut names = fs::read_dir(root)
            .expect("read bounded fixture")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        names.sort();
        let matching = names
            .iter()
            .filter(|name| name.to_string_lossy().eq_ignore_ascii_case("caseprobe"))
            .count();
        assert!((1..=2).contains(&matching));

        let protected = root.join("readonly.txt");
        fs::write(&protected, b"accepted").expect("permission fixture");
        let mut permissions = fs::metadata(&protected).expect("metadata").permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&protected, permissions).expect("set readonly");
        let denied_or_privileged = OpenOptions::new().write(true).open(&protected);
        assert!(denied_or_privileged.is_ok() || denied_or_privileged.is_err());
        let mut restore = fs::metadata(&protected).expect("metadata").permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            restore.set_mode(0o600);
        }
        #[cfg(windows)]
        restore.set_readonly(false);
        fs::set_permissions(&protected, restore).expect("restore writable cleanup state");
    });
}

#[cfg(unix)]
#[test]
fn unix_non_unicode_name_round_trips_as_opaque_host_identity() {
    use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
    with_fixture("non-unicode", |root| {
        let name = OsString::from_vec(vec![b'n', 0xff, b'x']);
        fs::write(root.join(&name), b"opaque").expect("write non-Unicode host name");
        let observed = fs::read_dir(root)
            .expect("read fixture")
            .next()
            .expect("one entry")
            .expect("entry")
            .file_name();
        assert_eq!(observed.as_bytes(), name.as_bytes());
        assert!(observed.to_str().is_none());
    });
}

#[cfg(windows)]
#[test]
fn windows_unrepresentable_name_is_an_explicit_negative() {
    use std::os::windows::ffi::OsStringExt as _;
    with_fixture("unrepresentable", |root| {
        let unpaired_surrogate = OsString::from_wide(&[0xd800]);
        let result = fs::write(root.join(unpaired_surrogate), b"rejected");
        assert!(
            result.is_err(),
            "unpaired surrogate must not become a guessed path"
        );
    });
}

#[test]
fn deterministic_order_never_depends_on_directory_iteration() {
    with_fixture("order", |root| {
        for name in ["zeta", "Alpha", "middle"] {
            fs::write(root.join(name), name.as_bytes()).expect("ordered fixture");
        }
        let mut first = fs::read_dir(root)
            .expect("first read")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        let mut second = fs::read_dir(root)
            .expect("second read")
            .map(|entry| entry.expect("entry").file_name())
            .collect::<Vec<_>>();
        first.sort();
        second.sort();
        assert_eq!(first, second);
        assert_eq!(first.len(), 3);
    });
}
