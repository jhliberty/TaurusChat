use std::sync::{Arc, OnceLock};
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use spacetimedb_sdk::{DbContext, Identity, Table};

use crate::module_bindings::{
    DbConnection, Message, User,
    user_table::UserTableAccess,
    message_table::MessageTableAccess,
    send_message_reducer::send_message as SendMessageReducer,
    set_name_reducer::set_name as SetNameReducer,
};

/// Global connection state
static CONNECTION: OnceLock<Arc<RwLock<Option<DbConnection>>>> = OnceLock::new();

fn get_connection_state() -> &'static Arc<RwLock<Option<DbConnection>>> {
    CONNECTION.get_or_init(|| Arc::new(RwLock::new(None)))
}

/// User data for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserData {
    pub identity: String,
    pub name: Option<String>,
    pub online: bool,
}

impl From<&User> for UserData {
    fn from(user: &User) -> Self {
        Self {
            identity: user.identity.to_hex().to_string(),
            name: user.name.clone(),
            online: user.online,
        }
    }
}

/// Message data for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageData {
    pub id: u64,
    pub sender: String,
    pub content: String,
    pub sent_at: u64,
}

impl From<&Message> for MessageData {
    fn from(msg: &Message) -> Self {
        Self {
            id: msg.id,
            sender: msg.sender.to_hex().to_string(),
            content: msg.content.clone(),
            sent_at: msg.sent_at.to_micros_since_unix_epoch() as u64,
        }
    }
}

/// Connect to SpacetimeDB
#[tauri::command]
pub async fn stdb_connect(host: String, db_name: String) -> Result<String, String> {
    let conn_state = get_connection_state();
    
    // Check if already connected
    {
        let guard = conn_state.read().await;
        if guard.is_some() {
            return Err("Already connected".to_string());
        }
    }

    let connection = DbConnection::builder()
        .with_uri(&host)
        .with_database_name(&db_name)
        .on_connect(|ctx: &DbConnection, identity: Identity, _token: &str| {
            log::info!("Connected to SpacetimeDB with identity: {}", identity.to_hex());
            
            // Subscribe to all tables
            ctx.subscription_builder()
                .subscribe(["SELECT * FROM user", "SELECT * FROM message"]);
        })
        .on_connect_error(|_ctx: &crate::module_bindings::ErrorContext, err| {
            log::error!("Connection error: {:?}", err);
        })
        .on_disconnect(|_ctx: &crate::module_bindings::ErrorContext, err: Option<spacetimedb_sdk::Error>| {
            if let Some(e) = err {
                log::error!("Disconnected with error: {:?}", e);
            } else {
                log::info!("Disconnected normally");
            }
        })
        .build()
        .map_err(|e| format!("Failed to connect: {:?}", e))?;

    // Start background thread to process messages
    connection.run_threaded();

    let identity: String = connection.try_identity()
        .map(|id: Identity| id.to_hex().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // Store connection
    {
        let mut guard = conn_state.write().await;
        *guard = Some(connection);
    }

    Ok(identity)
}

/// Disconnect from SpacetimeDB
#[tauri::command]
pub async fn stdb_disconnect() -> Result<(), String> {
    let conn_state = get_connection_state();
    let mut guard = conn_state.write().await;
    
    if let Some(conn) = guard.take() {
        conn.disconnect().map_err(|e| format!("Disconnect error: {:?}", e))?;
    }
    
    Ok(())
}

/// Check connection status
#[tauri::command]
pub async fn stdb_is_connected() -> bool {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    guard.as_ref().map(|c| c.is_active()).unwrap_or(false)
}

/// Get current user identity
#[tauri::command]
pub async fn stdb_get_identity() -> Result<String, String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    guard.as_ref()
        .and_then(|conn| conn.try_identity())
        .map(|id| id.to_hex().to_string())
        .ok_or_else(|| "Not connected".to_string())
}

/// Get all users from local cache
#[tauri::command]
pub async fn stdb_get_users() -> Result<Vec<UserData>, String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    let conn = guard.as_ref().ok_or("Not connected")?;
    
    let users: Vec<UserData> = conn.db.user()
        .iter()
        .map(|u| UserData::from(&u))
        .collect();
    
    Ok(users)
}

/// Get online users from local cache
#[tauri::command]
pub async fn stdb_get_online_users() -> Result<Vec<UserData>, String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    let conn = guard.as_ref().ok_or("Not connected")?;
    
    let users: Vec<UserData> = conn.db.user()
        .iter()
        .filter(|u| u.online)
        .map(|u| UserData::from(&u))
        .collect();
    
    Ok(users)
}

/// Get all messages from local cache
#[tauri::command]
pub async fn stdb_get_messages() -> Result<Vec<MessageData>, String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    let conn = guard.as_ref().ok_or("Not connected")?;
    
    let messages: Vec<MessageData> = conn.db.message()
        .iter()
        .map(|m| MessageData::from(&m))
        .collect();
    
    Ok(messages)
}

/// Set current user's name
#[tauri::command]
pub async fn stdb_set_name(name: String) -> Result<(), String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    let conn = guard.as_ref().ok_or("Not connected")?;
    
    SetNameReducer::set_name(&conn.reducers, name)
        .map_err(|e| format!("Failed to set name: {:?}", e))?;
    
    Ok(())
}

/// Send a message
#[tauri::command]
pub async fn stdb_send_message(content: String) -> Result<(), String> {
    let conn_state = get_connection_state();
    let guard = conn_state.read().await;
    
    let conn = guard.as_ref().ok_or("Not connected")?;
    
    SendMessageReducer::send_message(&conn.reducers, content)
        .map_err(|e| format!("Failed to send message: {:?}", e))?;
    
    Ok(())
}
