#![forbid(unsafe_code)]
//! SigmaOS-adaptability — adaptability assessment CLI.
//!
//! Commands:
//!   assessment add <name> <system|app|org|process|tech> <subject-id>
//!   assessments
//!   strategy add <id> <name> <domain> <low|medium|high|critical>
//!   strategies
//!   search <query>
//!   stats
//!
//! State: `--file PATH`, `$SIGMAOS_ADAPTABILITY_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/adaptability.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use adaptability::{
    AdaptabilityDomain, AdaptabilityStrategy, AdaptabilityTracker, StrategyPriority, SubjectType,
};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-adaptability: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-adaptability [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 assessment add <name> <system|app|org|process|tech> <subject-id>\n\
         \x20 assessments\n\
         \x20 strategy add <id> <name> <domain> <priority>\n\
         \x20 strategies\n\
         \x20 search <query>\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_ADAPTABILITY_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/adaptability.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/adaptability.json"))
        })
        .unwrap_or_else(|| PathBuf::from("adaptability.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn parse_subject(s: &str) -> Option<SubjectType> {
    Some(match s.to_ascii_lowercase().as_str() {
        "system" => SubjectType::System,
        "app" | "application" => SubjectType::Application,
        "org" | "organization" => SubjectType::Organization,
        "process" => SubjectType::Process,
        "tech" | "technology" => SubjectType::Technology,
        _ => return None,
    })
}

fn subject_name(s: &SubjectType) -> &'static str {
    match s {
        SubjectType::System => "system",
        SubjectType::Application => "app",
        SubjectType::Organization => "org",
        SubjectType::Process => "process",
        SubjectType::Technology => "tech",
    }
}

fn parse_domain(s: &str) -> Option<AdaptabilityDomain> {
    Some(match s.to_ascii_lowercase().as_str() {
        "technical" => AdaptabilityDomain::Technical,
        "organizational" | "org" => AdaptabilityDomain::Organizational,
        "process" => AdaptabilityDomain::Process,
        "technology" | "tech" => AdaptabilityDomain::Technology,
        "business" => AdaptabilityDomain::Business,
        "environmental" | "env" => AdaptabilityDomain::Environmental,
        _ => return None,
    })
}

fn domain_name(d: &AdaptabilityDomain) -> &'static str {
    match d {
        AdaptabilityDomain::Technical => "technical",
        AdaptabilityDomain::Organizational => "organizational",
        AdaptabilityDomain::Process => "process",
        AdaptabilityDomain::Technology => "technology",
        AdaptabilityDomain::Business => "business",
        AdaptabilityDomain::Environmental => "environmental",
    }
}

fn parse_priority(s: &str) -> Option<StrategyPriority> {
    Some(match s.to_ascii_lowercase().as_str() {
        "low" => StrategyPriority::Low,
        "medium" | "med" => StrategyPriority::Medium,
        "high" => StrategyPriority::High,
        "critical" | "crit" => StrategyPriority::Critical,
        _ => return None,
    })
}

fn priority_name(p: &StrategyPriority) -> &'static str {
    match p {
        StrategyPriority::Low => "low",
        StrategyPriority::Medium => "medium",
        StrategyPriority::High => "high",
        StrategyPriority::Critical => "critical",
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut tracker = match AdaptabilityTracker::load_from(&path) {
        Ok(t) => t,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "assessment" => match cmd_args.first().map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(st), Some(sid)) =
                    (cmd_args.get(1), cmd_args.get(2), cmd_args.get(3))
                else {
                    return fail("usage: assessment add <name> <type> <subject-id>");
                };
                let Some(st) = parse_subject(st) else {
                    return fail("invalid subject type");
                };
                let id = tracker.create_assessment(name.clone(), st, sid.clone());
                println!("{id}");
                dirty = true;
                ExitCode::SUCCESS
            }
            _ => fail("usage: assessment add ..."),
        },
        "assessments" => {
            for a in tracker.get_all_assessments() {
                println!(
                    "{}\t{}\t{}\t{}\tscore:{:.1}",
                    a.id,
                    a.name,
                    subject_name(&a.subject_type),
                    a.subject_id,
                    a.overall_score
                );
            }
            ExitCode::SUCCESS
        }
        "strategy" => match cmd_args.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(name), Some(d), Some(p)) = (
                    cmd_args.get(1),
                    cmd_args.get(2),
                    cmd_args.get(3),
                    cmd_args.get(4),
                ) else {
                    return fail("usage: strategy add <id> <name> <domain> <priority>");
                };
                let (Some(d), Some(p)) = (parse_domain(d), parse_priority(p)) else {
                    return fail("invalid domain or priority");
                };
                tracker.add_strategy(AdaptabilityStrategy {
                    id: id.clone(),
                    name: name.clone(),
                    description: String::new(),
                    domain: d,
                    expected_improvement: 0.0,
                    implementation_cost: 0.0,
                    time_to_implement: 0,
                    priority: p,
                });
                dirty = true;
                ExitCode::SUCCESS
            }
            _ => fail("usage: strategy add ..."),
        },
        "strategies" => {
            for s in tracker.get_all_strategies() {
                println!(
                    "{}\t{}\t{}\t{}",
                    s.id,
                    s.name,
                    domain_name(&s.domain),
                    priority_name(&s.priority)
                );
            }
            ExitCode::SUCCESS
        }
        "search" => {
            let q = cmd_args.join(" ");
            for a in tracker.search_assessments(&q) {
                println!("{}\t{}\t{}", a.id, a.name, a.subject_id);
            }
            ExitCode::SUCCESS
        }
        "stats" => {
            let st = tracker.get_statistics();
            println!("assessments: {}", st.total_assessments);
            println!("strategies: {}", st.total_strategies);
            println!("avg_score: {:.2}", st.avg_adaptability_score);
            println!("high: {}", st.high_adaptability_count);
            println!("low: {}", st.low_adaptability_count);
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = tracker.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
