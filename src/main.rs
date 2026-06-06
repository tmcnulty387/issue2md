use chrono::{DateTime, Utc};
use clap::Parser;
use regex::Regex;
use regex_macro::regex;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    url: String,
    file: Option<String>,
}

struct IssueId {
    owner: String,
    repo: String,
    issue_number: u64,
}

fn parse_github_issue(url: &str) -> Option<IssueId> {
    let re: &Regex = regex!(r"github\.com/([^/]+)/([^/]+)/issues/(\d+)");
    let caps: regex::Captures = re.captures(url)?;

    let owner: String = caps[1].to_string();
    let repo: String = caps[2].to_string();
    let issue_number: u64 = caps[3].parse::<u64>().ok()?;

    Some(IssueId {
        owner,
        repo,
        issue_number,
    })
}

fn relative_time(ts: &str) -> String {
    let Ok(dt) = ts.parse::<DateTime<Utc>>() else {
        return ts.to_string();
    };
    let secs = Utc::now().signed_duration_since(dt).num_seconds();
    match secs {
        s if s < 60 => "just now".to_string(),
        s if s < 3600 => format!("{} minutes ago", s / 60),
        s if s < 86400 => format!("{} hours ago", s / 3600),
        s if s < 604800 => format!("{} days ago", s / 86400),
        s if s < 2592000 => format!("{} weeks ago", s / 604800),
        s => format!("{} months ago", s / 2592000),
    }
}

fn render_events(events: &[&serde_json::Value]) -> String {
    let mut md = String::new();
    for event in events {
        let actor = event["actor"]["login"].as_str().unwrap_or("unknown");
        let created_at = relative_time(event["created_at"].as_str().unwrap_or(""));
        match event["event"].as_str() {
            Some("commented") => {
                let comment = event["body"].as_str().unwrap_or("");
                md.push_str(&format!(
                    "\n---\n**{}** commented on {}:\n\n{}\n",
                    actor, created_at, comment
                ));
            }
            Some("labeled") => {
                let label = event["label"]["name"].as_str().unwrap_or("");
                md.push_str(&format!(
                    "\n---\n**{}** added label `{}` on {}\n",
                    actor, label, created_at
                ));
            }
            Some("closed") => {
                md.push_str(&format!(
                    "\n---\n**{}** closed this on {}\n",
                    actor, created_at
                ));
            }
            Some("reopened") => {
                md.push_str(&format!(
                    "\n---\n**{}** reopened this on {}\n",
                    actor, created_at
                ));
            }
            Some("assigned") => {
                let assignee = event["assignee"]["login"].as_str().unwrap_or("");
                md.push_str(&format!(
                    "\n---\n**{}** assigned **{}** on {}\n",
                    actor, assignee, created_at
                ));
            }
            Some("cross-referenced") => {
                let pr_number = event["source"]["issue"]["number"].as_u64().unwrap_or(0);
                let pr_title = event["source"]["issue"]["title"].as_str().unwrap_or("");
                md.push_str(&format!(
                    "\n---\n**{}** linked a pull request that will close this issue {}:\n{} `#{}`\n",
                    actor, created_at, pr_title, pr_number
                ));
            }
            _ => {}
        }
    }
    md
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Usage: issue2md URL [FILE]
    let args = Args::parse();

    let id: IssueId = parse_github_issue(&args.url).unwrap_or_else(|| {
        eprintln!("Invalid GitHub issue URL: {}", args.url);
        std::process::exit(1);
    });
    let output = std::process::Command::new("gh")
        .args([
            "api",
            &format!("/repos/{}/{}/issues/{}", id.owner, id.repo, id.issue_number),
        ])
        .output()?;
    let raw = String::from_utf8(output.stdout)?;
    if raw
        .trim()
        .starts_with("Request forbidden by administrative rules")
    {
        eprintln!("{}", raw.trim());
        std::process::exit(1);
    }
    let issue: serde_json::Value = serde_json::from_str(&raw)?;
    let title = issue["title"].as_str().unwrap_or("").to_string();
    let body = {
        let raw_body = issue["body"].as_str().unwrap_or("").to_string();
        regex!(r"#(\d+)").replace_all(&raw_body, "`#$1`").to_string()
    };

    let tl_output = std::process::Command::new("gh")
        .args([
            "api",
            &format!(
                "/repos/{}/{}/issues/{}/timeline",
                id.owner, id.repo, id.issue_number
            ),
        ])
        .output()?;
    let tl_raw = String::from_utf8(tl_output.stdout)?;
    let timeline: serde_json::Value = serde_json::from_str(&tl_raw)?;
    let events: Vec<&serde_json::Value> = timeline
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter(|e| {
                    matches!(
                        e["event"].as_str(),
                        Some("commented" | "labeled" | "closed" | "reopened" | "assigned" | "cross-referenced")
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    let mut md = format!("# {}\n\n{}\n", title, body);
    md.push_str(&render_events(&events));

    let path = args
        .file
        .unwrap_or_else(|| format!("{}-{}.md", id.repo, id.issue_number));
    std::fs::write(&path, &md)?;

    Ok(())
}
