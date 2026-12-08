mod cli;
mod workflows;

fn studioultra_command() -> std::process::Command {
    let executable = std::env::var_os("NEXTEST_BIN_EXE_studioultra_cli").unwrap_or_else(|| env!("CARGO_BIN_EXE_studioultra-cli").into());
    std::process::Command::new(executable)
}

#[test]
fn cli_executable_is_resolved() {
    assert!(std::path::Path::new(studioultra_command().get_program()).is_file());
}
