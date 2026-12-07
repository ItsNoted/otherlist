use crate::{auth, examples::COLLECTIONS};
use sqlx::{postgres::{PgConnectOptions, PgPoolOptions}, PgPool};
use std::{env, error::Error, time::Duration};

pub async fn open() -> Result<PgPool, Box<dyn Error>> {
    let options = match env::var("DATABASE_URL") {
        Ok(url) => url.parse::<PgConnectOptions>()?,
        Err(_) => PgConnectOptions::new()
            .host(&env::var("POSTGRES_HOST").unwrap_or_else(|_| "127.0.0.1".into()))
            .username(&env::var("POSTGRES_USER").unwrap_or_else(|_| "otherlist".into()))
            .password(&env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "otherlist-local-db-password".into()))
            .database(&env::var("POSTGRES_DB").unwrap_or_else(|_| "otherlist".into())),
    };
    let pool = PgPoolOptions::new().max_connections(10).acquire_timeout(Duration::from_secs(10)).connect_with(options).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    seed(&pool).await?;
    Ok(pool)
}

pub async fn seed(pool: &PgPool) -> Result<(), Box<dyn Error>> {
    let mut tx = pool.begin().await?;
    // Serialize bootstrap across multiple application instances. Never reset an existing password.
    sqlx::query("SELECT pg_advisory_xact_lock(91370415)").execute(&mut *tx).await?;
    let existing = sqlx::query_scalar::<_, i64>("SELECT id FROM users WHERE username = 'otherlist'").fetch_optional(&mut *tx).await?;
    let owner = match existing {
        Some(id) => id,
        None => {
            let password = env::var("OTHERLIST_INITIAL_PASSWORD").unwrap_or_else(|_| "otherlist".into());
            if password != "otherlist" && !auth::valid_password(&password) {
                return Err("OTHERLIST_INITIAL_PASSWORD must be at least 10 characters and at most 1024 bytes".into());
            }
            let hash = auth::hash_password(password).await.map_err(std::io::Error::other)?;
            sqlx::query_scalar::<_, i64>("INSERT INTO users(username,password_hash,is_admin) VALUES('otherlist',$1,TRUE) RETURNING id").bind(hash).fetch_one(&mut *tx).await?
        }
    };
    let seeded = sqlx::query("INSERT INTO app_settings(key) VALUES('examples-v1') ON CONFLICT DO NOTHING").execute(&mut *tx).await?.rows_affected() == 1;
    if seeded {
        for example in COLLECTIONS {
            let id = sqlx::query_scalar::<_, i64>("INSERT INTO collections(owner_id,slug,kind,title,description,body,cover_key,published,published_at) VALUES($1,$2,$3,$4,$5,$6,$2,TRUE,now()) RETURNING id")
                .bind(owner).bind(example.slug).bind(example.kind).bind(example.title).bind(example.description).bind(example.body).fetch_one(&mut *tx).await?;
            for (position, entry) in example.entries.iter().enumerate() {
                sqlx::query("INSERT INTO entries(collection_id,name,url,position) VALUES($1,$2,$3,$4)")
                    .bind(id).bind(entry.name).bind(entry.url).bind(position as i32).execute(&mut *tx).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}
