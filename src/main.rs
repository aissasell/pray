use std::io::{self, IsTerminal};
use std::process::ExitCode;

use clap::Parser;
use pray::app;
use pray::cache::{default_cache_dir, FsCacheStore};
use pray::cli::Cli;
use pray::clock::SystemClock;
use pray::config::{default_config_path, EnvConfig};
use pray::http::{UreqHttpClient, ONELINE_TIMEOUT};
use pray::location::timezone::IanaSystemTimezone;

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            let _ = err.print();
            return if err.use_stderr() {
                ExitCode::from(2)
            } else {
                ExitCode::SUCCESS
            };
        }
    };

    let silent_errors = cli.command.is_none() && cli.prayer.oneline;

    let config_path = match default_config_path() {
        Ok(path) => path,
        Err(err) => {
            if !silent_errors {
                eprintln!("error: {err}");
            }
            return err.exit_code();
        }
    };
    let cache_dir = match default_cache_dir() {
        Ok(dir) => dir,
        Err(err) => {
            if !silent_errors {
                eprintln!("error: {err}");
            }
            return err.exit_code();
        }
    };

    let env = EnvConfig::from_env();
    let http = if silent_errors {
        UreqHttpClient::with_total_timeout(ONELINE_TIMEOUT)
    } else {
        UreqHttpClient::default()
    };
    let cache = FsCacheStore::new(cache_dir);
    let clock = SystemClock;
    let sys_tz = IanaSystemTimezone;
    let is_tty = io::stdout().is_terminal();

    let stdin = io::stdin();
    let mut stdin_lock = stdin.lock();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();
    let stderr = io::stderr();
    let mut stderr_lock = stderr.lock();

    match app::run(
        &cli,
        &env,
        &config_path,
        &http,
        &cache,
        &clock,
        &sys_tz,
        is_tty,
        &mut stdin_lock,
        &mut stdout_lock,
        &mut stderr_lock,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if !silent_errors {
                eprintln!("error: {err}");
            }
            err.exit_code()
        }
    }
}
