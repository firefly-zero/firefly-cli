use crate::{
    args::{CatalogAuthArgs, CatalogListArgs, CatalogShowArgs},
    supabase,
};
use anyhow::{Context, Result};
use crossterm::style::Stylize;
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

const BASE_URL: &str = "https://catalog.fireflyzero.com/";
const LIST_URL: &str = "https://catalog.fireflyzero.com/apps.json";

#[derive(Deserialize)]
pub struct ShortApp {
    pub id: String,
    name: String,
    author: String,
    short: String,
    added: String,
}

#[derive(Deserialize)]
pub struct App {
    name: String,
    author: Author,
    short: String,
    added: String,
    pub download: String,
    desc: String,
    links: Option<HashMap<String, String>>,
    categories: Vec<String>,
}

#[derive(Deserialize)]
pub struct Author {
    name: String,
    pronouns: Option<String>,
    links: HashMap<String, String>,
    short: String,
    about: Option<String>,
    pub apps: Option<Vec<ShortApp>>,
}

/// Create a new account.
pub fn cmd_catalog_sign_up(vfs: &Path, args: &CatalogAuthArgs) -> Result<()> {
    catalog_auth(vfs, args, true)?;
    println!("✅ account is created, session will be active for 1 hour.");
    Ok(())
}

/// Log in into an existing account.
pub fn cmd_catalog_sign_in(vfs: &Path, args: &CatalogAuthArgs) -> Result<()> {
    catalog_auth(vfs, args, false)?;
    println!("✅ logged in, session will be active for 1 hour.");
    Ok(())
}

fn catalog_auth(vfs: &Path, args: &CatalogAuthArgs, sign_up: bool) -> Result<()> {
    let mut rl = rustyline::DefaultEditor::new()?;
    let email = match &args.email {
        Some(email) => email.clone(),
        None => rl.readline("email: ")?,
    };
    let password = match &args.password {
        Some(password) => password.clone(),
        None => rl.readline("password: ")?,
    };

    if sign_up {
        supabase::sign_up(&email, &password)?;
        _ = rl.readline("Follow instructions in email and then press Enter: ")?;
    }
    let session = supabase::sign_in(&email, &password)?;
    supabase::dump(vfs, &session)?;
    Ok(())
}

pub fn cmd_catalog_list(_args: &CatalogListArgs) -> Result<()> {
    let resp = ureq::get(LIST_URL).call().context("send request")?;
    let apps: Vec<ShortApp> = resp.into_body().read_json().context("parse JSON")?;
    let id_width = apps.iter().map(|app| app.id.len()).max().unwrap();
    for app in apps {
        println!(
            "{} | {:5$} | {} by {}: {}",
            app.added,
            app.id,
            app.name.blue(),
            app.author.cyan(),
            app.short,
            id_width,
        );
    }
    Ok(())
}

pub fn cmd_catalog_show(args: &CatalogShowArgs) -> Result<()> {
    if args.id.contains('.') {
        show_app(args)
    } else {
        show_author(args)
    }
}

pub fn show_app(args: &CatalogShowArgs) -> Result<()> {
    let url = format!("{BASE_URL}{}.json", args.id);
    let resp = ureq::get(&url).call().context("send request")?;
    let app: App = resp.into_body().read_json().context("parse JSON")?;
    println!("{} {}", col("title"), app.name);
    println!("{} {}", col("author"), app.author.name);
    println!("{} {}", col("added"), app.added);
    println!("{} {}", col("short"), app.short);
    println!("{}", col("categories"));
    for category in app.categories {
        println!("  {category}");
    }
    if let Some(links) = app.links {
        println!("{}", col("links"));
        for (name, url) in links {
            println!("  {}: {}", name.cyan(), url);
        }
    }
    println!("{} {}", col("download"), app.download);
    println!("{}\n{}", col("description"), app.desc);
    Ok(())
}

pub fn show_author(args: &CatalogShowArgs) -> Result<()> {
    let url = format!("{BASE_URL}@{}.json", args.id);
    let resp = ureq::get(&url).call().context("send request")?;
    let aut: Author = resp.into_body().read_json().context("parse JSON")?;
    println!("{} {}", col("name"), aut.name);
    if let Some(pronouns) = aut.pronouns {
        println!("{} {}", col("pronouns"), pronouns);
    }
    println!("{} {}", col("short"), aut.short);
    if !aut.links.is_empty() {
        println!("{}", col("links"));
        for (name, url) in aut.links {
            println!("  {}: {}", name.cyan(), url);
        }
    }
    if let Some(about) = aut.about {
        println!("{}\n{}", col("about"), about);
    }
    Ok(())
}

fn col(name: &str) -> String {
    format!("{name:11}").blue().to_string()
}
