use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub type AuthorReq = Req<DataReq<AuthorAttrs>>;
pub type AuthorResp = Resp<DataResp<AuthorAttrs>>;
pub type AppReq = Req<DataReq<AppReqAttrs>>;

#[derive(Deserialize)]
pub struct Resp<A> {
    pub data: A,
}

#[derive(Deserialize)]
pub struct DataResp<A> {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub attributes: A,
}

#[derive(Serialize)]
pub struct Req<A> {
    pub data: A,
}

#[derive(Serialize)]
pub struct DataReq<A> {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: &'static str,
    pub attributes: A,
}

#[derive(Serialize, Deserialize, Default)]
pub struct AuthorAttrs {
    pub name: String,
    pub short: String,
    pub details: Option<String>,
    pub pronouns: Option<String>,
    pub links: HashMap<String, String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct AppReqAttrs {
    pub name: String,
    pub short: String,
    pub details: String,
    pub categories: Vec<String>,
    pub players: u8,
    pub visibility: String,
    pub download: Option<String>,
    pub icon: Option<String>,
    pub links: HashMap<String, String>,
}

pub fn with_headers<B>(req: ureq::RequestBuilder<B>, token: &str) -> ureq::RequestBuilder<B> {
    req.header("Accept", "application/vnd.api+json")
        .header("Content-Type", "application/vnd.api+json")
        .header("X-Api-Version", "2026-12-26")
        .header("Authorization", format!("Bearer {token}"))
}
