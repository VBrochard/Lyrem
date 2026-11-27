use std::fs::read_dir;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use crate::elf::parser::parse_elf;
use crate::elf::security::RelroStatus;
use crate::elf::security::SecurityAnalysis;
use crate::elf::security::Status;
use crate::elf::security::analyze;

#[derive(Debug)]
pub enum ScanIssue {
    NxDisabled,
    PieDisabled,
    RelroNone,
    RwxSegments(usize),
}

#[derive(Debug)]
pub struct ScanFinding {
    pub path: PathBuf,
    pub issues: Vec<ScanIssue>,
}

#[derive(Debug)]
pub struct ScanReport {
    pub scanned_files: usize,
    pub elf_files: usize,
    pub suspicious_files: usize,
    pub findings: Vec<ScanFinding>,
}

fn find_issues(analysis: &SecurityAnalysis) -> Vec<ScanIssue> {
    let mut result: Vec<ScanIssue> = Vec::new();
    if analysis.nx == Status::Disabled {
        result.push(ScanIssue::NxDisabled);
    }
    if analysis.pie == Status::Disabled {
        result.push(ScanIssue::PieDisabled);
    }
    if analysis.relro == RelroStatus::None {
        result.push(ScanIssue::RelroNone);
    }
    if !analysis.rwx_segments.is_empty() {
        result.push(ScanIssue::RwxSegments(analysis.rwx_segments.len()));
    }
    result
}

pub fn scan_directory(path: &Path) -> Result<ScanReport, io::Error> {
    let find: Vec<ScanFinding> = Vec::new();
    let mut response = ScanReport {
        scanned_files: 0,
        elf_files: 0,
        suspicious_files: 0,
        findings: find,
    };
    let entries = read_dir(path)?;
    for entry_result in entries {
        let ent = entry_result?;
        if ent.file_type()?.is_file() {
            response.scanned_files += 1;
            if let Ok(metadata) = parse_elf(&ent.path()) {
                response.elf_files += 1;
                let analyse = analyze(&metadata);
                let issues = find_issues(&analyse);
                if !issues.is_empty() {
                    response.suspicious_files += 1;
                    let report = ScanFinding {
                        path: ent.path(),
                        issues,
                    };
                    response.findings.push(report);
                }
            }
        }
    }
    Ok(response)
}
