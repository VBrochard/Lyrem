use clap::{Parser, Subcommand};
use lyrem::elf::metadata::ElfMetadata;
use lyrem::elf::parser::parse_elf;
use lyrem::elf::security::SecurityAnalysis;
use lyrem::elf::security::analyze;
use lyrem::output::cli::print_error;
use lyrem::output::cli::print_metadata;
use lyrem::output::cli::print_program_headers;
use lyrem::output::cli::print_security_analysis;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Security analysis tool for Linux ELF binaries")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze one ELF file
    File {
        /// ELF file path
        path: PathBuf,
        /// Output as JSON
        #[arg(long)]
        json: bool,
        /// Show the full report
        #[arg(long)]
        full: bool,
    },
    /// Scan files in a directory
    Scan {
        /// Directory to scan
        directory: PathBuf,
    },
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    metadata: &'a ElfMetadata,
    security_analysis: &'a SecurityAnalysis,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::File { path, json, full } => match parse_elf(&path) {
            Ok(metadata) => {
                let analysis = analyze(&metadata);
                let output = JsonOutput {
                    metadata: &metadata,
                    security_analysis: &analysis,
                };

                if json {
                    match serde_json::to_string_pretty(&output) {
                        Ok(json) => println!("{json}"),
                        Err(error) => eprintln!("JSON error: {error}"),
                    }
                } else if full {
                    print_metadata(&metadata);
                    print_security_analysis(&analysis);
                    print_program_headers(&metadata);
                } else {
                    print_security_analysis(&analysis);
                }
            }
            Err(error) => print_error(&error),
        },

        Commands::Scan { directory } => match lyrem::scanner::scan_directory(&directory) {
            Ok(report) => {
                println!("Scanned files    : {}", report.scanned_files);
                println!("ELF files        : {}", report.elf_files);
                println!("Suspicious files : {}", report.suspicious_files);

                for finding in report.findings {
                    println!("\n{}", finding.path.display());
                    for issue in finding.issues {
                        println!("  - {issue:?}");
                    }
                }
            }
            Err(error) => eprintln!("Scan error: {error}"),
        },
    }
}
