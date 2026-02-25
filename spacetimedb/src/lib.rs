use spacetimedb::{reducer, table, Identity, ReducerContext, Table, Timestamp};

/// User table - stores connected users
#[derive(Clone)]
#[table(accessor = user, public)]
pub struct User {
    #[primary_key]
    pub identity: Identity,
    pub name: Option<String>,
    pub online: bool,
    pub created_at: Timestamp,
}

/// Message table - stores chat/activity messages
#[table(accessor = message, public)]
pub struct Message {
    #[primary_key]
    #[auto_inc]
    pub id: u64,
    pub sender: Identity,
    pub content: String,
    pub sent_at: Timestamp,
}

/// Called when a client connects
#[reducer(client_connected)]
pub fn identity_connected(ctx: &ReducerContext) {
    match ctx.db.user().identity().find(ctx.sender()) {
        Some(user) => {
            // User exists, update online status
            let mut updated_user = user.clone();
            updated_user.online = true;
            ctx.db.user().identity().update(updated_user);
            log::info!("User reconnected: {:?}", ctx.sender());
        }
        None => {
            // New user
            ctx.db.user().insert(User {
                identity: ctx.sender(),
                name: None,
                online: true,
                created_at: ctx.timestamp,
            });
            log::info!("New user connected: {:?}", ctx.sender());
        }
    }
}

/// Called when a client disconnected
#[reducer(client_disconnected)]
pub fn identity_disconnected(ctx: &ReducerContext) {
    if let Some(user) = ctx.db.user().identity().find(ctx.sender()) {
        let mut updated_user = user.clone();
        updated_user.online = false;
        ctx.db.user().identity().update(updated_user);
        log::info!("User disconnected: {:?}", ctx.sender());
    }
}

/// Set the current user's display name
#[reducer]
pub fn set_name(ctx: &ReducerContext, name: String) {
    let name = name.trim();
    if name.is_empty() {
        log::warn!("Name cannot be empty");
        return;
    }

    if let Some(user) = ctx.db.user().identity().find(ctx.sender()) {
        let mut updated_user = user.clone();
        updated_user.name = Some(name.to_string());
        ctx.db.user().identity().update(updated_user);
        log::info!("User {:?} set name to: {}", ctx.sender(), name);
    } else {
        log::warn!("User not found: {:?}", ctx.sender());
    }
}

/// Send a message
#[reducer]
pub fn send_message(ctx: &ReducerContext, content: String) {
    let content = content.trim();
    if content.is_empty() {
        log::warn!("Message cannot be empty");
        return;
    }

    ctx.db.message().insert(Message {
        id: 0, // auto-incremented
        sender: ctx.sender(),
        content: content.to_string(),
        sent_at: ctx.timestamp,
    });

    log::info!("Message sent by {:?}", ctx.sender());
}
