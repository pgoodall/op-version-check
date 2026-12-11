//! A cli to grab the information about the latest version of 1Password Desktop
//! for Linux. This utility retrieves the rss feed from the official 1Password 
//! releases page, and parses the most recent entry.
//! ## Example
//! ```rust
//! op-version-check -s # print the version number only
//! op-version-check -f # print full information 
//! ```

use std::error::Error;
use chrono::{DateTime, Utc};
use rss::{Channel, Item};
// Consider this line when you implement better errors for the RSS feed
// use rss::Error as RssError;
use regex::Regex;
use clap::Parser;

async fn opd_feed() -> Result<Channel, Box<dyn Error>> {
    let content = reqwest::get("https://releases.1password.com/linux/stable/index.xml")
        .await?
        .bytes()
        .await?;
    let channel = Channel::read_from(&content[..])?;
    Ok(channel)
}

/// Parse an item's RFC 2822 `pub_date` into a UTC timestamp.
fn pub_date_utc(item: &Item) -> Option<DateTime<Utc>> {
    let date_str = item.pub_date.as_deref()?;
    match DateTime::parse_from_rfc2822(date_str) {
        Ok(dt) => Some(dt.with_timezone(&Utc)),
        Err(e) => {
            eprintln!("Couldn't parse {date_str:?}: {e}");
            None
        }
    }
}

fn print_short(latest: Option<(&Item, DateTime<Utc>)>) {
    let re = Regex::new(r"[0-9]+\.[0-9]+\.[0-9]*").unwrap();

    match latest {
        Some((item, _published)) => {
            let title = item.title.as_deref().unwrap_or("<untitled");
            let most_recent_version = re.captures(title).unwrap();
            println!("{}", &most_recent_version[0]);
        }
        None => println!("No past items with a valid pub_date"),
    }
}

fn print_full(latest: Option<(&Item, DateTime<Utc>)>, now: DateTime<Utc>) {
    let re = Regex::new(r"[0-9]+\.[0-9]+\.[0-9]*").unwrap();
    
    println!("1Password for Linux Desktop:");
    println!("----------------------------");

    match latest {
        Some((item, published)) => {
            let title = item.title.as_deref().unwrap_or("<untitled");
            let most_recent_version = re.captures(title).unwrap();
            println!("Latest release: v{}", &most_recent_version[0]);
            println!("Published:      {published}");
            println!("Age:            {} hours", (now - published).num_hours());
        }
        None => println!("No past items with a valid pub_date"),
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Opts {
    /// Print only the latest version number
    #[arg(short, long)]
    short: bool,

    /// Print full info about latest version
    #[arg(short, long)]
    full: bool,
}

#[tokio::main]
async fn main() {
    let options = Opts::parse();

    let feed_xml = match opd_feed().await {
        Ok(channel) => channel,
        Err(e) => {
            eprintln!("Failed to fetch release feed: {e}");
            std::process::exit(1);
        }
    };

    let now = Utc::now();

    // Pick the most recent item published at or before now.
    let latest = feed_xml
        .items
        .iter()
        .filter_map(|item| pub_date_utc(item).map(|dt| (item, dt)))
        .filter(|(_, dt)| *dt <= now)
        .max_by_key(|(_, dt)| *dt);

    if options.short {
        print_short(latest);
    } else {
        print_full(latest, now);
    }

}
