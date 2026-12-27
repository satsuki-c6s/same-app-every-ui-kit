//! 前の回の shared/logic.ts を Rust に書き写した物。画面の事は書かない。
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repo {
    pub full_name: String,
    pub description: String,
    pub language: String,
    pub stars: u32,
}

#[derive(Deserialize)]
struct RepoData {
    items: Vec<Repo>,
}

pub fn load() -> Vec<Repo> {
    let data: RepoData = serde_json::from_str(include_str!("data.json")).expect("data.json");
    data.items
}

pub fn languages_of(items: &[Repo]) -> Vec<String> {
    let mut names: Vec<String> = items.iter().map(|r| r.language.clone()).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

pub fn filter_repos(items: &[Repo], query: &str, language: Option<&str>) -> Vec<Repo> {
    let needle = query.trim().to_lowercase();
    let hit = |r: &Repo| r.full_name.to_lowercase().contains(&needle) || r.description.to_lowercase().contains(&needle);
    items.iter().filter(|r| language.is_none_or(|l| r.language == l)).filter(|r| needle.is_empty() || hit(r)).cloned().collect()
}

pub fn sort_repos(mut items: Vec<Repo>, key: &str, desc: bool) -> Vec<Repo> {
    items.sort_by(|a, b| {
        let o = match key {
            "stars" => a.stars.cmp(&b.stars),
            "language" => a.language.to_lowercase().cmp(&b.language.to_lowercase()),
            _ => a.full_name.to_lowercase().cmp(&b.full_name.to_lowercase()),
        };
        if desc { o.reverse() } else { o }
    });
    items
}

#[derive(Clone, Default)]
pub struct Errors {
    pub name: Option<&'static str>,
    pub language: Option<&'static str>,
    pub url: Option<&'static str>,
    pub date: Option<&'static str>,
}

impl Errors {
    pub fn any(&self) -> bool {
        self.name.is_some() || self.language.is_some() || self.url.is_some() || self.date.is_some()
    }
}

fn is_full_name(v: &str) -> bool {
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    v.split_once('/').is_some_and(|(owner, repo)| ok(owner) && ok(repo))
}

fn is_http_url(v: &str) -> bool {
    let rest = v.strip_prefix("https://").or_else(|| v.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/') && !r.contains(char::is_whitespace))
}

pub fn validate(name: &str, language: bool, url: &str, date: bool) -> Errors {
    const REQUIRED: &str = "入力してください";
    let check = |v: &str, ok: fn(&str) -> bool, msg| match v.trim() {
        "" => Some(REQUIRED),
        t if ok(t) => None,
        _ => Some(msg),
    };
    Errors {
        name: check(name, is_full_name, "owner/repo の形式で入力してください"),
        language: (!language).then_some(REQUIRED),
        url: check(url, is_http_url, "URL の形式が正しくありません"),
        date: (!date).then_some("登録日を選んでください"),
    }
}

pub fn format_stars(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push(','); }
        out.push(c);
    }
    out
}
