mod cli;
mod collect;
mod forecast;
mod page;
mod render;
mod report;
mod server;
mod store;
mod supervisor;
mod text;

use cli_command_kit::{Mode, display_message};
use std::{
    io::{self, ErrorKind, Write},
    process::ExitCode,
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let mode = Mode::from_env();
    let mut out = io::stdout().lock();
    let result = cli::run(std::env::args_os(), mode, &mut out).await;
    match result.and_then(|code| Ok(out.flush().map(|()| code)?)) {
        Ok(code) => ExitCode::from(code),
        // The reader, such as `head`, has seen enough.
        Err(error) if is_closed_pipe(&error) => ExitCode::SUCCESS,
        Err(error) => {
            let prefix = if mode == Mode::Agent {
                "ERR:"
            } else {
                "[ERROR]"
            };
            eprintln!("{prefix} {}", display_message(&format!("{error:#}")));
            ExitCode::FAILURE
        }
    }
}

fn is_closed_pipe(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == ErrorKind::BrokenPipe)
}
