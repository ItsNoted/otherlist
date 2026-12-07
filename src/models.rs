use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct Entry {
    #[serde(skip)]
    pub collection_id: i64,
    pub name: String,
    pub url: String,
    pub notes: String,
}

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct Row {
    pub id: i64,
    pub slug: String,
    pub kind: String,
    pub title: String,
    pub description: String,
    pub body: String,
    pub cover_key: String,
    pub published: bool,
    pub author: String,
    pub date: String,
}

#[derive(Serialize)]
pub struct Collection {
    #[serde(flatten)]
    pub row: Row,
    pub entries: Vec<Entry>,
    pub preview: Vec<Entry>,
    pub count: usize,
    pub more: usize,
    pub bookmarked: bool,
    pub bookmark_count: i64,
}
const SELECT: &str = "SELECT c.id,c.slug,c.kind,c.title,c.description,c.body,c.cover_key,c.published,u.username AS author,to_char(coalesce(c.published_at,c.created_at),'Mon DD, YYYY') AS date FROM collections c JOIN users u ON u.id=c.owner_id";

pub async fn list(pool: &PgPool, public: bool, user: Option<i64>) -> Result<Vec<Collection>, sqlx::Error> {
    let query = format!("{SELECT} {} ORDER BY c.published_at DESC NULLS LAST,c.id DESC", if public {"WHERE c.published"} else {""});
    let rows = sqlx::query_as::<_,Row>(&query).fetch_all(pool).await?;
    assemble(pool, rows, user).await
}
pub async fn by_slug(pool: &PgPool, slug: &str, user: Option<i64>) -> Result<Option<Collection>, sqlx::Error> {
    let query = format!("{SELECT} WHERE c.slug=$1 AND c.published");
    let rows = sqlx::query_as::<_,Row>(&query).bind(slug).fetch_all(pool).await?;
    Ok(assemble(pool,rows,user).await?.pop())
}
pub async fn by_id(pool: &PgPool, id: i64) -> Result<Option<Collection>, sqlx::Error> {
    let query = format!("{SELECT} WHERE c.id=$1");
    let rows = sqlx::query_as::<_,Row>(&query).bind(id).fetch_all(pool).await?;
    Ok(assemble(pool,rows,None).await?.pop())
}
async fn assemble(pool: &PgPool, rows: Vec<Row>, user: Option<i64>) -> Result<Vec<Collection>, sqlx::Error> {
    let ids: Vec<i64> = rows.iter().map(|r|r.id).collect();
    let entries = sqlx::query_as::<_,Entry>("SELECT collection_id,name,url,notes FROM entries WHERE collection_id=ANY($1) ORDER BY collection_id,position").bind(&ids).fetch_all(pool).await?;
    let counts = sqlx::query_as::<_,(i64,i64,bool)>("SELECT collection_id,count(*),coalesce(bool_or(user_id=$2),false) FROM bookmarks WHERE collection_id=ANY($1) GROUP BY collection_id").bind(&ids).bind(user).fetch_all(pool).await?;
    let mut grouped: std::collections::HashMap<i64,Vec<Entry>> = std::collections::HashMap::new();
    for entry in entries { grouped.entry(entry.collection_id).or_default().push(entry); }
    let bookmarks: std::collections::HashMap<i64,(i64,bool)> = counts.into_iter().map(|(id,count,marked)|(id,(count,marked))).collect();
    Ok(rows.into_iter().map(|row| {
        let entries = grouped.remove(&row.id).unwrap_or_default();
        let (bookmark_count,bookmarked) = bookmarks.get(&row.id).copied().unwrap_or_default();
        Collection { preview: entries.iter().take(4).cloned().collect(), count: entries.len(), more: entries.len().saturating_sub(4), row, entries, bookmarked, bookmark_count }
    }).collect())
}
pub fn cover_allowed(key: &str) -> bool { key == "placeholder" || crate::examples::COLLECTIONS.iter().any(|c|c.slug==key) }

#[derive(Deserialize, Serialize)]
pub struct EditForm {
    pub id: i64, pub csrf: String, pub slug: String, pub kind: String, pub title: String,
    pub description: String, pub body: String, pub cover_key: String, pub entries: String, pub status: String,
}
pub fn validate(form: &EditForm) -> Result<Vec<(String,String,String)>, &'static str> {
    if !(form.kind == "Standard" || form.kind == "Alternatives") { return Err("Choose Standard or Alternatives."); }
    if form.title.trim().is_empty() || form.title.chars().count()>180 || form.description.chars().count()>500 || form.body.len()>200_000 { return Err("Check title, description and article length."); }
    if form.slug.len()>100 || form.slug.is_empty() || !form.slug.split('-').all(|s|!s.is_empty() && s.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit())) { return Err("Use a slug containing lowercase letters, numbers and single hyphens."); }
    if !cover_allowed(&form.cover_key) || !matches!(form.status.as_str(),"draft"|"published") || form.id<0 { return Err("Invalid collection settings."); }
    let mut entries=Vec::new();
    for line in form.entries.lines().filter(|line|!line.trim().is_empty()) {
        let mut fields=line.splitn(3,'|').map(str::trim);
        let name=fields.next().unwrap_or_default();
        let link=fields.next().unwrap_or_default();
        let notes=fields.next().unwrap_or_default();
        if name.is_empty() || name.chars().count()>240 || link.len()>2048 || notes.len()>2000 || entries.len()>=250 { return Err("Entries must have a name; maximum 250 entries."); }
        if !link.is_empty() {
            let parsed=url::Url::parse(link).map_err(|_|"Use a valid HTTP or HTTPS URL.")?;
            if !matches!(parsed.scheme(),"http"|"https") || parsed.host().is_none() || !parsed.username().is_empty() || parsed.password().is_some() { return Err("Use a valid HTTP or HTTPS URL without credentials."); }
        }
        entries.push((name.to_owned(),link.to_owned(),notes.to_owned()));
    }
    if form.status=="published" && entries.is_empty() { return Err("Add at least one entry before publishing."); }
    Ok(entries)
}
