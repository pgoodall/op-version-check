use std::error::Error;
use chrono::{DateTime, Utc};
use rss::{Channel, Item};
use regex::Regex;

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

#[tokio::main]
async fn main() {
    let feed_xml = opd_feed()
        .await
        .unwrap();

    let now = Utc::now();

    // Pick the most recent item published at or before now.
    let latest = feed_xml
        .items
        .iter()
        .filter_map(|item| pub_date_utc(item).map(|dt| (item, dt)))
        .filter(|(_, dt)| *dt <= now)
        .max_by_key(|(_, dt)| *dt);

    let re = Regex::new(r"[0-9]+\.[0-9]+\.[0-9]*").unwrap();

    match latest {
        Some((item, _published)) => {
            let title = item.title.as_deref().unwrap_or("<untitled");
            let most_recent_version = re.captures(title).unwrap();
            println!("{}", &most_recent_version[0]);
            // println!("Published:      {published}");
            // println!("Age:            {} hours", (now - published).num_hours());
        }
        None => println!("No past items with a valid pub_date"),
    }
}
