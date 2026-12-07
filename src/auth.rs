use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{http::{HeaderMap,HeaderValue,header}, response::{IntoResponse,Response,Redirect}};
use rand::{rngs::OsRng,RngCore};
use serde::Serialize;
use sha2::{Digest,Sha256};
use sqlx::PgPool;

pub fn valid_password(password: &str) -> bool { password.chars().count()>=10 && password.len()<=1024 }
pub fn random_token() -> String { let mut bytes=[0u8;32]; OsRng.fill_bytes(&mut bytes); hex::encode(bytes) }
pub fn digest(token: &str) -> String { hex::encode(Sha256::digest(token.as_bytes())) }
pub async fn hash_password(password:String)->Result<String,String>{
    tokio::task::spawn_blocking(move || {
        let salt=SaltString::generate(&mut OsRng);
        Argon2::default().hash_password(password.as_bytes(),&salt).map(|h|h.to_string()).map_err(|e|e.to_string())
    }).await.map_err(|e|e.to_string())?
}
pub async fn verify(password:String,hash:String)->bool{
    tokio::task::spawn_blocking(move || PasswordHash::new(&hash).map(|parsed|Argon2::default().verify_password(password.as_bytes(),&parsed).is_ok()).unwrap_or(false)).await.unwrap_or(false)
}
pub fn cookie(headers:&HeaderMap,name:&str)->Option<String>{
    for value in headers.get_all(header::COOKIE) {
        if let Ok(value)=value.to_str() {
            for part in value.split(';') {
                if let Some((key,value))=part.trim().split_once('=') {
                    if key==name && value.len()==64 && value.bytes().all(|b|b.is_ascii_hexdigit()) { return Some(value.to_owned()); }
                }
            }
        }
    }
    None
}
pub fn secure_cookie()->bool { std::env::var("OTHERLIST_SECURE_COOKIES").as_deref()==Ok("1") }
pub fn set_cookie(response:&mut Response,name:&str,value:&str,age:u64){
    let secure=if secure_cookie(){"; Secure"}else{""};
    let value=format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict; Max-Age={age}{secure}");
    if let Ok(value)=HeaderValue::from_str(&value) { response.headers_mut().append(header::SET_COOKIE,value); }
}
pub fn redirect_session(token:&str,change:bool)->Response{
    let mut response=Redirect::to(if change{"/account/password"}else{"/admin"}).into_response();
    set_cookie(&mut response,"otherlist_session",token,604800);
    set_cookie(&mut response,"otherlist_login","",0);
    response
}
#[derive(Clone,Serialize,sqlx::FromRow)]
pub struct Session {
    pub id:i64,pub username:String,pub is_admin:bool,pub must_change_password:bool,pub csrf:String,
}
pub async fn session(pool:&PgPool,headers:&HeaderMap)->Result<Option<Session>,sqlx::Error>{
    let Some(token)=cookie(headers,"otherlist_session") else{return Ok(None)};
    sqlx::query_as("SELECT u.id,u.username,u.is_admin,u.must_change_password,s.csrf FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=$1 AND s.expires_at>now()")
        .bind(digest(&token)).fetch_optional(pool).await
}
pub async fn new_session(pool:&PgPool,user:i64)->Result<String,sqlx::Error>{
    let token=random_token();
    sqlx::query("DELETE FROM sessions WHERE expires_at<=now()").execute(pool).await?;
    sqlx::query("INSERT INTO sessions(token_hash,user_id,csrf,expires_at) VALUES($1,$2,$3,now()+interval '7 days')")
        .bind(digest(&token)).bind(user).bind(random_token()).execute(pool).await?;
    Ok(token)
}
pub async fn allow_login(pool:&PgPool,peer:&str)->Result<bool,sqlx::Error>{
    sqlx::query("DELETE FROM login_attempts WHERE window_until<=now()").execute(pool).await?;
    let attempts=sqlx::query_scalar::<_,i32>("INSERT INTO login_attempts(peer,attempts,window_until) VALUES($1,1,now()+interval '10 minutes') ON CONFLICT(peer) DO UPDATE SET attempts=CASE WHEN login_attempts.window_until<=now() THEN 1 ELSE least(login_attempts.attempts+1,1000) END,window_until=CASE WHEN login_attempts.window_until<=now() THEN now()+interval '10 minutes' ELSE login_attempts.window_until END RETURNING attempts").bind(peer).fetch_one(pool).await?;
    Ok(attempts<=12)
}
