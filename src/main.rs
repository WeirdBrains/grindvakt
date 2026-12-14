use anyhow::Result;
use clap::Parser;
use grindvakt as _; // ensure lib crate is linked
use grindvakt::cli;
use tracing_subscriber::EnvFilter;

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    match run().await {
        Ok(0) => {}
        Ok(code) => std::process::exit(i32::from(code)),
        Err(Failure { err, code }) => {
            eprintln!("{}", grindvakt::report::render(&err));
            std::process::exit(code);
        }
    }
}

/// An error and the exit code it gets: 2 for `sync` (nothing could run), 1 for other commands.
struct Failure {
    err: anyhow::Error,
    code: i32,
}

fn failed(code: i32) -> impl FnOnce(anyhow::Error) -> Failure {
    move |err| Failure { err, code }
}

async fn run() -> std::result::Result<u8, Failure> {
    // Parse first to decide logging (Windows service run initializes its own file logger)
    let args = cli::Args::parse();
    let ok = |r: Result<()>| r.map(|()| 0).map_err(failed(1));
    #[cfg(target_os = "windows")]
    let is_service_run = matches!(
        args.command,
        cli::Command::Service {
            cmd: cli::ServiceCmd::Run(_)
        }
    );
    #[cfg(not(target_os = "windows"))]
    let is_service_run = false;
    if !is_service_run {
        let default_filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info,hyper=warn,reqwest=warn"));
        tracing_subscriber::fmt()
            .with_env_filter(default_filter)
            .with_target(false)
            .compact()
            .init();
    }

    match args.command {
        cli::Command::Sync(cmd) => cmd.run().await.map_err(failed(2)),
        cli::Command::Init(cmd) => ok(cmd.run().await),
        cli::Command::Record { cmd } => ok(cmd.run().await),
        cli::Command::Config { cmd } => ok(cmd.run()),
        cli::Command::Provider { cmd } => ok(cmd.run().await),
        cli::Command::Recover(cmd) => ok(cmd.run().await),
        cli::Command::ChangePassword(cmd) => ok(cmd.run().await),
        cli::Command::Service { cmd } => ok(cmd.run().await),
    }
}
