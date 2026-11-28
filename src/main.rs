use chrono::prelude::*;
use clap::Parser;
use owo_colors::OwoColorize;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
#[command(author, version, about, long_about = "bokuchan ga osietekureta")]
struct CLI {
    path: Option<PathBuf>,
    #[arg(short, long)]
    all: bool,
    #[arg(short, long)]
    long: bool,
    #[arg(short = 'H', long)]
    human: bool,
    #[arg(short, long)]
    reverse: bool,
}

fn main() {
    let cli = CLI::parse();

    let path = cli.path.unwrap_or_else(|| PathBuf::from("."));
    let mut entries = get_entries(&path, cli.all);
    entries.sort_by_cached_key(|entry| {
        entry
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    });

    if cli.reverse {
        entries.reverse();
    }

    for entry in entries {
        let metadata = fs::metadata(&entry).ok();
        let display_name = format_display_name(&entry, metadata.as_ref());

        if cli.long {
            if let Some(metadata) = metadata {
                let is_symlink = entry.is_symlink();
                let permissions =
                    format_permissions(metadata.permissions().mode(), entry.is_dir(), is_symlink);
                let links = metadata.nlink();
                let uid = metadata.uid();
                let gid = metadata.gid();
                let size = format_size(metadata.len(), cli.human);
                let modified = metadata
                    .modified()
                    .map(format_time)
                    .unwrap_or_else(|_| "??? ?? ??:??".to_string());

                println!(
                    "{permissions} {:>2} {:>5} {:>5} {:>8} {} {display_name}",
                    links.dimmed(),
                    uid.yellow(),
                    gid.yellow(),
                    size.green(),
                    modified.cyan(),
                );
            } else {
                println!("{}", display_name);
            }
        } else {
            println!("{}", display_name);
        }
    }
}

fn get_entries(path: &Path, show_all: bool) -> Vec<PathBuf> {
    let mut data = Vec::new();

    if let Ok(read_dir) = fs::read_dir(path) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();

            // Skip hidden files if show_all is false
            if !show_all && name_str.starts_with('.') {
                continue;
            }

            data.push(path);
        }
    }

    data
}

fn format_display_name(entry: &Path, metadata: Option<&fs::Metadata>) -> String {
    let name = entry.file_name().unwrap_or_default().to_string_lossy();

    if entry.is_symlink() {
        format!("{}", name.cyan().bold())
    } else if entry.is_dir() {
        format!("{}/", name.blue().bold())
    } else if let Some(meta) = metadata {
        if meta.permissions().mode() & 0o111 != 0 {
            format!("{}", name.green().bold())
        } else {
            name.to_string()
        }
    } else {
        name.to_string()
    }
}

fn format_permissions(mode: u32, is_dir: bool, is_symlink: bool) -> String {
    let file_type = if is_symlink {
        'l'.cyan().bold().to_string()
    } else if is_dir {
        'd'.blue().bold().to_string()
    } else {
        "-".dimmed().to_string()
    };

    let user_r = if mode & 0o400 != 0 {
        'r'.yellow().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let user_w = if mode & 0o200 != 0 {
        'w'.red().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let user_x = if mode & 0o100 != 0 {
        'x'.green().bold().to_string()
    } else {
        "-".dimmed().to_string()
    };

    let group_r = if mode & 0o040 != 0 {
        'r'.yellow().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let group_w = if mode & 0o020 != 0 {
        'w'.red().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let group_x = if mode & 0o010 != 0 {
        'x'.green().bold().to_string()
    } else {
        "-".dimmed().to_string()
    };

    let other_r = if mode & 0o004 != 0 {
        'r'.yellow().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let other_w = if mode & 0o002 != 0 {
        'w'.red().to_string()
    } else {
        "-".dimmed().to_string()
    };
    let other_x = if mode & 0o001 != 0 {
        'x'.green().bold().to_string()
    } else {
        "-".dimmed().to_string()
    };

    format!(
        "{file_type}{user_r}{user_w}{user_x}{group_r}{group_w}{group_x}{other_r}{other_w}{other_x}"
    )
}

fn format_time(time: std::time::SystemTime) -> String {
    let datetime: DateTime<Local> = DateTime::from(time);
    datetime.format("%b %e %H:%M").to_string()
}

fn format_size(bytes: u64, human: bool) -> String {
    if !human {
        return bytes.to_string();
    }

    let mut size = bytes as f64;

    const UNITS: [&str; 7] = ["B", "K", "M", "G", "T", "P", "E"];
    let mut unit_index = 0;

    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{:.0}{}", size, UNITS[unit_index])
    } else {
        format!("{:.1}{}", size, UNITS[unit_index])
    }
}
