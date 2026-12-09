use chrono::{Datelike, Local};
use clap::Parser;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

const TEMPLATE_PATH: &str = "templates/day_template.rs";
const SRC_DIR: &str = "src";
const LIB_PATH: &str = "src/lib.rs";

/// Scaffold a new Advent of Code solution day.
#[derive(Parser)]
struct Cli {
    /// Advent of Code year, e.g. 2026
    year: u32,
    /// Advent of Code day, 1-25
    #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
    day: u32,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let year = cli.year;
    let day = cli.day;
    let day_padded = format!("{day:02}");
    let current_year = Local::now().year();

    let year_dir = PathBuf::from(SRC_DIR).join(format!("aoc_{year}"));
    let day_file = year_dir.join(format!("day_{day_padded}.rs"));
    if day_file.exists() {
        return Err(format!(
            "{} already exists, refusing to overwrite",
            day_file.display()
        )
        .into());
    }

    let template = fs::read_to_string(TEMPLATE_PATH)?;
    let content = template
        .replace("%current_year%", &current_year.to_string())
        .replace("%aoc_year%", &year.to_string())
        .replace("%aoc_day_zeropadded%", &day_padded)
        .replace("%aoc_day%", &day.to_string());

    fs::create_dir_all(&year_dir)?;
    fs::write(&day_file, content)?;
    println!("Wrote {}", day_file.display());

    update_year_mod(
        &year_dir.join("mod.rs"),
        &format!("pub mod day_{day_padded};"),
    )?;
    update_lib(Path::new(LIB_PATH), year, day)?;
    println!("Updated {}/mod.rs and {LIB_PATH}", year_dir.display());
    Ok(())
}

/// Appends `pub mod day_XX;` to the year's mod.rs if it isn't there yet.
fn update_year_mod(path: &Path, line: &str) -> Result<(), Box<dyn Error>> {
    let mut content = fs::read_to_string(path).unwrap_or_default();
    if content.lines().any(|l| l.trim() == line) {
        return Ok(());
    }
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(line);
    content.push('\n');
    fs::write(path, content)?;
    Ok(())
}

/// Adds the day to the YEARS index in lib.rs, creating the year block if needed.
fn update_lib(path: &Path, year: u32, day: u32) -> Result<(), Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut lines: Vec<String> = text.lines().map(String::from).collect();

    // 1. Make sure the year module is declared (`pub mod aoc_YYYY;`).
    let mod_decl = format!("pub mod aoc_{year};");
    if !lines.iter().any(|l| l.trim() == mod_decl) {
        let at = match lines
            .iter()
            .rposition(|l| l.trim_start().starts_with("pub mod aoc_"))
        {
            Some(i) => i + 1,
            None => lines
                .iter()
                .position(|l| l.contains("pub const YEARS"))
                .ok_or("could not find a place to declare the year module")?,
        };
        lines.insert(at, mod_decl);
    }

    // 2. Locate the YEARS array.
    let years_start = lines
        .iter()
        .position(|l| l.contains("pub const YEARS"))
        .ok_or("could not find `pub const YEARS` in lib.rs")?;
    let years_end = years_start
        + lines[years_start..]
            .iter()
            .position(|l| l.trim() == "];")
            .ok_or("could not find the end of `YEARS`")?;

    let entry = format!("aoc_{year}::day_{day:02}::print_solution,");
    let year_line = format!("year: {year},");

    if let Some(yi) = (years_start..years_end).find(|&i| lines[i].trim() == year_line) {
        // 3a. Year exists: rewrite its `days` list so it contains the new entry.
        let days_start = (yi..years_end)
            .find(|&i| lines[i].trim().starts_with("days: &["))
            .ok_or("no `days` list found for this year")?;
        let days_end = if lines[days_start].trim_end().ends_with("],") {
            // Single-line form: `days: &[a, b],`
            days_start
        } else {
            // Multi-line form: closes with a standalone `],` line
            (days_start..years_end)
                .find(|&i| lines[i].trim() == "],")
                .ok_or("could not find the end of the `days` list")?
        };
        rewrite_days_list(&mut lines, days_start, days_end, &entry);
    } else {
        // 3b. Year is new: add a whole `Year { ... }` block in numeric order.
        let mut block_at = years_end;
        for i in years_start..years_end {
            let parsed = lines[i]
                .trim()
                .strip_prefix("year: ")
                .and_then(|s| s.trim_end_matches(',').parse::<u32>().ok());
            if let Some(n) = parsed {
                if n > year {
                    block_at = (years_start..i)
                        .rev()
                        .find(|&j| lines[j].trim() == "Year {")
                        .unwrap_or(i);
                    break;
                }
            }
        }

        let block = [
            "    Year {".to_string(),
            format!("        year: {year},"),
            "        days: &[".to_string(),
            format!("            {entry}"),
            "        ],".to_string(),
            "    },".to_string(),
        ];
        for (offset, line) in block.into_iter().enumerate() {
            lines.insert(block_at + offset, line);
        }
    }

    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(path, out)?;
    Ok(())
}

/// Rewrites the `days` list spanning lines[start..=end] so it contains `entry`.
/// Handles both the single-line and multi-line layouts, and always writes the
/// list back with one entry per line, sorted. Re-running is idempotent.
fn rewrite_days_list(lines: &mut Vec<String>, start: usize, end: usize, entry: &str) {
    let entry = entry.trim_end_matches(',');

    let first = lines[start].clone();
    let indent = " ".repeat(first.len() - first.trim_start().len());

    // Join the span into one string, then strip the `days: &[` ... `],` wrapper.
    let joined = lines[start..=end].join(" ");
    let body = joined
        .trim()
        .strip_prefix("days: &[")
        .and_then(|s| s.trim_end().strip_suffix("],"))
        .unwrap_or("");

    let mut entries: Vec<String> = body
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    if !entries.iter().any(|e| e.as_str() == entry) {
        entries.push(entry.to_string());
    }
    entries.sort();
    entries.dedup();

    let mut new_lines = vec![format!("{indent}days: &[")];
    new_lines.extend(entries.iter().map(|e| format!("{indent}    {e},")));
    new_lines.push(format!("{indent}],"));

    lines.drain(start..=end);
    for (offset, line) in new_lines.into_iter().enumerate() {
        lines.insert(start + offset, line);
    }
}
