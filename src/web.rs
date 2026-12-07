use crate::{auth, models};
use axum::{
    extract::{ConnectInfo, DefaultBodyLimit, Form, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use minijinja::{context, AutoEscape, Environment, Value};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::net::SocketAddr;

type ResultResponse = Result<Response, Error>;

#[derive(Debug)]
enum Error {
    Database(sqlx::Error), Template(minijinja::Error), Status(StatusCode, &'static str), Redirect(&'static str), Internal,
}
impl From<sqlx::Error> for Error { fn from(e:sqlx::Error)->Self { Self::Database(e) } }
impl From<minijinja::Error> for Error { fn from(e:minijinja::Error)->Self { Self::Template(e) } }
impl IntoResponse for Error {
    fn into_response(self)->Response {
        match self {
            Self::Status(code,message)=>(code,message).into_response(),
            Self::Redirect(path)=>Redirect::to(path).into_response(),
            Self::Database(e)=>{tracing::error!(error=%e,"Database operation failed");(StatusCode::INTERNAL_SERVER_ERROR,"Internal error").into_response()},
            Self::Template(e)=>{tracing::error!(error=%e,"Template rendering failed");(StatusCode::INTERNAL_SERVER_ERROR,"Internal error").into_response()},
            Self::Internal=>(StatusCode::INTERNAL_SERVER_ERROR,"Internal error").into_response(),
        }
    }
}
fn page(name:&str, values:Value, status:StatusCode)->ResultResponse {
    let root=std::env::var_os("OTHERLIST_TEMPLATE_DIR").map(std::path::PathBuf::from).unwrap_or_else(||"templates".into());
    let mut env=Environment::new();
    env.set_loader(minijinja::path_loader(root));
    env.set_auto_escape_callback(|_|AutoEscape::Html);
    let html=env.get_template(name)?.render(values)?;
    Ok((status,[
        (header::CACHE_CONTROL,"no-store"),
        (header::CONTENT_SECURITY_POLICY,"default-src 'self'; img-src 'self'; script-src 'self'; style-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"),
        (header::X_CONTENT_TYPE_OPTIONS,"nosniff"),
        (header::REFERRER_POLICY,"no-referrer"),
    ],Html(html)).into_response())
}
const VERSION:&str=env!("CARGO_PKG_VERSION");
fn missing()->Error { Error::Status(StatusCode::NOT_FOUND,"Collection not found") }
fn forbidden()->Error { Error::Status(StatusCode::FORBIDDEN,"Forbidden") }
fn csrf(session:&auth::Session, value:&str)->Result<(),Error>{if session.csrf==value {Ok(())}else{Err(forbidden())}}
async fn signed(pool:&PgPool,headers:&HeaderMap)->Result<auth::Session,Error>{
    auth::session(pool,headers).await?.ok_or(Error::Redirect("/login"))
}
async fn admin(pool:&PgPool,headers:&HeaderMap)->Result<auth::Session,Error>{
    let session=signed(pool,headers).await?;
    if session.must_change_password{return Err(Error::Redirect("/account/password"))}
    if !session.is_admin{return Err(forbidden())}
    Ok(session)
}
pub fn router(pool:PgPool)->Router {
    Router::new()
        .route("/",get(home))
        .route("/collections/{slug}",get(detail))
        .route("/covers/{slug}",get(cover))
        .route("/assets/app.css",get(css))
        .route("/assets/theme.js",get(theme))
        .route("/assets/collections.js",get(collections_js))
        .route("/healthz",get(health))
        .route("/login",get(login_page).post(login))
        .route("/logout",post(logout))
        .route("/account/password",get(password_page).post(password_change))
        .route("/admin",get(admin_page))
        .route("/admin/collections/new",get(new_collection))
        .route("/admin/collections/{id}",get(edit_collection))
        .route("/admin/collections/save",post(save_collection))
        .route("/admin/collections/{id}/delete",post(delete_collection))
        .route("/bookmarks/{slug}",post(bookmark))
        .layer(DefaultBodyLimit::max(1_000_000))
        .with_state(pool)
}
async fn home(State(pool):State<PgPool>,headers:HeaderMap)->ResultResponse{
    let session=auth::session(&pool,&headers).await?;
    let user=session.as_ref().filter(|s|!s.must_change_password).map(|s|s.id);
    let collections=models::list(&pool,true,user).await?;
    page("index.html",context!{version=>VERSION,session=>session,collections=>collections},StatusCode::OK)
}
async fn detail(State(pool):State<PgPool>,headers:HeaderMap,Path(slug):Path<String>)->ResultResponse{
    let session=auth::session(&pool,&headers).await?;
    let user=session.as_ref().filter(|s|!s.must_change_password).map(|s|s.id);
    let collection=models::by_slug(&pool,&slug,user).await?.ok_or_else(missing)?;
    page("collection.html",context!{version=>VERSION,session=>session,collection=>collection},StatusCode::OK)
}
async fn health(State(pool):State<PgPool>)->Response{
    match sqlx::query_scalar::<_,i32>("SELECT 1").fetch_one(&pool).await {
        Ok(1)=>(StatusCode::OK,"ok").into_response(),
        _=>(StatusCode::SERVICE_UNAVAILABLE,"unavailable").into_response(),
    }
}
async fn cover(Path(key):Path<String>)->Response{
    if !models::cover_allowed(&key){return StatusCode::NOT_FOUND.into_response()}
    static_asset(format!("covers/{key}.svg"),"image/svg+xml").await
}
async fn css()->Response{static_asset("app.css".into(),"text/css; charset=utf-8").await}
async fn theme()->Response{static_asset("theme.js".into(),"text/javascript; charset=utf-8").await}
async fn collections_js()->Response{static_asset("collections.js".into(),"text/javascript; charset=utf-8").await}
async fn static_asset(relative:String,content_type:&'static str)->Response{
    let root=std::env::var_os("OTHERLIST_ASSET_DIR").map(std::path::PathBuf::from).unwrap_or_else(||"assets".into());
    match tokio::task::spawn_blocking(move||std::fs::read(root.join(relative))).await {
        Ok(Ok(bytes))=> ([(header::CONTENT_TYPE,content_type),(header::CACHE_CONTROL,"no-cache"),(header::X_CONTENT_TYPE_OPTIONS,"nosniff")],bytes).into_response(),
        _=>StatusCode::NOT_FOUND.into_response(),
    }
}
fn login_form(message:&str,status:StatusCode)->ResultResponse{
    let token=auth::random_token();
    let mut response=page("login.html",context!{version=>VERSION,session=>Option::<auth::Session>::None,csrf=>token,error=>message},status)?;
    auth::set_cookie(&mut response,"otherlist_login",&token,600);
    Ok(response)
}
async fn login_page(State(pool):State<PgPool>,headers:HeaderMap)->ResultResponse{
    if let Some(session)=auth::session(&pool,&headers).await?{
        return Ok(Redirect::to(if session.must_change_password{"/account/password"}else{"/admin"}).into_response())
    }
    login_form("",StatusCode::OK)
}
#[derive(Deserialize)]
struct LoginForm {username:String,password:String,csrf:String}
async fn login(State(pool):State<PgPool>,ConnectInfo(peer):ConnectInfo<SocketAddr>,headers:HeaderMap,Form(form):Form<LoginForm>)->ResultResponse{
    if auth::cookie(&headers,"otherlist_login").as_deref()!=Some(form.csrf.as_str()){return Err(forbidden())}
    if !auth::allow_login(&pool,&peer.ip().to_string()).await?{
        return login_form("Too many login attempts. Try again in ten minutes.",StatusCode::TOO_MANY_REQUESTS)
    }
    if form.password.len()>1024 || form.username.len()>100{return login_form("Invalid username or password.",StatusCode::UNAUTHORIZED)}
    let user=sqlx::query_as::<_,(i64,String,bool,bool)>("SELECT id,password_hash,must_change_password,is_admin FROM users WHERE username=$1")
        .bind(form.username.trim().to_ascii_lowercase()).fetch_optional(&pool).await?;
    if let Some((id,hash,change,is_admin))=user{
        if auth::verify(form.password,hash).await{
            let token=auth::new_session(&pool,id).await?;
            return Ok(if is_admin||change{auth::redirect_session(&token,change)}else{
                let mut response=Redirect::to("/").into_response();auth::set_cookie(&mut response,"otherlist_session",&token,604800);auth::set_cookie(&mut response,"otherlist_login","",0);response
            })
        }
    }
    login_form("Invalid username or password.",StatusCode::UNAUTHORIZED)
}
#[derive(Deserialize)]
struct CsrfForm{csrf:String}
async fn logout(State(pool):State<PgPool>,headers:HeaderMap,Form(form):Form<CsrfForm>)->ResultResponse{
    let session=signed(&pool,&headers).await?;csrf(&session,&form.csrf)?;
    if let Some(token)=auth::cookie(&headers,"otherlist_session"){sqlx::query("DELETE FROM sessions WHERE token_hash=$1").bind(auth::digest(&token)).execute(&pool).await?;}
    let mut response=Redirect::to("/").into_response();auth::set_cookie(&mut response,"otherlist_session","",0);Ok(response)
}
fn password_form(session:auth::Session,error:&str,status:StatusCode)->ResultResponse{
    page("password.html",context!{version=>VERSION,session=>session,error=>error},status)
}
async fn password_page(State(pool):State<PgPool>,headers:HeaderMap)->ResultResponse{
    password_form(signed(&pool,&headers).await?,"",StatusCode::OK)
}
#[derive(Deserialize)]
struct PasswordForm{csrf:String,current:String,password:String,confirm:String}
async fn password_change(State(pool):State<PgPool>,headers:HeaderMap,Form(form):Form<PasswordForm>)->ResultResponse{
    let session=signed(&pool,&headers).await?;csrf(&session,&form.csrf)?;
    if !auth::valid_password(&form.password)||form.password!=form.confirm||form.password==form.current{
        return password_form(session,"Choose a different password of at least 10 characters (maximum 1024 bytes), and enter it twice.",StatusCode::UNPROCESSABLE_ENTITY)
    }
    if form.current.len()>1024{return Err(forbidden())}
    let old=sqlx::query_scalar::<_,String>("SELECT password_hash FROM users WHERE id=$1").bind(session.id).fetch_one(&pool).await?;
    if !auth::verify(form.current,old.clone()).await{return password_form(session,"Current password is incorrect.",StatusCode::UNAUTHORIZED)}
    let hash=auth::hash_password(form.password).await.map_err(|_|Error::Internal)?;
    let mut tx=pool.begin().await?;
    let changed=sqlx::query("UPDATE users SET password_hash=$1,must_change_password=FALSE WHERE id=$2 AND password_hash=$3").bind(hash).bind(session.id).bind(old).execute(&mut *tx).await?.rows_affected();
    if changed!=1{return Err(forbidden())}
    sqlx::query("DELETE FROM sessions WHERE user_id=$1").bind(session.id).execute(&mut *tx).await?;
    tx.commit().await?;
    let token=auth::new_session(&pool,session.id).await?;
    Ok(auth::redirect_session(&token,false))
}
async fn admin_page(State(pool):State<PgPool>,headers:HeaderMap)->ResultResponse{
    let session=admin(&pool,&headers).await?;
    let collections=models::list(&pool,false,Some(session.id)).await?;
    page("admin.html",context!{version=>VERSION,session=>session,collections=>collections},StatusCode::OK)
}
#[derive(Serialize)]
struct CoverOption {key:String,title:String}
fn editor(session:auth::Session,form:models::EditForm,error:&str,status:StatusCode)->ResultResponse{
    let mut covers=vec![CoverOption{key:"placeholder".into(),title:"Neutral placeholder".into()}];
    covers.extend(crate::examples::COLLECTIONS.iter().map(|c|CoverOption{key:c.slug.into(),title:c.title.into()}));
    page("editor.html",context!{version=>VERSION,session=>session,form=>form,covers=>covers,error=>error},status)
}
async fn new_collection(State(pool):State<PgPool>,headers:HeaderMap)->ResultResponse{
    let session=admin(&pool,&headers).await?;
    let form=models::EditForm{id:0,csrf:session.csrf.clone(),slug:String::new(),kind:"Standard".into(),title:String::new(),description:String::new(),body:String::new(),cover_key:"placeholder".into(),entries:String::new(),status:"draft".into()};
    editor(session,form,"",StatusCode::OK)
}
async fn edit_collection(State(pool):State<PgPool>,headers:HeaderMap,Path(id):Path<i64>)->ResultResponse{
    let session=admin(&pool,&headers).await?;
    let c=models::by_id(&pool,id).await?.ok_or_else(missing)?;
    let entries=c.entries.iter().map(|e|if e.url.is_empty()&&e.notes.is_empty(){e.name.clone()}else if e.notes.is_empty(){format!("{} | {}",e.name,e.url)}else{format!("{} | {} | {}",e.name,e.url,e.notes)}).collect::<Vec<_>>().join("\n");
    let row=c.row;
    let form=models::EditForm{id:row.id,csrf:session.csrf.clone(),slug:row.slug,kind:row.kind,title:row.title,description:row.description,body:row.body,cover_key:row.cover_key,entries,status:if row.published{"published".into()}else{"draft".into()}};
    editor(session,form,"",StatusCode::OK)
}
async fn save_collection(State(pool):State<PgPool>,headers:HeaderMap,Form(mut form):Form<models::EditForm>)->ResultResponse{
    let session=admin(&pool,&headers).await?;csrf(&session,&form.csrf)?;
    form.title=form.title.trim().to_owned();
    if form.slug.trim().is_empty(){
        form.slug=form.title.to_ascii_lowercase().split(|c:char|!c.is_ascii_alphanumeric()).filter(|part|!part.is_empty()).collect::<Vec<_>>().join("-");
    }
    let entries=match models::validate(&form){Ok(entries)=>entries,Err(message)=>return editor(session,form,message,StatusCode::UNPROCESSABLE_ENTITY)};
    let published=form.status=="published";
    let mut tx=pool.begin().await?;
    let result=if form.id==0 {
        sqlx::query_scalar::<_,i64>("INSERT INTO collections(owner_id,slug,kind,title,description,body,cover_key,published,published_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,CASE WHEN $8 THEN now() ELSE NULL END) RETURNING id")
            .bind(session.id).bind(&form.slug).bind(&form.kind).bind(&form.title).bind(&form.description).bind(&form.body).bind(&form.cover_key).bind(published).fetch_one(&mut *tx).await
    } else {
        sqlx::query_scalar::<_,i64>("UPDATE collections SET slug=$1,kind=$2,title=$3,description=$4,body=$5,cover_key=$6,published=$7,published_at=CASE WHEN $7 THEN coalesce(published_at,now()) ELSE NULL END,updated_at=now() WHERE id=$8 RETURNING id")
            .bind(&form.slug).bind(&form.kind).bind(&form.title).bind(&form.description).bind(&form.body).bind(&form.cover_key).bind(published).bind(form.id).fetch_one(&mut *tx).await
    };
    let id=match result{
        Ok(id)=>id,
        Err(sqlx::Error::RowNotFound)=>return Err(missing()),
        Err(e) if e.as_database_error().and_then(|db|db.code()).as_deref()==Some("23505")=>{
            tx.rollback().await?;return editor(session,form,"This URL slug is already in use.",StatusCode::CONFLICT)
        },
        Err(e)=>return Err(e.into()),
    };
    sqlx::query("DELETE FROM entries WHERE collection_id=$1").bind(id).execute(&mut *tx).await?;
    for (position,(name,url,notes)) in entries.iter().enumerate(){
        sqlx::query("INSERT INTO entries(collection_id,name,url,notes,position) VALUES($1,$2,$3,$4,$5)").bind(id).bind(name).bind(url).bind(notes).bind(position as i32).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Redirect::to("/admin").into_response())
}
async fn delete_collection(State(pool):State<PgPool>,headers:HeaderMap,Path(id):Path<i64>,Form(form):Form<CsrfForm>)->ResultResponse{
    let session=admin(&pool,&headers).await?;csrf(&session,&form.csrf)?;
    if sqlx::query("DELETE FROM collections WHERE id=$1").bind(id).execute(&pool).await?.rows_affected()!=1{return Err(missing())}
    Ok(Redirect::to("/admin").into_response())
}
#[derive(Deserialize)]
struct BookmarkForm {csrf:String,saved:bool}
#[derive(Serialize)]
struct BookmarkResult {bookmarked:bool,count:i64}
async fn bookmark(State(pool):State<PgPool>,headers:HeaderMap,Path(slug):Path<String>,Form(form):Form<BookmarkForm>)->ResultResponse{
    let session=signed(&pool,&headers).await?;csrf(&session,&form.csrf)?;
    if session.must_change_password{return Err(forbidden())}
    let mut tx=pool.begin().await?;
    let id=sqlx::query_scalar::<_,i64>("SELECT id FROM collections WHERE slug=$1 AND published FOR UPDATE").bind(slug).fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    if form.saved {sqlx::query("INSERT INTO bookmarks(user_id,collection_id) VALUES($1,$2) ON CONFLICT DO NOTHING").bind(session.id).bind(id).execute(&mut *tx).await?;}
    else {sqlx::query("DELETE FROM bookmarks WHERE user_id=$1 AND collection_id=$2").bind(session.id).bind(id).execute(&mut *tx).await?;}
    let count=sqlx::query_scalar::<_,i64>("SELECT count(*) FROM bookmarks WHERE collection_id=$1").bind(id).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(BookmarkResult{bookmarked:form.saved,count}).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::{Body,to_bytes},http::Request,Extension};
    use tower::ServiceExt;

    fn app(pool:PgPool)->Router {router(pool).layer(Extension(ConnectInfo("127.0.0.1:12345".parse::<SocketAddr>().unwrap())))}
    async fn request(app:&Router,method:&str,path:&str,cookie:&str,form:&str)->Response {
        let request=Request::builder().method(method).uri(path).header(header::COOKIE,cookie).header(header::CONTENT_TYPE,"application/x-www-form-urlencoded").body(Body::from(form.to_owned())).unwrap();
        app.clone().oneshot(request).await.unwrap()
    }
    async fn html(response:Response)->String{String::from_utf8(to_bytes(response.into_body(),1_000_000).await.unwrap().to_vec()).unwrap()}
    fn extract_cookie(response:&Response,name:&str)->String{
        response.headers().get_all(header::SET_COOKIE).iter().filter_map(|v|v.to_str().ok()).find(|s|s.starts_with(&format!("{name}="))).unwrap().split(';').next().unwrap().to_owned()
    }
    fn encode(fields:&[(&str,&str)])->String {url::form_urlencoded::Serializer::new(String::new()).extend_pairs(fields.iter().copied()).finish()}
    async fn login_admin(app:&Router)->String{
        let response=request(app,"GET","/login","","").await;
        assert_eq!(response.status(),StatusCode::OK);
        let cookie=extract_cookie(&response,"otherlist_login");
        let token=cookie.split_once('=').unwrap().1;
        let response=request(app,"POST","/login",&cookie,&encode(&[("username","otherlist"),("password","otherlist"),("csrf",token)])).await;
        assert_eq!(response.status(),StatusCode::SEE_OTHER);
        assert_eq!(response.headers()[header::LOCATION],"/account/password");
        extract_cookie(&response,"otherlist_session")
    }
    async fn get_csrf(pool:&PgPool,cookie:&str)->String{
        sqlx::query_scalar::<_,String>("SELECT csrf FROM sessions WHERE token_hash=$1").bind(auth::digest(cookie.split_once('=').unwrap().1)).fetch_one(pool).await.unwrap()
    }
    #[sqlx::test(migrations="./migrations")]
    async fn public_pages_and_seed(pool:PgPool){
        crate::db::seed(&pool).await.unwrap();
        crate::db::seed(&pool).await.unwrap();
        let app=app(pool.clone());
        let response=request(&app,"GET","/","","").await;
        assert_eq!(response.status(),StatusCode::OK);
        let markup=html(response).await;
        assert_eq!(markup.matches("data-collection=").count(),6);
        assert!(markup.contains("Beyond Google Photos"));
        assert!(markup.contains("theme-toggle"));
        for item in crate::examples::COLLECTIONS {
            assert_eq!(request(&app,"GET",&format!("/collections/{}",item.slug),"","").await.status(),StatusCode::OK);
            assert_eq!(request(&app,"GET",&format!("/covers/{}",item.slug),"","").await.status(),StatusCode::OK);
        }
        assert_eq!(request(&app,"GET","/collections/missing","","").await.status(),StatusCode::NOT_FOUND);
        assert_eq!(request(&app,"GET","/healthz","","").await.status(),StatusCode::OK);
        assert_eq!(request(&app,"GET","/assets/app.css","","").await.status(),StatusCode::OK);
        assert_eq!(request(&app,"GET","/admin","","").await.status(),StatusCode::SEE_OTHER);
        assert!(sqlx::query("UPDATE collections SET kind='tier'").execute(&pool).await.is_err());
    }
    #[sqlx::test(migrations="./migrations")]
    async fn login_password_publish_and_bookmark(pool:PgPool){
        crate::db::seed(&pool).await.unwrap();
        let app=app(pool.clone());
        assert_eq!(request(&app,"POST","/login","","username=otherlist&password=otherlist&csrf=bad").await.status(),StatusCode::FORBIDDEN);
        let cookie=login_admin(&app).await;
        let response=request(&app,"GET","/admin",&cookie,"").await;
        assert_eq!(response.headers()[header::LOCATION],"/account/password");
        let csrf=get_csrf(&pool,&cookie).await;
        let fields=|password:&str|encode(&[("csrf",&csrf),("current","otherlist"),("password",password),("confirm",password)]);
        assert_eq!(request(&app,"POST","/account/password",&cookie,&fields("123456789")).await.status(),StatusCode::UNPROCESSABLE_ENTITY);
        let response=request(&app,"POST","/account/password",&cookie,&fields("a-new-password-123")).await;
        assert_eq!(response.status(),StatusCode::SEE_OTHER);
        let new_cookie=extract_cookie(&response,"otherlist_session");
        assert_eq!(request(&app,"GET","/admin",&cookie,"").await.status(),StatusCode::SEE_OTHER);
        let response=request(&app,"GET","/admin",&new_cookie,"").await;
        assert_eq!(response.status(),StatusCode::OK);
        assert!(html(response).await.contains("New collection"));
        let csrf=get_csrf(&pool,&new_cookie).await;
        let submit=|id:&str,status:&str,entries:&str,kind:&str|encode(&[("id",id),("csrf",&csrf),("slug","test-collection"),("kind",kind),("title","Test collection"),("description","A description"),("body","Article text"),("cover_key","placeholder"),("entries",entries),("status",status)]);
        assert_eq!(request(&app,"POST","/admin/collections/save",&new_cookie,&submit("0","published","Bad | javascript:alert(1)","Standard")).await.status(),StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(request(&app,"POST","/admin/collections/save",&new_cookie,&submit("0","published","Entry","Tier")).await.status(),StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(request(&app,"POST","/admin/collections/save",&new_cookie,&submit("0","draft","Plain entry\nLinked | https://example.com | Notes","Standard")).await.status(),StatusCode::SEE_OTHER);
        assert_eq!(request(&app,"GET","/collections/test-collection","","").await.status(),StatusCode::NOT_FOUND);
        let id=sqlx::query_scalar::<_,i64>("SELECT id FROM collections WHERE slug='test-collection'").fetch_one(&pool).await.unwrap().to_string();
        assert_eq!(request(&app,"GET",&format!("/admin/collections/{id}"),&new_cookie,"").await.status(),StatusCode::OK);
        assert_eq!(request(&app,"POST","/admin/collections/save",&new_cookie,&submit(&id,"published","Plain entry\nLinked | https://example.com | Notes","Standard")).await.status(),StatusCode::SEE_OTHER);
        let response=request(&app,"GET","/collections/test-collection","","").await;
        assert_eq!(response.status(),StatusCode::OK);
        let body=html(response).await;
        assert!(body.contains("Article text"));
        // MiniJinja HTML-escapes forward slashes in attribute values.
        let decoded=body.replace("&#x2f;","/").replace("&#x2F;","/").replace("&#47;","/");
        assert!(decoded.contains("href=\"https://example.com\""), "Missing rendered entry link: {body}");
        assert!(body.contains("Notes"));
        let stored_url=sqlx::query_scalar::<_,String>("SELECT e.url FROM entries e JOIN collections c ON c.id=e.collection_id WHERE c.slug='test-collection' AND e.name='Linked'").fetch_one(&pool).await.unwrap();
        assert_eq!(stored_url,"https://example.com");
        assert_eq!(request(&app,"POST","/bookmarks/test-collection",&new_cookie,&encode(&[("csrf","bad"),("saved","true")])).await.status(),StatusCode::FORBIDDEN);
        assert_eq!(request(&app,"POST","/bookmarks/test-collection",&new_cookie,&encode(&[("csrf",&csrf),("saved","true")])).await.status(),StatusCode::OK);
        assert_eq!(sqlx::query_scalar::<_,i64>("SELECT count(*) FROM bookmarks").fetch_one(&pool).await.unwrap(),1);
        assert_eq!(request(&app,"POST","/logout",&new_cookie,&encode(&[("csrf",&csrf)])).await.status(),StatusCode::SEE_OTHER);
        assert_eq!(request(&app,"GET","/admin",&new_cookie,"").await.status(),StatusCode::SEE_OTHER);
    }
    #[test]
    fn password_policy(){assert!(!auth::valid_password("otherlist"));assert!(auth::valid_password("0123456789"));assert!(!auth::valid_password(&"x".repeat(1025)));}
}
