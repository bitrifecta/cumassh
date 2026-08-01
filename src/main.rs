mod app;
mod config;
mod logging;
mod security;
mod ssh;
mod terminal;
mod tui;

use std::{error::Error, panic, time::Duration};

use app::{App, events::EventSource};

type AppResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[tokio::main]
async fn main() -> AppResult<()> {
    install_panic_hook();

    match parse_cli_action(std::env::args().skip(1)) {
        Ok(CliAction::Run) => run().await,
        Ok(CliAction::Help) => {
            print_help();
            Ok(())
        }
        Ok(CliAction::Version) => {
            print_version();
            Ok(())
        }
        Err(message) => {
            eprintln!("{message}\n");
            print_help();
            std::process::exit(2);
        }
    }
}

async fn run() -> AppResult<()> {
    let mut events = EventSource::new(Duration::from_millis(250));
    let mut app = App::load(events.session_sender())?;
    let mut tui = tui::Tui::enter()?;

    app.resize(tui.viewport()?);

    while !app.should_quit() {
        tui.draw(&app)?;
        let event = events.next().await?;
        app.handle_event(event);
    }

    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CliAction {
    Run,
    Help,
    Version,
}

fn parse_cli_action<I, S>(args: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut action = CliAction::Run;

    for arg in args {
        let next = match arg.as_ref() {
            "-h" | "--help" | "help" => CliAction::Help,
            "-V" | "--version" | "version" => CliAction::Version,
            unknown => return Err(format!("unknown argument: {unknown}")),
        };

        if action != CliAction::Run {
            return Err("only one command option can be used at a time".to_string());
        }

        action = next;
    }

    Ok(action)
}

fn print_help() {
    println!(
        "ant-ssh {}\n\nUsage:\n  ant-ssh\n  ant-ssh --version\n  ant-ssh --help\n\nStarts the ant-ssh SSH client TUI when no option is provided.",
        env!("CARGO_PKG_VERSION")
    );
}

fn print_version() {
    println!("ant-ssh {}", env!("CARGO_PKG_VERSION"));
}

fn install_panic_hook() {
    let original_hook = panic::take_hook();

    panic::set_hook(Box::new(move |panic_info| {
        let _ = tui::restore_terminal();
        original_hook(panic_info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_empty_args_as_tui_run() {
        assert_eq!(
            parse_cli_action(std::iter::empty::<&str>()).unwrap(),
            CliAction::Run
        );
    }

    #[test]
    fn parses_help_aliases() {
        assert_eq!(parse_cli_action(["--help"]).unwrap(), CliAction::Help);
        assert_eq!(parse_cli_action(["-h"]).unwrap(), CliAction::Help);
        assert_eq!(parse_cli_action(["help"]).unwrap(), CliAction::Help);
    }

    #[test]
    fn parses_version_aliases() {
        assert_eq!(parse_cli_action(["--version"]).unwrap(), CliAction::Version);
        assert_eq!(parse_cli_action(["-V"]).unwrap(), CliAction::Version);
        assert_eq!(parse_cli_action(["version"]).unwrap(), CliAction::Version);
    }

    #[test]
    fn rejects_unknown_args() {
        assert!(parse_cli_action(["--bad"]).is_err());
    }

    #[test]
    fn rejects_multiple_command_options() {
        assert!(parse_cli_action(["--help", "--version"]).is_err());
    }
}
