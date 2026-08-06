use std::path::PathBuf;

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
