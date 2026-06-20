use clap::Parser;
use dx::cli::{Cli, Command};

fn main() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();
    // `tracing_subscriber::fmt().init()` already installs the log-to-tracing
    // bridge itself (via its default `tracing-log` feature), so this is
    // usually a harmless no-op; call it anyway so the bridge is guaranteed
    // to exist even if that default feature ever changes upstream.
    let _ = tracing_log::LogTracer::init();

    let cli = Cli::parse();

    let result = match cli.command {
        Command::Fixup(args) => dx::fixup::run(args),
    };

    if let Err(err) = result {
        eprintln!("dx: {err}");
        std::process::exit(1);
    }
}
