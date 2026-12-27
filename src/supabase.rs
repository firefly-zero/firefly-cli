use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize, de::IgnoredAny};
use std::path::Path;

const URL: &str = "https://juxfqootmvfxxuytlcdk.supabase.co";
const API_KEY: &str = "sb_publishable_JfH3ZXnc9BrUxgggurpqaw_kLIURtDa";
const REDIRECT: &str = "https://catalog.fireflyzero.com/cli-auth";

#[derive(Deserialize, Serialize)]
pub struct Session {
    pub access_token: String,
    pub token_type: String,
    /// A timestamp of when the token will expire. Returned when a login is confirmed.
    pub expires_at: u64,
    /// A one-time used refresh token that never expires.
    pub refresh_token: String,
}

impl Session {
    pub fn expired(&self) -> bool {
        #[expect(clippy::cast_possible_wrap)]
        let expires_at = chrono::DateTime::from_timestamp_secs(self.expires_at as i64);
        expires_at.unwrap() <= chrono::Utc::now()
    }
}

#[derive(Serialize)]
struct Req<'a> {
    email: &'a str,
    password: &'a str,
}

#[derive(Serialize)]
struct RefreshReq<'a> {
    refresh_token: &'a str,
}

/// Load auth session and refresh it if necessary.
pub fn load_fresh(vfs: &Path) -> Result<Session> {
    let mut session = load(vfs).context("load auth session")?;
    if session.expired() {
        session = refresh(&session).context("refresh expired session")?;
        dump(vfs, &session).context("store refreshed auth session")?;
    }
    Ok(session)
}

/// Save session in vfs.
pub fn dump(vfs: &Path, session: &Session) -> Result<()> {
    let path = vfs.join(".supabase-session");
    let file = std::fs::File::create(path)?;
    serde_json::to_writer(file, session)?;
    Ok(())
}

pub fn load(vfs: &Path) -> Result<Session> {
    let path = vfs.join(".supabase-session");
    let file = std::fs::File::open(path)?;
    let session: Session = serde_json::from_reader(file)?;
    Ok(session)
}

/// Authenticate existing user and get access token (expires in 1h).
pub fn sign_in(email: &str, password: &str) -> Result<Session> {
    let url = format!("{URL}/auth/v1/token?grant_type=password");
    let req = Req { email, password };
    let session = post(&url, req)?;
    Ok(session)
}

/// Send confirmation email for the new user.
pub fn sign_up(email: &str, password: &str) -> Result<()> {
    let url = format!("{URL}/auth/v1/signup?redirect_to={REDIRECT}");
    let req = Req { email, password };
    post::<_, IgnoredAny>(&url, req)?;
    Ok(())
}

/// Exchange refresh token from a session for a new session.
pub fn refresh(session: &Session) -> Result<Session> {
    let url = format!("{URL}/auth/v1/token?grant_type=refresh_token");
    let req = RefreshReq {
        refresh_token: &session.refresh_token,
    };
    let session = post(&url, req)?;
    Ok(session)
}

fn post<In, Out>(url: &str, req: In) -> Result<Out>
where
    In: serde::Serialize,
    Out: for<'a> serde::Deserialize<'a>,
{
    let resp = ureq::post(url)
        .config()
        .http_status_as_error(false)
        .build()
        .header("Content-Type", "application/json")
        .header("apikey", API_KEY)
        .send_json(req)
        .context("send request")?;
    if !resp.status().is_success() {
        let body = resp
            .into_body()
            .read_to_string()
            .context("parse response body")?;
        bail!(body)
    }
    let body = resp
        .into_body()
        .read_json()
        .context("parse response body")?;
    Ok(body)
}
