use std::fs;
use tempfile::TempDir;
use zero_shell::builtins;
use zero_shell::error::ExecError;
use zero_shell::util::env::Env;

fn env() -> Env {
    Env::new()
}
fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// ── echo ──────────────────────────────────────────────────────────────────────

#[test]
fn test_echo_basic() {
    assert_eq!(
        builtins::echo::run(&args(&["hello", "world"]), &mut env()).unwrap(),
        0
    );
}

#[test]
fn test_echo_empty() {
    assert_eq!(builtins::echo::run(&[], &mut env()).unwrap(), 0);
}

// ── pwd ───────────────────────────────────────────────────────────────────────

#[test]
fn test_pwd_ok() {
    assert_eq!(builtins::pwd::run(&[], &mut env()).unwrap(), 0);
}

#[test]
fn test_pwd_too_many_args() {
    assert_eq!(
        builtins::pwd::run(&args(&["extra"]), &mut env()).unwrap(),
        1
    );
}

// ── cd ────────────────────────────────────────────────────────────────────────

#[test]
fn test_cd_valid_dir() {
    assert_eq!(builtins::cd::run(&args(&["/tmp"]), &mut env()).unwrap(), 0);
}

#[test]
fn test_cd_nonexistent() {
    assert!(builtins::cd::run(&args(&["/nonexistent_path_xyz"]), &mut env()).is_err());
}

#[test]
fn test_cd_too_many_args() {
    assert_eq!(
        builtins::cd::run(&args(&["a", "b"]), &mut env()).unwrap(),
        1
    );
}

#[test]
fn test_cd_updates_pwd_in_env() {
    let mut e = env();
    builtins::cd::run(&args(&["/tmp"]), &mut e).unwrap();
    assert_eq!(e.get("PWD").map(String::as_str), Some("/tmp"));
}

// ── mkdir / rm ────────────────────────────────────────────────────────────────

#[test]
fn test_mkdir_and_rm() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().join("testdir").display().to_string();

    assert_eq!(builtins::mkdir::run(&args(&[&dir]), &mut env()).unwrap(), 0);
    assert!(fs::metadata(&dir).unwrap().is_dir());

    assert_eq!(
        builtins::rm::run(&args(&["-r", &dir]), &mut env()).unwrap(),
        0
    );
    assert!(fs::metadata(&dir).is_err());
}

#[test]
fn test_mkdir_missing_operand() {
    assert_eq!(builtins::mkdir::run(&[], &mut env()).unwrap(), 1);
}

#[test]
fn test_rm_missing_operand() {
    assert_eq!(builtins::rm::run(&[], &mut env()).unwrap(), 1);
}

#[test]
fn test_rm_dir_without_r() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().display().to_string();
    assert_eq!(builtins::rm::run(&args(&[&dir]), &mut env()).unwrap(), 1);
}

// ── cp / mv ───────────────────────────────────────────────────────────────────

#[test]
fn test_cp_file() {
    let tmp = TempDir::new().unwrap();
    let src = tmp.path().join("src.txt");
    let dst = tmp.path().join("dst.txt");
    fs::write(&src, b"hello").unwrap();

    assert_eq!(
        builtins::cp::run(
            &args(&[src.to_str().unwrap(), dst.to_str().unwrap()]),
            &mut env()
        )
        .unwrap(),
        0
    );
    assert_eq!(fs::read_to_string(&dst).unwrap(), "hello");
}

#[test]
fn test_mv_file() {
    let tmp = TempDir::new().unwrap();
    let src = tmp.path().join("src.txt");
    let dst = tmp.path().join("dst.txt");
    fs::write(&src, b"world").unwrap();

    assert_eq!(
        builtins::mv::run(
            &args(&[src.to_str().unwrap(), dst.to_str().unwrap()]),
            &mut env()
        )
        .unwrap(),
        0
    );
    assert!(!src.exists());
    assert_eq!(fs::read_to_string(&dst).unwrap(), "world");
}

// ── cat ───────────────────────────────────────────────────────────────────────

#[test]
fn test_cat_file() {
    let tmp = TempDir::new().unwrap();
    let f = tmp.path().join("f.txt");
    fs::write(&f, b"content").unwrap();
    assert_eq!(
        builtins::cat::run(&args(&[f.to_str().unwrap()]), &mut env()).unwrap(),
        0
    );
}

// ── exit ──────────────────────────────────────────────────────────────────────

#[test]
fn test_exit_zero() {
    let err = builtins::exit::run(&[], &mut env()).unwrap_err();
    assert!(matches!(err, ExecError::ExitShell(0)));
}

#[test]
fn test_exit_code() {
    let err = builtins::exit::run(&args(&["42"]), &mut env()).unwrap_err();
    assert!(matches!(err, ExecError::ExitShell(42)));
}

// ── export / set / unset ──────────────────────────────────────────────────────

#[test]
fn test_export_set_unset() {
    let mut e = env();
    assert_eq!(
        builtins::export::run(&args(&["MY_VAR=hello"]), &mut e).unwrap(),
        0
    );
    assert_eq!(e.get("MY_VAR").map(|s| s.as_str()), Some("hello"));

    assert_eq!(builtins::unset::run(&args(&["MY_VAR"]), &mut e).unwrap(), 0);
    assert!(e.get("MY_VAR").is_none());
}

#[test]
fn test_set_and_get() {
    let mut e = env();
    assert_eq!(builtins::set::run(&args(&["X", "123"]), &mut e).unwrap(), 0);
    assert_eq!(e.get("X").map(|s| s.as_str()), Some("123"));
}
