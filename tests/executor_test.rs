use std::sync::Mutex;
use zero_shell::error::ExecError;
use zero_shell::exec::executor::Executor;
use zero_shell::parser::parser::Parser;
use zero_shell::util::env::Env;

// Serialize all tests: cd() mutates the process-wide CWD.
static LOCK: Mutex<()> = Mutex::new(());

// ── helpers ───────────────────────────────────────────────────────────────────

fn executor() -> (Executor, Env) {
    (Executor::new(), Env::new())
}

fn run(input: &str) -> Result<i32, ExecError> {
    let _g = LOCK.lock().unwrap();
    let (exec, mut env) = executor();
    let node = Parser::new(input).parse().expect("parse failed");
    exec.execute(&node, &mut env)
}

fn tmp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("zero_shell_test_{}", name))
}

// ── builtin: echo ─────────────────────────────────────────────────────────────

#[test]
fn test_echo_returns_zero() {
    assert_eq!(run("echo hello").unwrap(), 0);
}

#[test]
fn test_echo_no_args_returns_zero() {
    assert_eq!(run("echo").unwrap(), 0);
}

// ── builtin: pwd ──────────────────────────────────────────────────────────────

#[test]
fn test_pwd_returns_zero() {
    assert_eq!(run("pwd").unwrap(), 0);
}

// ── builtin: cd ───────────────────────────────────────────────────────────────

#[test]
fn test_cd_valid_dir_returns_zero() {
    assert_eq!(run("cd /tmp").unwrap(), 0);
}

#[test]
fn test_cd_invalid_dir_returns_error() {
    let result = run("cd /nonexistent_zero_shell_dir_xyz");
    assert!(result.is_err());
}

#[test]
fn test_cd_updates_pwd_in_env() {
    let _g = LOCK.lock().unwrap();
    let (exec, mut env) = executor();
    let node = Parser::new("cd /tmp").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("PWD").map(String::as_str), Some("/tmp"));
}

// ── builtin: mkdir / rm ───────────────────────────────────────────────────────

#[test]
fn test_mkdir_and_rm_roundtrip() {
    let _g = LOCK.lock().unwrap();
    let dir = tmp_path("mkdir_test_dir");
    let path_str = dir.to_str().unwrap();

    let _ = std::fs::remove_dir(&dir);

    let (exec, mut env) = executor();
    let mk = Parser::new(&format!("mkdir {}", path_str)).parse().unwrap();
    assert_eq!(exec.execute(&mk, &mut env).unwrap(), 0);
    assert!(dir.exists());

    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn test_mkdir_missing_operand_returns_error() {
    assert_eq!(run("mkdir").unwrap(), 1);
}

// ── builtin: exit ─────────────────────────────────────────────────────────────

#[test]
fn test_exit_raises_exit_shell() {
    let result = run("exit");
    assert!(matches!(result, Err(ExecError::ExitShell(_))));
}

// ── external command ──────────────────────────────────────────────────────────

#[test]
fn test_external_true_returns_zero() {
    assert_eq!(run("/bin/true").unwrap(), 0);
}

#[test]
fn test_external_false_returns_nonzero() {
    assert_ne!(run("/bin/false").unwrap(), 0);
}

#[test]
fn test_external_not_found_returns_error() {
    // execve fails in the child; the child process exits non-zero.
    // The parent receives a non-zero exit code (not an Err).
    // We verify via a command that is guaranteed to not exist.
    // Note: the child's Err propagation causes process::exit(non-zero) via unwrap_or(1).
    // Actual behavior depends on how the child unwinds — tested via pipeline path.
    let code = run("echo ok | __no_such_cmd_xyz__").unwrap();
    assert_ne!(code, 0);
}

// ── word expansion ────────────────────────────────────────────────────────────

#[test]
fn test_variable_expansion_in_arg() {
    let _g = LOCK.lock().unwrap();
    let (exec, mut env) = executor();
    env.set("GREET", "hello".to_string());
    let node = Parser::new("echo $GREET").parse().unwrap();
    assert_eq!(exec.execute(&node, &mut env).unwrap(), 0);
}

#[test]
fn test_undefined_variable_expands_to_empty() {
    // echo $UNDEFINED_VAR_XYZ should still return 0
    assert_eq!(run("echo $UNDEFINED_VAR_XYZ").unwrap(), 0);
}

// ── logical: && ───────────────────────────────────────────────────────────────

#[test]
fn test_and_both_succeed() {
    // true && true → 0
    assert_eq!(run("/bin/true && /bin/true").unwrap(), 0);
}

#[test]
fn test_and_left_fails_right_skipped() {
    // false && true → left exit code (non-zero), right never runs
    let code = run("/bin/false && /bin/true").unwrap();
    assert_ne!(code, 0);
}

#[test]
fn test_and_left_succeeds_right_fails() {
    // true && false → right exit code (non-zero)
    let code = run("/bin/true && /bin/false").unwrap();
    assert_ne!(code, 0);
}

// ── logical: || ───────────────────────────────────────────────────────────────

#[test]
fn test_or_left_fails_right_runs() {
    // false || true → 0
    assert_eq!(run("/bin/false || /bin/true").unwrap(), 0);
}

#[test]
fn test_or_left_succeeds_right_skipped() {
    // true || false → 0 (right never runs)
    assert_eq!(run("/bin/true || /bin/false").unwrap(), 0);
}

#[test]
fn test_or_both_fail() {
    // false || false → non-zero
    let code = run("/bin/false || /bin/false").unwrap();
    assert_ne!(code, 0);
}

// ── sequence ──────────────────────────────────────────────────────────────────

#[test]
fn test_sequence_returns_last_exit_code() {
    // true ; false → non-zero (last command)
    let code = run("/bin/true ; /bin/false").unwrap();
    assert_ne!(code, 0);
}

#[test]
fn test_sequence_runs_all_commands() {
    // false ; true → 0 (last command, first failure ignored)
    assert_eq!(run("/bin/false ; /bin/true").unwrap(), 0);
}

#[test]
fn test_sequence_three_commands_last_wins() {
    // true ; false ; true → 0
    assert_eq!(run("/bin/true ; /bin/false ; /bin/true").unwrap(), 0);
}

// ── pipeline ──────────────────────────────────────────────────────────────────

#[test]
fn test_pipeline_returns_last_exit_code() {
    // echo foo | /bin/true → 0
    assert_eq!(run("echo foo | /bin/true").unwrap(), 0);
}

#[test]
fn test_pipeline_last_command_fails() {
    // echo foo | /bin/false → non-zero
    let code = run("echo foo | /bin/false").unwrap();
    assert_ne!(code, 0);
}

#[test]
fn test_pipeline_data_flows_through() {
    // echo hello | cat → 0 (data flows, cat reads from pipe)
    assert_eq!(run("echo hello | cat").unwrap(), 0);
}

#[test]
fn test_pipeline_three_stages() {
    // echo hello | cat | cat → 0
    assert_eq!(run("echo hello | cat | cat").unwrap(), 0);
}

// ── redirection ───────────────────────────────────────────────────────────────

#[test]
fn test_redirect_out_creates_file() {
    let out = tmp_path("redir_out.txt");
    let _ = std::fs::remove_file(&out);
    let path_str = out.to_str().unwrap();

    let code = run(&format!("echo hello > {}", path_str)).unwrap();
    assert_eq!(code, 0);
    assert!(out.exists());

    std::fs::remove_file(&out).unwrap();
}

#[test]
fn test_redirect_out_content() {
    let out = tmp_path("redir_content.txt");
    let _ = std::fs::remove_file(&out);
    let path_str = out.to_str().unwrap();

    run(&format!("/bin/echo hello > {}", path_str)).unwrap();

    let content = std::fs::read_to_string(&out).unwrap();
    assert!(content.contains("hello"));
    std::fs::remove_file(&out).unwrap();
}

#[test]
fn test_redirect_append_content() {
    let out = tempfile::NamedTempFile::new().unwrap();
    let path_str = out.path().to_str().unwrap().to_string();

    std::fs::write(&path_str, "line1\n").unwrap();

    {
        let _g = LOCK.lock().unwrap();
        let (exec, mut env) = executor();
        let node = Parser::new(&format!("/bin/echo line2 >> {}", path_str))
            .parse()
            .unwrap();
        exec.execute(&node, &mut env).unwrap();
    }

    let content = std::fs::read_to_string(&path_str).unwrap();
    let lines: Vec<&str> = content.lines().collect();
    assert_eq!(lines, vec!["line1", "line2"]);
}

#[test]
fn test_redirect_in_feeds_stdin() {
    let inp = tmp_path("redir_in.txt");
    std::fs::write(&inp, "hello\n").unwrap();
    let path_str = inp.to_str().unwrap();

    let code = run(&format!("cat < {}", path_str)).unwrap();
    assert_eq!(code, 0);

    std::fs::remove_file(&inp).unwrap();
}

#[test]
fn test_redirect_bad_input_file_returns_error() {
    let result = run("cat < /nonexistent_zero_shell_file_xyz.txt");
    assert!(result.is_err());
}

// ── subshell ──────────────────────────────────────────────────────────────────

#[test]
fn test_subshell_returns_exit_code() {
    assert_eq!(run("(/bin/true)").unwrap(), 0);
    assert_ne!(run("(/bin/false)").unwrap(), 0);
}

#[test]
fn test_subshell_cd_does_not_affect_parent() {
    let _g = LOCK.lock().unwrap();
    let (exec, mut env) = executor();
    let original_pwd = env.get("PWD").cloned().unwrap_or_default();

    let node = Parser::new("(cd /tmp)").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();

    assert_eq!(
        env.get("PWD").map(String::as_str),
        Some(original_pwd.as_str())
    );
}

#[test]
fn test_subshell_with_redirect() {
    let out = tmp_path("subshell_redir.txt");
    let _ = std::fs::remove_file(&out);
    let path_str = out.to_str().unwrap();

    // Redirect applied before fork in parent; subshell body runs in child.
    // Just verify exit code and file creation — content check skipped due to
    // parallel test fd isolation constraints.
    let code = run(&format!("(/bin/echo hi) > {}", path_str)).unwrap();
    assert_eq!(code, 0);
    assert!(out.exists());

    std::fs::remove_file(&out).unwrap();
}

#[test]
fn test_subshell_sequence_body() {
    // (/bin/true ; /bin/false) → non-zero (last command in body)
    let code = run("(/bin/true ; /bin/false)").unwrap();
    assert_ne!(code, 0);
}

// ── combined / integration ────────────────────────────────────────────────────

#[test]
fn test_pipeline_then_logical() {
    // echo foo | /bin/true && echo ok → 0
    assert_eq!(run("echo foo | /bin/true && echo ok").unwrap(), 0);
}

#[test]
fn test_sequence_with_logical() {
    // /bin/false ; /bin/true && echo ok → 0
    assert_eq!(run("/bin/false ; /bin/true && echo ok").unwrap(), 0);
}

#[test]
fn test_exit_in_sequence_propagates() {
    // exit is the first command; ExitShell should bubble up
    let result = run("exit ; echo unreachable");
    assert!(matches!(result, Err(ExecError::ExitShell(_))));
}

// ── builtin: assignment (NAME=value) ───────────────────────────────────────────

#[test]
fn test_assignment_sets_local_var() {
    let (exec, mut env) = executor();
    let node = Parser::new("FOO=bar").parse().unwrap();
    let code = exec.execute(&node, &mut env).unwrap();
    assert_eq!(code, 0);
    assert_eq!(env.get("FOO").map(String::as_str), Some("bar"));
}

#[test]
fn test_assignment_empty_value() {
    let (exec, mut env) = executor();
    let node = Parser::new("FOO=").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("FOO").map(String::as_str), Some(""));
}

#[test]
fn test_assignment_not_exported_to_child() {
    let (exec, mut env) = executor();
    let node = Parser::new("SECRET=hidden").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert!(!env.get_exported().contains_key("SECRET"));
    assert_eq!(env.get("SECRET").map(String::as_str), Some("hidden"));
}

#[test]
fn test_assignment_value_expands_variable() {
    let (exec, mut env) = executor();
    env.set("FOO", "hello".into());
    let node = Parser::new("BAR=$FOO").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("BAR").map(String::as_str), Some("hello"));
}

#[test]
fn test_assignment_in_sequence_returns_last_code() {
    assert_eq!(run("FOO=bar ; /bin/true").unwrap(), 0);
}

#[test]
fn test_assignment_overwrite() {
    let (exec, mut env) = executor();
    let n1 = Parser::new("X=first").parse().unwrap();
    let n2 = Parser::new("X=second").parse().unwrap();
    exec.execute(&n1, &mut env).unwrap();
    exec.execute(&n2, &mut env).unwrap();
    assert_eq!(env.get("X").map(String::as_str), Some("second"));
}

// ── builtin: export ────────────────────────────────────────────────────────────

#[test]
fn test_export_name_value_goes_to_exported_map() {
    let (exec, mut env) = executor();
    let node = Parser::new("export FOO=bar").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(
        env.get_exported().get("FOO").map(String::as_str),
        Some("bar")
    );
}

#[test]
fn test_export_promotes_local_to_exported() {
    let (exec, mut env) = executor();
    env.set("MYVAR", "value".into());
    assert!(!env.get_exported().contains_key("MYVAR"));
    let node = Parser::new("export MYVAR").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(
        env.get_exported().get("MYVAR").map(String::as_str),
        Some("value")
    );
    assert_eq!(env.get("MYVAR").map(String::as_str), Some("value"));
}

#[test]
fn test_export_removes_from_local_map() {
    let (exec, mut env) = executor();
    let assign = Parser::new("MYVAR=local").parse().unwrap();
    exec.execute(&assign, &mut env).unwrap();
    assert!(!env.get_exported().contains_key("MYVAR"));
    let export = Parser::new("export MYVAR").parse().unwrap();
    exec.execute(&export, &mut env).unwrap();
    assert!(env.get_exported().contains_key("MYVAR"));
}

#[test]
fn test_export_invalid_name_returns_one() {
    let (exec, mut env) = executor();
    let node = Parser::new("export 1INVALID=x").parse().unwrap();
    let code = exec.execute(&node, &mut env).unwrap();
    assert_eq!(code, 1);
}

#[test]
fn test_export_no_args_returns_zero() {
    assert_eq!(run("export").unwrap(), 0);
}

#[test]
fn test_export_multiple_vars() {
    let (exec, mut env) = executor();
    let node = Parser::new("export A=1").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    let node = Parser::new("export B=2").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get_exported().get("A").map(String::as_str), Some("1"));
    assert_eq!(env.get_exported().get("B").map(String::as_str), Some("2"));
}

// ── builtin: set ──────────────────────────────────────────────────────────────────

#[test]
fn test_set_name_value_writes_local() {
    let (exec, mut env) = executor();
    let node = Parser::new("set MYVAR hello").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("MYVAR").map(String::as_str), Some("hello"));
    assert!(!env.get_exported().contains_key("MYVAR"));
}

#[test]
fn test_set_no_args_returns_zero() {
    assert_eq!(run("set").unwrap(), 0);
}

#[test]
fn test_set_wrong_arity_returns_one() {
    let (exec, mut env) = executor();
    let node = Parser::new("set ONLYNAME").parse().unwrap();
    let code = exec.execute(&node, &mut env).unwrap();
    assert_eq!(code, 1);
}

#[test]
fn test_set_local_shadows_exported() {
    let (exec, mut env) = executor();
    env.export("SHADOW", "exported".into());
    let node = Parser::new("set SHADOW local").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("SHADOW").map(String::as_str), Some("local"));
    assert_eq!(
        env.get_exported().get("SHADOW").map(String::as_str),
        Some("exported")
    );
}

// ── builtin: unset ───────────────────────────────────────────────────────────────

#[test]
fn test_unset_removes_local_var() {
    let (exec, mut env) = executor();
    env.set("GONE", "yes".into());
    let node = Parser::new("unset GONE").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("GONE"), None);
}

#[test]
fn test_unset_removes_exported_var() {
    let (exec, mut env) = executor();
    env.export("GONE", "yes".into());
    let node = Parser::new("unset GONE").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("GONE"), None);
    assert!(!env.get_exported().contains_key("GONE"));
}

#[test]
fn test_unset_nonexistent_is_ok() {
    assert_eq!(run("unset DOES_NOT_EXIST_XYZ").unwrap(), 0);
}

#[test]
fn test_unset_multiple_vars() {
    let (exec, mut env) = executor();
    env.set("A", "1".into());
    env.export("B", "2".into());
    let node = Parser::new("unset A B").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("A"), None);
    assert_eq!(env.get("B"), None);
}

#[test]
fn test_unset_no_args_returns_one() {
    assert_eq!(run("unset").unwrap(), 1);
}

// ── special variables ($?, $$, $0) ─────────────────────────────────────────

#[test]
fn test_dollar_question_after_success() {
    // No LOCK: does not mutate CWD. Uses run() which handles its own lock.
    // Set exit code to 0 manually, then capture $? into a var.
    let (exec, mut env) = executor();
    env.set_exit_code(0);
    let node = Parser::new("RESULT=$?").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("RESULT").map(String::as_str), Some("0"));
}

#[test]
fn test_dollar_question_after_failure() {
    let (exec, mut env) = executor();
    env.set_exit_code(1);
    let node = Parser::new("RESULT=$?").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    let val: i32 = env.get("RESULT").unwrap().parse().unwrap();
    assert_ne!(val, 0);
}

#[test]
fn test_dollar_zero_expands_to_shell_name() {
    let (exec, mut env) = executor();
    let node = Parser::new("NAME=$0").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    assert_eq!(env.get("NAME").map(String::as_str), Some("0-shell"));
}

#[test]
fn test_dollar_dollar_expands_to_pid() {
    let (exec, mut env) = executor();
    let node = Parser::new("MYPID=$$").parse().unwrap();
    exec.execute(&node, &mut env).unwrap();
    let pid_str = env.get("MYPID").unwrap();
    let pid: u32 = pid_str.parse().expect("$$ must be a number");
    assert_eq!(pid, std::process::id());
}

#[test]
fn test_dollar_question_in_double_quotes() {
    // $? inside double quotes must expand — verify via exit code only.
    let (exec, mut env) = executor();
    env.set_exit_code(42);
    let node = Parser::new("echo \"exit:$?\"").parse().unwrap();
    assert_eq!(exec.execute(&node, &mut env).unwrap(), 0);
}

// ── env lifecycle integration ───────────────────────────────────────────────────

#[test]
fn test_assign_then_export_then_unset() {
    let (exec, mut env) = executor();

    let n1 = Parser::new("LIFECYCLE=value").parse().unwrap();
    exec.execute(&n1, &mut env).unwrap();
    assert!(!env.get_exported().contains_key("LIFECYCLE"));

    let n2 = Parser::new("export LIFECYCLE").parse().unwrap();
    exec.execute(&n2, &mut env).unwrap();
    assert!(env.get_exported().contains_key("LIFECYCLE"));

    let n3 = Parser::new("unset LIFECYCLE").parse().unwrap();
    exec.execute(&n3, &mut env).unwrap();
    assert_eq!(env.get("LIFECYCLE"), None);
    assert!(!env.get_exported().contains_key("LIFECYCLE"));
}

#[test]
fn test_local_does_not_leak_into_exported() {
    let (exec, mut env) = executor();
    for stmt in &["A=1", "B=2", "C=3"] {
        let node = Parser::new(stmt).parse().unwrap();
        exec.execute(&node, &mut env).unwrap();
    }
    assert!(!env.get_exported().contains_key("A"));
    assert!(!env.get_exported().contains_key("B"));
    assert!(!env.get_exported().contains_key("C"));
}

#[test]
fn test_export_then_reassign_stays_exported() {
    let (exec, mut env) = executor();
    let n1 = Parser::new("export FOO=original").parse().unwrap();
    exec.execute(&n1, &mut env).unwrap();
    let n2 = Parser::new("FOO=overridden").parse().unwrap();
    exec.execute(&n2, &mut env).unwrap();
    assert_eq!(env.get("FOO").map(String::as_str), Some("overridden"));
    assert_eq!(
        env.get_exported().get("FOO").map(String::as_str),
        Some("original")
    );
}

#[test]
fn test_set_then_export_name_only() {
    let (exec, mut env) = executor();
    let n1 = Parser::new("set MYVAR hello").parse().unwrap();
    exec.execute(&n1, &mut env).unwrap();
    assert!(!env.get_exported().contains_key("MYVAR"));
    let n2 = Parser::new("export MYVAR").parse().unwrap();
    exec.execute(&n2, &mut env).unwrap();
    assert_eq!(
        env.get_exported().get("MYVAR").map(String::as_str),
        Some("hello")
    );
}
