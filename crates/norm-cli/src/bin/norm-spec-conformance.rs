//! Independent arbitrary-candidate conformance runner for norm-spec.

mod conformance;

use std::{path::PathBuf, process::ExitCode};

use clap::{CommandFactory, Parser, error::ErrorKind};
use norm_spec_core::contract_suite;

use conformance::{ConformanceReport, run};

#[derive(Debug, Parser)]
#[command(
    name = "norm-spec-conformance",
    version,
    about = "Run the frozen norm-spec CLI contract against an arbitrary candidate"
)]
struct Cli {
    /// Exact candidate binary to execute.
    #[arg(long)]
    candidate: Option<PathBuf>,
    /// Exact exported contract bundle to verify and execute.
    #[arg(long)]
    contract_dir: Option<PathBuf>,
    /// Contract suite the bundle must belong to (default: the A1 suite).
    #[arg(long, default_value = "norm-spec/a1-cli/v1")]
    suite: String,
    /// Pretty-print the JSON report.
    #[arg(long)]
    pretty: bool,
}

fn main() -> ExitCode {
    let arguments = match Cli::try_parse() {
        Ok(arguments) => arguments,
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            return emit(&ConformanceReport::usage(error.to_string()), false, 2);
        }
    };

    let Some(suite) = contract_suite(&arguments.suite) else {
        let message = format!(
            "unknown suite {}; this runner ships {}",
            arguments.suite,
            known_suites()
        );
        return emit(&ConformanceReport::usage(message), arguments.pretty, 2);
    };

    let (Some(candidate), Some(contract_dir)) = (arguments.candidate, arguments.contract_dir)
    else {
        let message = Cli::command()
            .error(
                ErrorKind::MissingRequiredArgument,
                "--candidate and --contract-dir are required",
            )
            .to_string();
        return emit(&ConformanceReport::usage(message), arguments.pretty, 2);
    };

    let outcome = run(&candidate, &contract_dir, suite);
    emit(&outcome.report, arguments.pretty, outcome.exit_code)
}

fn known_suites() -> String {
    norm_spec_core::CONTRACT_SUITES
        .iter()
        .map(|suite| suite.id)
        .collect::<Vec<_>>()
        .join(", ")
}

fn emit(report: &ConformanceReport, pretty: bool, exit_code: u8) -> ExitCode {
    let serialized = if pretty {
        serde_json::to_string_pretty(report)
    } else {
        serde_json::to_string(report)
    };
    match serialized {
        Ok(json) => {
            println!("{json}");
            ExitCode::from(exit_code)
        }
        Err(error) => {
            eprintln!("norm-spec-conformance serialization failure: {error}");
            ExitCode::from(2)
        }
    }
}
