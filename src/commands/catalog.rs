use crate::args::{CatalogAuthArgs, CatalogListArgs, CatalogPushArgs, CatalogShowArgs};
use crate::config::Config;
use crate::repl_helper::MaskingHighlighter;
use crate::supabase;
use anyhow::{Context, Result, bail};
use crossterm::style::Stylize;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

const BASE_URL: &str = "https://catalog.fireflyzero.com/";
const LIST_URL: &str = "https://catalog.fireflyzero.com/apps.json";
const API_URL: &str = "http://127.0.0.1:17076";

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
    let mut rl = rustyline::Editor::new()?;
    let email = match &args.email {
        Some(email) => email.clone(),
        None => rl.readline("email: ")?,
    };
    let password = if let Some(password) = &args.password {
        password.clone()
    } else {
        rl.set_helper(Some(MaskingHighlighter::default()));
        rl.readline("password: ")?
    };

    if sign_up {
        supabase::sign_up(&email, &password)?;
        _ = rl.readline("Follow instructions in email and then press Enter: ")?;
    }
    let session = supabase::sign_in(&email, &password)?;
    supabase::dump(vfs, &session)?;
    Ok(())
}

#[derive(Serialize, Debug)]
struct PushReq {
    id: String,
    #[serde(rename = "type")]
    type_: &'static str,
    attributes: PushReqAttrs,
}

#[derive(Serialize, Debug)]
struct PushReqAttrs {
    name: String,
    short: String,
    details: String,
    categories: Vec<String>,
    players: u8,
    visibility: String,
    download: Option<String>,
    icon: Option<String>,
    links: HashMap<String, String>,
}

pub fn cmd_catalog_push(vfs: &Path, args: &CatalogPushArgs) -> Result<()> {
    let config = Config::load(vfs.to_owned(), &args.root)?;
    let Some(c) = config.catalog else {
        bail!("the [catalog] section must be filled in firefly.toml");
    };

    let players_mask = if let Some(players) = c.players {
        let mut players_mask = 0;
        for p in players {
            players_mask |= 1 << p;
        }
        players_mask
    } else {
        1
    };
    let req = PushReq {
        id: config.app_id,
        type_: "app",
        attributes: PushReqAttrs {
            name: config.app_name,
            short: c.short,
            details: c.details,
            categories: c.categories,
            players: players_mask,
            visibility: c.visibility.unwrap_or_else(|| "public".to_owned()),
            download: c.download,
            icon: c.icon,
            links: c.links.unwrap_or_else(HashMap::new),
        },
    };

    let mut session = supabase::load(vfs)?;
    if session.expired() {
        session = supabase::refresh(&session)?;
        supabase::dump(vfs, &session)?;
    }

    let url = format!("{API_URL}/author/app");
    let resp = ureq::put(url)
        .config()
        .http_status_as_error(false)
        .build()
        .header("Accept", "application/vnd.api+json")
        .header("Content-Type", "application/vnd.api+json")
        .header("X-Api-Version", "2026-12-26")
        .header("Authorization", format!("Bearer {}", session.access_token))
        .send_json(req)
        .context("send request")?;
    if !resp.status().is_success() {
        let body = resp
            .into_body()
            .read_to_string()
            .context("parse response body")?;
        bail!(body)
    }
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
