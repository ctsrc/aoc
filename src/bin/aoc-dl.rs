use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use chrono::{Datelike, Utc};
use clap::Parser;
use reqwest::blocking::Client;
use reqwest::cookie::Jar;
use reqwest::{StatusCode, Url};

const FIRST_YEAR: u16 = 2015;
const LAST_DAY: u8 = 25;
const USER_AGENT: &str = "aoc-fetch/0.1 (personal puzzle input downloader)";
const BASE_URL: &str = "https://adventofcode.com";
const REQUEST_DELAY: Duration = Duration::from_secs(1);

/// Download Advent of Code puzzle inputs, or just update the saved session token.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Download all available puzzle inputs (all years, or the year given with --year)
    #[arg(short, long)]
    all: bool,

    /// Puzzle year, e.g. 2023
    #[arg(long)]
    year: Option<u16>,

    /// Puzzle day (1-25)
    #[arg(long)]
    day: Option<u8>,

    /// Save this session token. With no download option, the tool only saves it and exits.
    #[arg(long)]
    session: Option<String>,

    /// Overwrite inputs that already exist
    #[arg(short, long)]
    force: bool,

    /// Root directory for downloaded inputs
    #[arg(long, default_value = "input")]
    output: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let current_year = Utc::now().year() as u16;

    if let Some(year) = cli.year {
        if !(FIRST_YEAR..=current_year).contains(&year) {
            bail!("year must be between {FIRST_YEAR} and {current_year}");
        }
    }
    if let Some(day) = cli.day {
        if !(1..=LAST_DAY).contains(&day) {
            bail!("day must be between 1 and {LAST_DAY}");
        }
    }

    let wants_download = cli.all || cli.year.is_some() || cli.day.is_some();

    // Session-only mode: save the token and stop.
    if let Some(token) = &cli.session {
        let token = token.trim();
        if token.is_empty() {
            bail!("the session token must not be empty");
        }
        if !wants_download {
            let path = session_path()?;
            save_session(&path, token)?;
            println!("Session token saved to {}", path.display());
            return Ok(());
        }
    }

    if !wants_download {
        bail!(
            "nothing to do: pass -a, --year and --day, or --session <TOKEN> to update the saved session"
        );
    }

    let targets = build_plan(&cli, current_year)?;

    // Resolve the session: --session flag > AOC_SESSION env > saved file.
    let token = match &cli.session {
        Some(token) => {
            let token = token.trim().to_string();
            let path = session_path()?;
            save_session(&path, &token)?;
            token
        }
        None => load_session()?,
    };

    let client = make_client(&token)?;
    let mut downloaded = 0usize;
    let mut skipped = 0usize;

    for (year, day) in targets {
        let path = input_path(&cli.output, year, day);
        if path.exists() && !cli.force {
            println!(
                "skip  {} (already exists, use --force to overwrite)",
                path.display()
            );
            skipped += 1;
            continue;
        }

        let body = fetch_input(&client, year, day)?;
        write_file(&path, &body)?;
        println!("saved {}", path.display());
        downloaded += 1;
        thread::sleep(REQUEST_DELAY);
    }

    println!("done: {downloaded} downloaded, {skipped} skipped");
    Ok(())
}

/// Works out which puzzles to download from the flags.
fn build_plan(cli: &Cli, current_year: u16) -> Result<Vec<(u16, u8)>> {
    if cli.all {
        let years: Vec<u16> = match cli.year {
            Some(year) => vec![year],
            None => (FIRST_YEAR..=current_year).collect(),
        };

        let discovery = discovery_client()?;
        let mut targets = Vec::new();
        for year in years {
            let days = discover_days(&discovery, year)?;
            if days.is_empty() {
                println!("{year}: no available puzzles yet");
            }
            targets.extend(days.into_iter().map(|day| (year, day)));
            thread::sleep(REQUEST_DELAY);
        }
        return Ok(targets);
    }

    match (cli.year, cli.day) {
        (Some(year), Some(day)) => Ok(vec![(year, day)]),
        (Some(_), None) => bail!("--year alone needs -a to download all days, or add --day"),
        (None, Some(_)) => bail!("--day needs --year"),
        (None, None) => bail!("nothing to download"),
    }
}

/// Visits the year page and collects the days that have a link to them.
fn discover_days(client: &Client, year: u16) -> Result<Vec<u8>> {
    let url = format!("{BASE_URL}/{year}");
    let response = client
        .get(&url)
        .send()
        .with_context(|| format!("failed to request {url}"))?;

    if response.status() == StatusCode::NOT_FOUND {
        return Ok(Vec::new());
    }
    let html = response
        .error_for_status()
        .with_context(|| format!("unexpected response from {url}"))?
        .text()?;

    Ok(available_days(&html, year))
}

/// Pulls day numbers out of links like `/2023/day/7`.
fn available_days(html: &str, year: u16) -> Vec<u8> {
    let marker = format!("/{year}/day/");
    let mut days = BTreeSet::new();

    for (idx, _) in html.match_indices(&marker) {
        let rest = &html[idx + marker.len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(day) = digits.parse::<u8>() {
            if (1..=LAST_DAY).contains(&day) {
                days.insert(day);
            }
        }
    }

    days.into_iter().collect()
}

fn fetch_input(client: &Client, year: u16, day: u8) -> Result<String> {
    let url = format!("{BASE_URL}/{year}/day/{day}/input");
    let response = client
        .get(&url)
        .send()
        .with_context(|| format!("failed to request {url}"))?;

    let response = response
        .error_for_status()
        .with_context(|| format!("could not download {year} day {day}; is the session valid?"))?;

    Ok(response.text()?)
}

fn discovery_client() -> Result<Client> {
    Ok(Client::builder().user_agent(USER_AGENT).build()?)
}

fn make_client(token: &str) -> Result<Client> {
    let jar = Arc::new(Jar::default());
    let url = Url::parse(BASE_URL)?;
    jar.add_cookie_str(
        &format!("session={token}; Domain=adventofcode.com; Path=/"),
        &url,
    );

    Ok(Client::builder()
        .user_agent(USER_AGENT)
        .cookie_provider(jar)
        .build()?)
}

fn input_path(root: &Path, year: u16, day: u8) -> PathBuf {
    root.join(year.to_string()).join(format!("day{day:02}.txt"))
}

fn session_path() -> Result<PathBuf> {
    let config = dirs::config_dir().context("could not determine the config directory")?;
    Ok(config.join("aoc-fetch").join("session"))
}

/// Reads the session token from AOC_SESSION or the saved file.
fn load_session() -> Result<String> {
    if let Ok(token) = std::env::var("AOC_SESSION") {
        let token = token.trim().to_string();
        if !token.is_empty() {
            return Ok(token);
        }
    }

    let path = session_path()?;
    match fs::read_to_string(&path) {
        Ok(token) if !token.trim().is_empty() => Ok(token.trim().to_string()),
        _ => bail!("no saved session found; run once with --session <TOKEN>"),
    }
}

fn save_session(path: &Path, token: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("could not create {}", parent.display()))?;
    }
    write_private(path, token)
}

#[cfg(unix)]
fn write_private(path: &Path, contents: &str) -> Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("could not open {}", path.display()))?;
    file.write_all(contents.as_bytes())?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(not(unix))]
fn write_private(path: &Path, contents: &str) -> Result<()> {
    fs::write(path, contents).with_context(|| format!("could not write {}", path.display()))
}

fn write_file(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("could not create {}", parent.display()))?;
    }
    fs::write(path, contents).with_context(|| format!("could not write {}", path.display()))
}
