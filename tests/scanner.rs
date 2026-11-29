/*
Build the generated test assets before running the test suite.
*/

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lyrem::scanner::scan_directory;

    #[test]
    fn test_scan_directory() {
        let path = Path::new("tests/assets/generated");
        let report = scan_directory(path, false).unwrap();
        assert_eq!(report.scanned_files, 5);
        assert_eq!(report.elf_files, 5);
        assert_eq!(report.suspicious_files, 3);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.path.ends_with("rwx"))
        );
        assert!(
            !report
                .findings
                .iter()
                .any(|finding| finding.path.ends_with("hello_execstack"))
        );
    }

    #[test]
    fn test_scan_directory_rec() {
        let path = Path::new("tests/assets/generated");
        let report = scan_directory(path, true).unwrap();
        assert_eq!(report.scanned_files, 9);
        assert_eq!(report.elf_files, 8);
        assert_eq!(report.suspicious_files, 6);
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.path.ends_with("rwx"))
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.path.ends_with("hello_execstack"))
        );
    }
}
