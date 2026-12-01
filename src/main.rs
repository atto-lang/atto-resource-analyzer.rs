mod input;
use std::{collections::BTreeMap, io, process::ExitCode};

#[derive(Default)]
struct Resource {
    limit: Option<u64>,
    peak: Option<u64>,
}

fn summarize(input: &str) -> Result<BTreeMap<&str, Resource>, String> {
    let mut resources: BTreeMap<&str, Resource> = BTreeMap::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let error = |message| format!("line {}: {message}", index + 1);
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        let [operation, name, amount] = fields.as_slice() else {
            return Err(error("expected limit/sample RESOURCE AMOUNT"));
        };
        let amount = amount.parse::<u64>().map_err(|_| error("invalid amount"))?;
        let resource = resources.entry(name).or_default();
        match *operation {
            "limit" if resource.limit.is_none() => resource.limit = Some(amount),
            "limit" => return Err(error("duplicate limit")),
            "sample" => resource.peak = Some(resource.peak.map_or(amount, |peak| peak.max(amount))),
            _ => return Err(error("expected limit or sample")),
        }
    }
    for (name, row) in &resources {
        if row.limit.is_none() || row.peak.is_none() {
            return Err(format!("{name}: expected a limit and at least one sample"));
        }
    }
    if resources.is_empty() {
        return Err("no resource records".into());
    }
    Ok(resources)
}

fn run() -> Result<bool, String> {
    if std::env::args_os().len() != 1 {
        return Err("unexpected arguments".into());
    }
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    let mut passing = true;
    for (name, row) in summarize(&input)? {
        let (Some(limit), Some(peak)) = (row.limit, row.peak) else {
            return Err(format!("{name}: incomplete measurements"));
        };
        let status = if peak > limit {
            passing = false;
            "over budget"
        } else {
            "within budget"
        };
        println!("{name}: peak={peak} limit={limit} {status}");
    }
    Ok(passing)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_peak_even_if_final_sample_is_lower() {
        let rows = summarize("sample mailbox 8\nlimit mailbox 7\nsample mailbox 1").unwrap();
        assert_eq!(rows["mailbox"].peak, Some(8));
        assert_eq!(rows["mailbox"].limit, Some(7));
    }

    #[test]
    fn rejects_missing_evidence_and_duplicate_limits() {
        assert!(summarize("limit mailbox 1").is_err());
        assert!(summarize("limit mailbox 1\nlimit mailbox 2\nsample mailbox 1").is_err());
    }
}
