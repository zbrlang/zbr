use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};
use std::str::FromStr;

pub async fn connect() -> SqlitePool {
    let url = std::env::var("DATABASE_URL").expect("Missing DATABASE_URL in .env");

    let options = SqliteConnectOptions::from_str(&url)
        .expect("Invalid DATABASE_URL")
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("Failed to connect to database");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS user_vars (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            name TEXT NOT NULL,
            value TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (bot_id, guild_id, user_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create user_vars table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS server_vars (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            name TEXT NOT NULL,
            value TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (bot_id, guild_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create server_vars table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS channel_vars (
            bot_id TEXT NOT NULL,
            channel_id TEXT NOT NULL,
            name TEXT NOT NULL,
            value TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (bot_id, channel_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create channel_vars table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS global_vars (
            bot_id TEXT NOT NULL,
            name TEXT NOT NULL,
            value TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (bot_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create global_vars table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS var_expiry (
            bot_id TEXT NOT NULL,
            scope TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            name TEXT NOT NULL,
            expires_at INTEGER NOT NULL,
            PRIMARY KEY (bot_id, scope, guild_id, user_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create var_expiry table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS user_cooldowns (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            command TEXT NOT NULL,
            expires_at INTEGER NOT NULL,
            PRIMARY KEY (bot_id, guild_id, user_id, command)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create user_cooldowns table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS server_cooldowns (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            command TEXT NOT NULL,
            expires_at INTEGER NOT NULL,
            PRIMARY KEY (bot_id, guild_id, command)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create server_cooldowns table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS global_cooldowns (
            bot_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            command TEXT NOT NULL,
            expires_at INTEGER NOT NULL,
            PRIMARY KEY (bot_id, user_id, command)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create global_cooldowns table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS schedules (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            name TEXT NOT NULL,
            kind TEXT NOT NULL,
            spec TEXT NOT NULL,
            channel_id TEXT NOT NULL DEFAULT '',
            timezone TEXT NOT NULL DEFAULT 'Asia/Tokyo',
            next_run INTEGER NOT NULL,
            paused INTEGER NOT NULL DEFAULT 0,
            data TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (bot_id, guild_id, name)
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create schedules table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS spam_tracker (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            channel_id TEXT NOT NULL,
            timestamp INTEGER NOT NULL,
            has_link INTEGER NOT NULL DEFAULT 0
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create spam_tracker table");

    sqlx::query(
        "
        CREATE TABLE IF NOT EXISTS raid_tracker (
            bot_id TEXT NOT NULL,
            guild_id TEXT NOT NULL,
            user_id TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        )
    ",
    )
    .execute(&pool)
    .await
    .expect("Failed to create raid_tracker table");

    println!("Database connected");
    pool
}

pub async fn get_user_var(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
) -> String {
    sqlx::query_scalar::<_, String>(
        "SELECT value FROM user_vars WHERE bot_id=? AND guild_id=? AND user_id=? AND name=?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(name)
    .fetch_optional(pool)
    .await
    .unwrap_or_else(|e| {
        eprintln!("get_user_var SQL error: {}", e);
        None
    })
    .unwrap_or_default()
}

pub async fn ranked_user_vars(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
) -> Vec<(String, f64)> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT user_id, value FROM user_vars WHERE bot_id=? AND guild_id=? AND name=?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    let mut ranked: Vec<(String, f64)> = rows
        .into_iter()
        .filter_map(|(user, value)| {
            value
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| (user, v))
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    ranked
}

pub async fn set_user_var(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO user_vars (bot_id, guild_id, user_id, name, value)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(bot_id, guild_id, user_id, name) DO UPDATE SET value=excluded.value",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(name)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete all user_vars rows for a given bot+guild+name (resets for every user).
pub async fn reset_user_var(pool: &SqlitePool, bot_id: &str, guild_id: &str, name: &str) {
    if let Err(e) = sqlx::query("DELETE FROM user_vars WHERE bot_id=? AND guild_id=? AND name=?")
        .bind(bot_id)
        .bind(guild_id)
        .bind(name)
        .execute(pool)
        .await
    {
        eprintln!("reset_user_var SQL error: {}", e);
    }
}

pub async fn get_server_var(pool: &SqlitePool, bot_id: &str, guild_id: &str, name: &str) -> String {
    sqlx::query_scalar::<_, String>(
        "SELECT value FROM server_vars WHERE bot_id=? AND guild_id=? AND name=?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .fetch_optional(pool)
    .await
    .unwrap_or_else(|e| {
        eprintln!("get_server_var SQL error: {}", e);
        None
    })
    .unwrap_or_default()
}

pub async fn set_server_var(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO server_vars (bot_id, guild_id, name, value)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(bot_id, guild_id, name) DO UPDATE SET value=excluded.value",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete all server_vars rows for a given bot+name (resets across every server).
pub async fn reset_server_var(pool: &SqlitePool, bot_id: &str, name: &str) {
    if let Err(e) = sqlx::query("DELETE FROM server_vars WHERE bot_id=? AND name=?")
        .bind(bot_id)
        .bind(name)
        .execute(pool)
        .await
    {
        eprintln!("reset_server_var SQL error: {}", e);
    }
}

pub async fn get_channel_var(
    pool: &SqlitePool,
    bot_id: &str,
    channel_id: &str,
    name: &str,
) -> String {
    sqlx::query_scalar::<_, String>(
        "SELECT value FROM channel_vars WHERE bot_id=? AND channel_id=? AND name=?",
    )
    .bind(bot_id)
    .bind(channel_id)
    .bind(name)
    .fetch_optional(pool)
    .await
    .unwrap_or_else(|e| {
        eprintln!("get_channel_var SQL error: {}", e);
        None
    })
    .unwrap_or_default()
}

pub async fn set_channel_var(
    pool: &SqlitePool,
    bot_id: &str,
    channel_id: &str,
    name: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO channel_vars (bot_id, channel_id, name, value)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(bot_id, channel_id, name) DO UPDATE SET value=excluded.value",
    )
    .bind(bot_id)
    .bind(channel_id)
    .bind(name)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Delete all channel_vars rows for a given bot+name (resets across every channel).
pub async fn reset_channel_var(pool: &SqlitePool, bot_id: &str, name: &str) {
    if let Err(e) = sqlx::query("DELETE FROM channel_vars WHERE bot_id=? AND name=?")
        .bind(bot_id)
        .bind(name)
        .execute(pool)
        .await
    {
        eprintln!("reset_channel_var SQL error: {}", e);
    }
}

pub async fn get_global_var(pool: &SqlitePool, bot_id: &str, name: &str) -> String {
    sqlx::query_scalar::<_, String>("SELECT value FROM global_vars WHERE bot_id=? AND name=?")
        .bind(bot_id)
        .bind(name)
        .fetch_optional(pool)
        .await
        .unwrap_or_else(|e| {
            eprintln!("get_global_var SQL error: {}", e);
            None
        })
        .unwrap_or_default()
}

pub async fn set_global_var(
    pool: &SqlitePool,
    bot_id: &str,
    name: &str,
    value: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO global_vars (bot_id, name, value)
         VALUES (?, ?, ?)
         ON CONFLICT(bot_id, name) DO UPDATE SET value=excluded.value",
    )
    .bind(bot_id)
    .bind(name)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Returns all global var names for a bot.
pub async fn list_global_vars(pool: &SqlitePool, bot_id: &str) -> Vec<String> {
    sqlx::query_scalar::<_, String>("SELECT name FROM global_vars WHERE bot_id=? ORDER BY name")
        .bind(bot_id)
        .fetch_all(pool)
        .await
        .unwrap_or_else(|e| {
            eprintln!("list_global_vars SQL error: {}", e);
            vec![]
        })
}

/// Returns true if a global var exists for this bot.
pub async fn global_var_exists(pool: &SqlitePool, bot_id: &str, name: &str) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM global_vars WHERE bot_id=? AND name=?")
        .bind(bot_id)
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap_or(0)
        > 0
}

/// Returns remaining seconds on a user cooldown, or 0 if not active.
pub async fn get_user_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    command: &str,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let expires: Option<i64> = sqlx
        ::query_scalar(
            "SELECT expires_at FROM user_cooldowns WHERE bot_id=? AND guild_id=? AND user_id=? AND command=?"
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(user_id)
        .bind(command)
        .fetch_optional(pool).await
        .unwrap_or(None);
    match expires {
        Some(e) if e > now => e - now,
        _ => 0,
    }
}

/// Returns remaining seconds on a server cooldown, or 0 if not active.
pub async fn get_server_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    command: &str,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let expires: Option<i64> = sqlx::query_scalar(
        "SELECT expires_at FROM server_cooldowns WHERE bot_id=? AND guild_id=? AND command=?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(command)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    match expires {
        Some(e) if e > now => e - now,
        _ => 0,
    }
}

/// Returns remaining seconds on a global cooldown, or 0 if not active.
pub async fn get_global_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    user_id: &str,
    command: &str,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let expires: Option<i64> = sqlx::query_scalar(
        "SELECT expires_at FROM global_cooldowns WHERE bot_id=? AND user_id=? AND command=?",
    )
    .bind(bot_id)
    .bind(user_id)
    .bind(command)
    .fetch_optional(pool)
    .await
    .unwrap_or(None);
    match expires {
        Some(e) if e > now => e - now,
        _ => 0,
    }
}

pub async fn try_acquire_user_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    command: &str,
    duration_secs: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let now = chrono::Utc::now().timestamp();
    let expires_at = now + duration_secs;

    let mut tx = pool.begin().await?;

    let existing: Option<i64> = sqlx
        ::query_scalar(
            "SELECT expires_at FROM user_cooldowns WHERE bot_id=? AND guild_id=? AND user_id=? AND command=?"
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(user_id)
        .bind(command)
        .fetch_optional(&mut *tx).await?;

    if let Some(e) = existing {
        if e > now {
            tx.commit().await?;
            return Ok(Some(e - now));
        }
    }

    sqlx
        ::query(
            "INSERT INTO user_cooldowns (bot_id, guild_id, user_id, command, expires_at)
         VALUES (?, ?, ?, ?, ?)
         ON CONFLICT(bot_id, guild_id, user_id, command) DO UPDATE SET expires_at=excluded.expires_at"
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(user_id)
        .bind(command)
        .bind(expires_at)
        .execute(&mut *tx).await?;

    tx.commit().await?;
    Ok(None)
}

pub async fn try_acquire_server_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    command: &str,
    duration_secs: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let now = chrono::Utc::now().timestamp();
    let expires_at = now + duration_secs;

    let mut tx = pool.begin().await?;

    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT expires_at FROM server_cooldowns WHERE bot_id=? AND guild_id=? AND command=?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(command)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(e) = existing {
        if e > now {
            tx.commit().await?;
            return Ok(Some(e - now));
        }
    }

    sqlx::query(
        "INSERT INTO server_cooldowns (bot_id, guild_id, command, expires_at)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(bot_id, guild_id, command) DO UPDATE SET expires_at=excluded.expires_at",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(command)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(None)
}

pub async fn try_acquire_global_cooldown(
    pool: &SqlitePool,
    bot_id: &str,
    user_id: &str,
    command: &str,
    duration_secs: i64,
) -> Result<Option<i64>, sqlx::Error> {
    let now = chrono::Utc::now().timestamp();
    let expires_at = now + duration_secs;

    let mut tx = pool.begin().await?;

    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT expires_at FROM global_cooldowns WHERE bot_id=? AND user_id=? AND command=?",
    )
    .bind(bot_id)
    .bind(user_id)
    .bind(command)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some(e) = existing {
        if e > now {
            tx.commit().await?;
            return Ok(Some(e - now));
        }
    }

    sqlx::query(
        "INSERT INTO global_cooldowns (bot_id, user_id, command, expires_at)
         VALUES (?, ?, ?, ?)
         ON CONFLICT(bot_id, user_id, command) DO UPDATE SET expires_at=excluded.expires_at",
    )
    .bind(bot_id)
    .bind(user_id)
    .bind(command)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(None)
}

/// Log a message event for spam detection
pub async fn log_spam_event(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    channel_id: &str,
    has_link: bool,
) {
    let now = chrono::Utc::now().timestamp();
    let has_link_int = if has_link { 1 } else { 0 };

    let _ = sqlx::query(
        "INSERT INTO spam_tracker (bot_id, guild_id, user_id, channel_id, timestamp, has_link)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(channel_id)
    .bind(now)
    .bind(has_link_int)
    .execute(pool)
    .await;
}

/// Get spam message count for a user in a time window
pub async fn get_spam_count(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    window_seconds: i64,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let cutoff = now - window_seconds;

    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM spam_tracker 
         WHERE bot_id=? AND guild_id=? AND user_id=? AND timestamp > ?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(cutoff)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

/// Get link spam count for a user in a time window
pub async fn get_link_spam_count(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    window_seconds: i64,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let cutoff = now - window_seconds;

    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM spam_tracker 
         WHERE bot_id=? AND guild_id=? AND user_id=? AND timestamp > ? AND has_link=1",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(cutoff)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

/// Log a member join event for raid detection
pub async fn log_raid_event(pool: &SqlitePool, bot_id: &str, guild_id: &str, user_id: &str) {
    let now = chrono::Utc::now().timestamp();

    let _ = sqlx::query(
        "INSERT INTO raid_tracker (bot_id, guild_id, user_id, timestamp)
         VALUES (?, ?, ?, ?)",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .bind(now)
    .execute(pool)
    .await;
}

/// Get raid join count in a time window
pub async fn get_raid_count(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    window_seconds: i64,
) -> i64 {
    let now = chrono::Utc::now().timestamp();
    let cutoff = now - window_seconds;

    sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM raid_tracker 
         WHERE bot_id=? AND guild_id=? AND timestamp > ?",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(cutoff)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

pub async fn cleanup_old_trackers(pool: &SqlitePool) {
    let cutoff = chrono::Utc::now().timestamp() - 86400;
    for table in ["spam_tracker", "raid_tracker"] {
        let _ = sqlx::query(&format!("DELETE FROM {} WHERE timestamp < ?", table))
            .bind(cutoff)
            .execute(pool)
            .await;
    }
}

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Schedule {
    pub guild_id: String,
    pub name: String,
    pub kind: String,
    pub spec: String,
    pub channel_id: String,
    pub timezone: String,
    pub next_run: i64,
    pub paused: bool,
    pub data: String,
}

pub async fn set_schedule(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    kind: &str,
    spec: &str,
    channel_id: &str,
    timezone: &str,
    next_run: i64,
    data: &str,
) -> Result<(), sqlx::Error> {
    sqlx
        ::query(
            "INSERT INTO schedules (bot_id, guild_id, name, kind, spec, channel_id, timezone, next_run, paused, data)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?)
         ON CONFLICT(bot_id, guild_id, name) DO UPDATE SET
            kind=excluded.kind, spec=excluded.spec, channel_id=excluded.channel_id,
            timezone=excluded.timezone, next_run=excluded.next_run, paused=0, data=excluded.data"
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(name)
        .bind(kind)
        .bind(spec)
        .bind(channel_id)
        .bind(timezone)
        .bind(next_run)
        .bind(data)
        .execute(pool).await?;
    Ok(())
}

pub async fn get_schedule(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
) -> Result<Option<Schedule>, sqlx::Error> {
    sqlx
        ::query_as::<_, Schedule>(
            "SELECT guild_id, name, kind, spec, channel_id, timezone, next_run, paused, data FROM schedules
         WHERE bot_id=? AND guild_id=? AND name=?"
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(name)
        .fetch_optional(pool).await
}

pub async fn list_schedules(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
) -> Result<Vec<Schedule>, sqlx::Error> {
    sqlx
        ::query_as::<_, Schedule>(
            "SELECT guild_id, name, kind, spec, channel_id, timezone, next_run, paused, data FROM schedules
         WHERE bot_id=? AND guild_id=? ORDER BY name"
        )
        .bind(bot_id)
        .bind(guild_id)
        .fetch_all(pool).await
}

pub async fn count_schedules(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM schedules WHERE bot_id=? AND guild_id=?")
        .bind(bot_id)
        .bind(guild_id)
        .fetch_one(pool)
        .await
}

pub async fn delete_schedule(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM schedules WHERE bot_id=? AND guild_id=? AND name=?")
        .bind(bot_id)
        .bind(guild_id)
        .bind(name)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn due_schedules(
    pool: &SqlitePool,
    bot_id: &str,
    now: i64,
) -> Result<Vec<Schedule>, sqlx::Error> {
    sqlx
        ::query_as::<_, Schedule>(
            "SELECT guild_id, name, kind, spec, channel_id, timezone, next_run, paused, data FROM schedules
         WHERE bot_id=? AND paused=0 AND next_run<=? ORDER BY next_run"
        )
        .bind(bot_id)
        .bind(now)
        .fetch_all(pool).await
}

pub async fn set_schedule_next_run(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    next_run: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE schedules SET next_run=? WHERE bot_id=? AND guild_id=? AND name=?")
        .bind(next_run)
        .bind(bot_id)
        .bind(guild_id)
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_schedule_paused(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    paused: bool,
    next_run: i64,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE schedules SET paused=?, next_run=? WHERE bot_id=? AND guild_id=? AND name=?",
    )
    .bind(paused)
    .bind(next_run)
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

fn variable_number(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(0.0);
    }
    trimmed
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("the variable holds \"{}\", which is not a number", raw))
}

async fn read_var_row(
    conn: &mut sqlx::SqliteConnection,
    scope: &str,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
) -> Result<String, String> {
    let row = if scope == "user" {
        sqlx::query_scalar::<_, String>(
            "SELECT value FROM user_vars WHERE bot_id=? AND guild_id=? AND user_id=? AND name=?",
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(user_id)
        .bind(name)
        .fetch_optional(&mut *conn)
        .await
    } else {
        sqlx::query_scalar::<_, String>("SELECT value FROM global_vars WHERE bot_id=? AND name=?")
            .bind(bot_id)
            .bind(name)
            .fetch_optional(&mut *conn)
            .await
    };
    row.map(|v| v.unwrap_or_default()).map_err(|e| e.to_string())
}

async fn write_var_row(
    conn: &mut sqlx::SqliteConnection,
    scope: &str,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let result = if scope == "user" {
        sqlx::query(
            "INSERT INTO user_vars (bot_id, guild_id, user_id, name, value)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT(bot_id, guild_id, user_id, name) DO UPDATE SET value=excluded.value",
        )
        .bind(bot_id)
        .bind(guild_id)
        .bind(user_id)
        .bind(name)
        .bind(value)
        .execute(&mut *conn)
        .await
    } else {
        sqlx::query(
            "INSERT INTO global_vars (bot_id, name, value)
             VALUES (?, ?, ?)
             ON CONFLICT(bot_id, name) DO UPDATE SET value=excluded.value",
        )
        .bind(bot_id)
        .bind(name)
        .bind(value)
        .execute(&mut *conn)
        .await
    };
    result.map(|_| ()).map_err(|e| e.to_string())
}

async fn in_transaction<T, F>(pool: &SqlitePool, work: F) -> Result<T, String>
where
    F: for<'c> FnOnce(
        &'c mut sqlx::SqliteConnection,
    )
        -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, String>> + Send + 'c>>,
{
    let mut conn = pool.acquire().await.map_err(|e| e.to_string())?;
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut *conn)
        .await
        .map_err(|e| e.to_string())?;
    match work(&mut conn).await {
        Ok(v) => {
            sqlx::query("COMMIT")
                .execute(&mut *conn)
                .await
                .map_err(|e| e.to_string())?;
            Ok(v)
        }
        Err(e) => {
            let _ = sqlx::query("ROLLBACK").execute(&mut *conn).await;
            Err(e)
        }
    }
}

pub async fn adjust_var(
    pool: &SqlitePool,
    scope: &str,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
    delta: f64,
) -> Result<String, String> {
    let (scope, bot_id, guild_id, user_id, name) = (
        scope.to_string(),
        bot_id.to_string(),
        guild_id.to_string(),
        user_id.to_string(),
        name.to_string(),
    );
    in_transaction(pool, move |conn| {
        Box::pin(async move {
            let current = variable_number(
                &read_var_row(conn, &scope, &bot_id, &guild_id, &user_id, &name).await?,
            )?;
            let updated = current + delta;
            if !updated.is_finite() {
                return Err("the result is too large".to_string());
            }
            let text = crate::functions::argtools::fmt_num(updated);
            write_var_row(conn, &scope, &bot_id, &guild_id, &user_id, &name, &text).await?;
            Ok(text)
        })
    })
    .await
}

pub async fn transfer_user_var(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    from_id: &str,
    to_id: &str,
    amount: f64,
) -> Result<(String, String), String> {
    let (bot_id, guild_id, name, from_id, to_id) = (
        bot_id.to_string(),
        guild_id.to_string(),
        name.to_string(),
        from_id.to_string(),
        to_id.to_string(),
    );
    in_transaction(pool, move |conn| {
        Box::pin(async move {
            let from_now = variable_number(
                &read_var_row(conn, "user", &bot_id, &guild_id, &from_id, &name).await?,
            )?;
            let to_now = variable_number(
                &read_var_row(conn, "user", &bot_id, &guild_id, &to_id, &name).await?,
            )?;
            if from_now < amount {
                return Err(format!(
                    "the sender only has {}, which is less than {}",
                    crate::functions::argtools::fmt_num(from_now),
                    crate::functions::argtools::fmt_num(amount)
                ));
            }
            let from_text = crate::functions::argtools::fmt_num(from_now - amount);
            let to_text = crate::functions::argtools::fmt_num(to_now + amount);
            write_var_row(conn, "user", &bot_id, &guild_id, &from_id, &name, &from_text).await?;
            write_var_row(conn, "user", &bot_id, &guild_id, &to_id, &name, &to_text).await?;
            Ok((from_text, to_text))
        })
    })
    .await
}

pub async fn copy_global_var(
    pool: &SqlitePool,
    bot_id: &str,
    from: &str,
    to: &str,
    remove_source: bool,
    overwrite: bool,
) -> Result<(), String> {
    let (bot_id, from, to) = (bot_id.to_string(), from.to_string(), to.to_string());
    in_transaction(pool, move |conn| {
        Box::pin(async move {
            let exists: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM global_vars WHERE bot_id=? AND name=?")
                    .bind(&bot_id)
                    .bind(&from)
                    .fetch_one(&mut *conn)
                    .await
                    .map_err(|e| e.to_string())?;
            if exists == 0 {
                return Err(format!("the variable \"{}\" does not exist", from));
            }
            if !overwrite {
                let taken: i64 = sqlx::query_scalar(
                    "SELECT COUNT(*) FROM global_vars WHERE bot_id=? AND name=?",
                )
                .bind(&bot_id)
                .bind(&to)
                .fetch_one(&mut *conn)
                .await
                .map_err(|e| e.to_string())?;
                if taken > 0 {
                    return Err(format!("the variable \"{}\" already exists", to));
                }
            }
            let value = read_var_row(conn, "global", &bot_id, "", "", &from).await?;
            write_var_row(conn, "global", &bot_id, "", "", &to, &value).await?;
            if remove_source {
                sqlx::query("DELETE FROM global_vars WHERE bot_id=? AND name=?")
                    .bind(&bot_id)
                    .bind(&from)
                    .execute(&mut *conn)
                    .await
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })
    })
    .await
}

pub async fn swap_global_vars(
    pool: &SqlitePool,
    bot_id: &str,
    first: &str,
    second: &str,
) -> Result<(), String> {
    let (bot_id, first, second) = (bot_id.to_string(), first.to_string(), second.to_string());
    in_transaction(pool, move |conn| {
        Box::pin(async move {
            let a = read_var_row(conn, "global", &bot_id, "", "", &first).await?;
            let b = read_var_row(conn, "global", &bot_id, "", "", &second).await?;
            write_var_row(conn, "global", &bot_id, "", "", &first, &b).await?;
            write_var_row(conn, "global", &bot_id, "", "", &second, &a).await?;
            Ok(())
        })
    })
    .await
}

pub async fn list_user_vars(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    user_id: &str,
) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT name, value FROM user_vars WHERE bot_id=? AND guild_id=? AND user_id=? ORDER BY name",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(user_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn list_server_vars(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
) -> Vec<(String, String)> {
    sqlx::query_as::<_, (String, String)>(
        "SELECT name, value FROM server_vars WHERE bot_id=? AND guild_id=? ORDER BY name",
    )
    .bind(bot_id)
    .bind(guild_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default()
}

pub async fn count_user_var_holders(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM user_vars WHERE bot_id=? AND guild_id=? AND name=? AND value != ''",
    )
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

pub async fn set_var_expiry(
    pool: &SqlitePool,
    bot_id: &str,
    scope: &str,
    guild_id: &str,
    user_id: &str,
    name: &str,
    expires_at: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO var_expiry (bot_id, scope, guild_id, user_id, name, expires_at)
         VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT(bot_id, scope, guild_id, user_id, name) DO UPDATE SET expires_at=excluded.expires_at",
    )
    .bind(bot_id)
    .bind(scope)
    .bind(guild_id)
    .bind(user_id)
    .bind(name)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn expire_vars(pool: &SqlitePool) {
    let now = chrono::Utc::now().timestamp();
    let due = sqlx::query_as::<_, (String, String, String, String, String)>(
        "SELECT bot_id, scope, guild_id, user_id, name FROM var_expiry WHERE expires_at<=?",
    )
    .bind(now)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    for (bot_id, scope, guild_id, user_id, name) in due {
        let removed = match scope.as_str() {
            "user" => {
                sqlx::query(
                    "DELETE FROM user_vars WHERE bot_id=? AND guild_id=? AND user_id=? AND name=?",
                )
                .bind(&bot_id)
                .bind(&guild_id)
                .bind(&user_id)
                .bind(&name)
                .execute(pool)
                .await
            }
            "server" => {
                sqlx::query("DELETE FROM server_vars WHERE bot_id=? AND guild_id=? AND name=?")
                    .bind(&bot_id)
                    .bind(&guild_id)
                    .bind(&name)
                    .execute(pool)
                    .await
            }
            _ => {
                sqlx::query("DELETE FROM global_vars WHERE bot_id=? AND name=?")
                    .bind(&bot_id)
                    .bind(&name)
                    .execute(pool)
                    .await
            }
        };
        if removed.is_ok() {
            let _ = sqlx::query(
                "DELETE FROM var_expiry WHERE bot_id=? AND scope=? AND guild_id=? AND user_id=? AND name=?",
            )
            .bind(&bot_id)
            .bind(&scope)
            .bind(&guild_id)
            .bind(&user_id)
            .bind(&name)
            .execute(pool)
            .await;
        }
    }
}

pub async fn update_schedule_spec(
    pool: &SqlitePool,
    bot_id: &str,
    guild_id: &str,
    name: &str,
    spec: &str,
    next_run: i64,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE schedules SET spec=?, next_run=? WHERE bot_id=? AND guild_id=? AND name=?",
    )
    .bind(spec)
    .bind(next_run)
    .bind(bot_id)
    .bind(guild_id)
    .bind(name)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
