//! ledger-check: validates ledger.tsv (and, if present, ledger.json and prose files).
//! Usage: ledger-check [REPO_ROOT]   (default: current directory)
//! Exit status 0 = all checks passed, 1 = at least one failure.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

const COLS: [&str; 14] = [
    "id", "topic", "claim", "statement", "who", "doi", "url", "date", "status", "lean_ref",
    "axioms", "our_check", "verification", "notes",
];
const STATUSES: [&str; 6] = [
    "PROVED-published",
    "PROVED-unrefereed",
    "CLAIMED-unverified",
    "FORMALISED-Lean",
    "COMPUTED",
    "FALSE",
];
// Words and strings that must not occur in any shipped prose or data file.
const FORBIDDEN: [&str; 10] = ["new result", "stolen", "??", "/users/", "independently proved", "independently prove", "is wrong", "are wrong", "is incorrect", "verified as correct"];

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// DOI shape: 10.<4..9 digits>/<non-empty, no whitespace>
fn doi_ok(s: &str) -> bool {
    let rest = match s.strip_prefix("10.") {
        Some(r) => r,
        None => return false,
    };
    let mut it = rest.splitn(2, '/');
    let reg = it.next().unwrap_or("");
    let suf = it.next().unwrap_or("");
    reg.len() >= 4
        && reg.len() <= 9
        && reg.chars().all(is_digit)
        && !suf.is_empty()
        && !suf.chars().any(|c| c.is_whitespace())
}

/// Date shape YYYY-MM-DD with plausible ranges.
fn date_ok(s: &str) -> bool {
    let b: Vec<char> = s.chars().collect();
    if b.len() != 10 || b[4] != '-' || b[7] != '-' {
        return false;
    }
    let digits_ok = b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || is_digit(*c));
    if !digits_ok {
        return false;
    }
    let y: u32 = s[0..4].parse().unwrap_or(0);
    let m: u32 = s[5..7].parse().unwrap_or(0);
    let d: u32 = s[8..10].parse().unwrap_or(0);
    let dim = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    };
    (1900..=2100).contains(&y) && d >= 1 && d <= dim
}

fn url_ok(s: &str) -> bool {
    (s.starts_with("https://") || s.starts_with("http://")) && !s.contains(' ')
}

fn has_forbidden_word_first(lower: &str) -> bool {
    // standalone word "first" (priority wording is not used in this ledger)
    let bytes: Vec<char> = lower.chars().collect();
    let pat: Vec<char> = "first".chars().collect();
    let n = bytes.len();
    let mut i = 0;
    while i + pat.len() <= n {
        if bytes[i..i + pat.len()] == pat[..] {
            let before = i == 0 || !bytes[i - 1].is_alphanumeric();
            let after = i + pat.len() == n || !bytes[i + pat.len()].is_alphanumeric();
            if before && after {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn main() {
    let root: PathBuf = std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let mut errors: Vec<String> = Vec::new();
    let tsv_path = root.join("ledger.tsv");
    let text = match fs::read_to_string(&tsv_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("cannot read {}: {}", tsv_path.display(), e);
            exit(1);
        }
    };
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    if header != COLS {
        errors.push(format!("header mismatch: expected {:?}, found {:?}", COLS, header));
    }
    let mut ids: HashSet<String> = HashSet::new();
    let mut rows = 0usize;
    let mut id_list: Vec<String> = Vec::new();
    for (ln, line) in lines.enumerate() {
        let lno = ln + 2;
        if line.trim().is_empty() {
            errors.push(format!("line {}: empty line", lno));
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != COLS.len() {
            errors.push(format!("line {}: {} fields, expected {}", lno, f.len(), COLS.len()));
            continue;
        }
        rows += 1;
        let id = f[0];
        id_list.push(id.to_string());
        // id shape: UPPER-DIGITS, e.g. CASES-001
        let idok = {
            let mut p = id.splitn(2, '-');
            let a = p.next().unwrap_or("");
            let b = p.next().unwrap_or("");
            !a.is_empty()
                && a.chars().all(|c| c.is_ascii_uppercase())
                && b.len() == 3
                && b.chars().all(is_digit)
        };
        if !idok {
            errors.push(format!("line {}: bad id shape {:?} (want TOPIC-NNN)", lno, id));
        }
        if !ids.insert(id.to_string()) {
            errors.push(format!("line {}: duplicate id {}", lno, id));
        }
        for (i, name) in COLS.iter().enumerate() {
            if f[i].trim().is_empty() {
                errors.push(format!("{}: empty field {}", id, name));
            }
            if f[i] != f[i].trim() {
                errors.push(format!("{}: field {} has leading or trailing space", id, name));
            }
        }
        if !STATUSES.contains(&f[8]) {
            errors.push(format!("{}: unknown status {:?}", id, f[8]));
        }
        if !date_ok(f[7]) {
            errors.push(format!("{}: bad date {:?} (want YYYY-MM-DD)", id, f[7]));
        }
        let doi = f[5];
        let url = f[6];
        if doi == "-" && url == "-" {
            errors.push(format!("{}: no source (doi and url both '-')", id));
        }
        if doi != "-" && !doi_ok(doi) {
            errors.push(format!("{}: bad DOI shape {:?}", id, doi));
        }
        if url != "-" && !url_ok(url) {
            errors.push(format!("{}: bad url {:?}", id, url));
        }
        // Status-specific requirements.
        if f[8] == "FORMALISED-Lean" && (f[9] == "-" || f[10] == "-") {
            errors.push(format!("{}: FORMALISED-Lean needs lean_ref and axioms", id));
        }
        if f[8] == "CLAIMED-unverified" && f[11] == "-" {
            errors.push(format!("{}: CLAIMED-unverified needs an our_check statement", id));
        }
        if f[12].trim().is_empty() {
            errors.push(format!("{}: missing verification field", id));
        }
        // The ledger never says that someone's proof is wrong or audited by us.
        let low = line.to_lowercase();
        if low.contains("is wrong") || low.contains("we audited") || low.contains("audited by us") {
            errors.push(format!("{}: wording rule violated (wrong/audited)", id));
        }
    }
    if rows == 0 {
        errors.push("no data rows".to_string());
    }
    // ledger.json must list exactly the same ids (cheap textual check, no JSON library).
    let json_path = root.join("ledger.json");
    match fs::read_to_string(&json_path) {
        Ok(j) => {
            let n = j.matches("\"id\":").count();
            if n != rows {
                errors.push(format!("ledger.json has {} ids, ledger.tsv has {}", n, rows));
            }
            for id in &id_list {
                let key = format!("\"id\": \"{}\"", id);
                if !j.contains(&key) {
                    errors.push(format!("ledger.json lacks {}", id));
                }
            }
        }
        Err(_) => errors.push("ledger.json missing".to_string()),
    }
    // Prose and data files: forbidden wording.
    for name in ["README.md", "LEDGER.md", "CHANGES.md", "ledger.tsv", "ledger.json", "CITATION.cff", "reports/VERIFICATION_REPORT.md"] {
        let p: PathBuf = root.join(name);
        if let Ok(t) = fs::read_to_string(&p) {
            let low = t.to_lowercase();
            for w in FORBIDDEN.iter() {
                if low.contains(w) {
                    errors.push(format!("{}: forbidden string {:?}", name, w));
                }
            }
            if has_forbidden_word_first(&low) {
                errors.push(format!("{}: forbidden priority word 'first'", name));
            }
        }
    }
    // scripts must be executable
    check_exec(&root.join("scripts"), &mut errors);
    if errors.is_empty() {
        println!("ledger-check: OK ({} rows, {} statuses allowed)", rows, STATUSES.len());
    } else {
        for e in &errors {
            eprintln!("FAIL: {}", e);
        }
        eprintln!("ledger-check: {} failure(s)", errors.len());
        exit(1);
    }
}

#[cfg(unix)]
fn check_exec(dir: &Path, errors: &mut Vec<String>) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                let mode = fs::metadata(&p).map(|m| m.permissions().mode()).unwrap_or(0);
                if mode & 0o111 == 0 {
                    errors.push(format!("{} is not executable", p.display()));
                }
            }
        }
    }
}
#[cfg(not(unix))]
fn check_exec(_dir: &Path, _errors: &mut Vec<String>) {}
