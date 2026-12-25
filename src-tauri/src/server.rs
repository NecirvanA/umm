use crate::game::{generate_room_code, GameRoom, GameSettings, TeamId};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot, Mutex, RwLock};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

pub struct RoomHandle {
    pub room: GameRoom,
    pub clients: HashMap<String, mpsc::UnboundedSender<String>>,
}

impl RoomHandle {
    fn broadcast(&self) {
        for (player_id, tx) in &self.clients {
            let view = self.room.view_for_player(player_id);
            let msg = ServerMessage::State { room: view };
            if let Ok(json) = serde_json::to_string(&msg) {
                let _ = tx.send(json);
            }
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub rooms: Arc<RwLock<HashMap<String, RoomHandle>>>,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    pub running: bool,
    pub port: u16,
    pub local_ips: Vec<String>,
    pub urls: Vec<String>,
    pub version: &'static str,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMessage {
    CreateRoom {
        name: String,
        #[serde(rename = "preferredTeam")]
        preferred_team: Option<TeamId>,
        #[serde(rename = "sessionToken")]
        session_token: Option<String>,
    },
    JoinRoom {
        code: String,
        name: String,
        #[serde(rename = "preferredTeam")]
        preferred_team: Option<TeamId>,
        #[serde(rename = "sessionToken")]
        session_token: Option<String>,
    },
    SetTeam {
        team: TeamId,
        #[serde(rename = "targetId")]
        target_id: Option<String>,
    },
    AutoBalance,
    UpdateSettings {
        settings: GameSettings,
    },
    KickPlayer {
        #[serde(rename = "targetId")]
        target_id: String,
    },
    StartGame {
        #[serde(rename = "quickRandom", default)]
        quick_random: bool,
    },
    ToggleDraftPick {
        #[serde(rename = "ruleId")]
        rule_id: String,
    },
    LockDraft,
    SkipDraftRemaining,
    RerollDescriber,
    StartTurn,
    MarkCorrect,
    SkipCard,
    RingBell,
    UndoLast,
    EndTurn,
    NextTurn,
    ReturnToLobby,
    Chat {
        text: String,
    },
    Ping,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMessage {
    Joined {
        code: String,
        #[serde(rename = "playerId")]
        player_id: String,
        #[serde(rename = "sessionToken")]
        session_token: String,
    },
    State {
        room: crate::game::RoomView,
    },
    Error {
        message: String,
    },
    Pong,
}

pub fn get_local_ipv4_addresses() -> Vec<String> {
    let mut ips = Vec::new();
    if let Ok(ifas) = local_ip_address::list_afinet_netifas() {
        for (_name, ip) in ifas {
            if let std::net::IpAddr::V4(v4) = ip {
                if v4.is_loopback() || v4.is_unspecified() || v4.is_link_local() {
                    continue;
                }
                let s = v4.to_string();
                if !ips.contains(&s) {
                    ips.push(s);
                }
            }
        }
    }
    ips.sort_by_key(|ip| {
        if ip.starts_with("192.168.") {
            0
        } else if ip.starts_with("10.") {
            1
        } else if ip.starts_with("100.") {
            // Tailscale / CGNAT VPN range
            2
        } else {
            3
        }
    });
    ips
}

pub fn build_server_info(port: u16, running: bool) -> ServerInfo {
    let local_ips = get_local_ipv4_addresses();
    let urls = local_ips
        .iter()
        .map(|ip| format!("http://{}:{}", ip, port))
        .collect();
    ServerInfo {
        running,
        port,
        local_ips,
        urls,
        version: env!("CARGO_PKG_VERSION"),
    }
}

async fn api_info(State(state): State<AppState>) -> Json<ServerInfo> {
    Json(build_server_info(state.port, true))
}

async fn api_health() -> &'static str {
    "ok"
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

fn send_json(tx: &mpsc::UnboundedSender<String>, msg: &ServerMessage) {
    if let Ok(s) = serde_json::to_string(msg) {
        let _ = tx.send(s);
    }
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    let writer_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    let mut joined: Option<(String, String)> = None; // (room_code, player_id)

    while let Some(Ok(incoming)) = receiver.next().await {
        let text = match incoming {
            Message::Text(t) => t,
            Message::Close(_) => break,
            _ => continue,
        };

        let parsed: ClientMessage = match serde_json::from_str(&text) {
            Ok(m) => m,
            Err(e) => {
                send_json(
                    &tx,
                    &ServerMessage::Error {
                        message: format!("Invalid message: {}", e),
                    },
                );
                continue;
            }
        };

        match parsed {
            ClientMessage::Ping => {
                send_json(&tx, &ServerMessage::Pong);
            }
            ClientMessage::CreateRoom {
                name,
                preferred_team,
                session_token,
            } => {
                // Leave previous room if any
                if let Some((old_code, old_pid)) = joined.take() {
                    leave_room(&state, &old_code, &old_pid).await;
                }

                let mut rooms = state.rooms.write().await;
                let mut code = generate_room_code();
                while rooms.contains_key(&code) {
                    code = generate_room_code();
                }

                let mut room = GameRoom::new(code.clone());
                match room.join_player(name, preferred_team, session_token) {
                    Ok((player_id, token)) => {
                        let mut handle = RoomHandle {
                            room,
                            clients: HashMap::new(),
                        };
                        handle.clients.insert(player_id.clone(), tx.clone());
                        send_json(
                            &tx,
                            &ServerMessage::Joined {
                                code: code.clone(),
                                player_id: player_id.clone(),
                                session_token: token,
                            },
                        );
                        handle.broadcast();
                        rooms.insert(code.clone(), handle);
                        joined = Some((code, player_id));
                    }
                    Err(err) => {
                        send_json(&tx, &ServerMessage::Error { message: err });
                    }
                }
            }
            ClientMessage::JoinRoom {
                code,
                name,
                preferred_team,
                session_token,
            } => {
                let norm_code = code.trim().to_uppercase();
                if let Some((old_code, old_pid)) = joined.take() {
                    leave_room(&state, &old_code, &old_pid).await;
                }

                let mut rooms = state.rooms.write().await;
                let Some(handle) = rooms.get_mut(&norm_code) else {
                    send_json(
                        &tx,
                        &ServerMessage::Error {
                            message: format!("Room '{}' not found.", norm_code),
                        },
                    );
                    continue;
                };

                match handle
                    .room
                    .join_player(name, preferred_team, session_token)
                {
                    Ok((player_id, token)) => {
                        handle.clients.insert(player_id.clone(), tx.clone());
                        send_json(
                            &tx,
                            &ServerMessage::Joined {
                                code: norm_code.clone(),
                                player_id: player_id.clone(),
                                session_token: token,
                            },
                        );
                        handle.broadcast();
                        joined = Some((norm_code, player_id));
                    }
                    Err(err) => {
                        send_json(&tx, &ServerMessage::Error { message: err });
                    }
                }
            }
            action => {
                let Some((ref code, ref player_id)) = joined else {
                    send_json(
                        &tx,
                        &ServerMessage::Error {
                            message: "Join or create a room first.".to_string(),
                        },
                    );
                    continue;
                };

                let mut rooms = state.rooms.write().await;
                let Some(handle) = rooms.get_mut(code) else {
                    send_json(
                        &tx,
                        &ServerMessage::Error {
                            message: "Room no longer exists.".to_string(),
                        },
                    );
                    continue;
                };

                let mut kicked_id: Option<String> = None;
                let res = match action {
                    ClientMessage::SetTeam { team, target_id } => {
                        handle.room.set_team(player_id, target_id.as_deref(), team)
                    }
                    ClientMessage::AutoBalance => handle.room.auto_balance(player_id),
                    ClientMessage::UpdateSettings { settings } => {
                        handle.room.update_settings(player_id, settings)
                    }
                    ClientMessage::KickPlayer { target_id } => {
                        let r = handle.room.kick_player(player_id, &target_id);
                        if r.is_ok() {
                            kicked_id = Some(target_id);
                        }
                        r
                    }
                    ClientMessage::StartGame { quick_random } => {
                        handle.room.start_rule_draft(player_id, quick_random)
                    }
                    ClientMessage::ToggleDraftPick { rule_id } => {
                        handle.room.toggle_draft_pick(player_id, &rule_id)
                    }
                    ClientMessage::LockDraft => handle.room.lock_draft(player_id),
                    ClientMessage::SkipDraftRemaining => {
                        handle.room.skip_draft_remaining(player_id)
                    }
                    ClientMessage::RerollDescriber => handle.room.reroll_describer(player_id),
                    ClientMessage::StartTurn => handle.room.start_turn(player_id),
                    ClientMessage::MarkCorrect => handle.room.mark_correct(player_id),
                    ClientMessage::SkipCard => handle.room.skip_card(player_id),
                    ClientMessage::RingBell => handle.room.ring_bell(player_id),
                    ClientMessage::UndoLast => handle.room.undo_last(player_id),
                    ClientMessage::EndTurn => handle.room.end_turn(Some(player_id)),
                    ClientMessage::NextTurn => handle.room.next_turn(player_id),
                    ClientMessage::ReturnToLobby => handle.room.return_to_lobby(player_id),
                    ClientMessage::Chat { text } => handle.room.send_chat(player_id, text),
                    _ => Ok(()),
                };

                if let Some(kid) = kicked_id {
                    if let Some(ktx) = handle.clients.remove(&kid) {
                        send_json(
                            &ktx,
                            &ServerMessage::Error {
                                message: "You were removed from the room by the host.".to_string(),
                            },
                        );
                    }
                }

                match res {
                    Ok(()) => handle.broadcast(),
                    Err(err) => send_json(&tx, &ServerMessage::Error { message: err }),
                }
            }
        }
    }

    if let Some((code, player_id)) = joined {
        leave_room(&state, &code, &player_id).await;
    }

    writer_task.abort();
}

async fn leave_room(state: &AppState, code: &str, player_id: &str) {
    let mut rooms = state.rooms.write().await;
    let remove_room = if let Some(handle) = rooms.get_mut(code) {
        handle.clients.remove(player_id);
        handle.room.disconnect_player(player_id);
        handle.broadcast();
        handle.clients.is_empty() && handle.room.players.iter().all(|p| !p.connected)
    } else {
        false
    };
    if remove_room {
        rooms.remove(code);
    }
}

pub fn build_router(state: AppState, static_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/api/info", get(api_info))
        .route("/api/health", get(api_health))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state);

    if let Some(dir) = static_dir {
        if dir.exists() && dir.join("index.html").exists() {
            let index = dir.join("index.html");
            let serve = ServeDir::new(dir).not_found_service(ServeFile::new(index));
            return api.fallback_service(serve);
        }
    }

    api
}

pub struct ServerHandle {
    pub info: ServerInfo,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl ServerHandle {
    pub fn stop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

pub struct ManagedServer(pub Mutex<Option<ServerHandle>>);

impl Default for ManagedServer {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

pub async fn start_embedded_server(
    preferred_port: u16,
    static_dir: Option<PathBuf>,
) -> Result<ServerHandle, String> {
    let bind_addr = SocketAddr::from(([0, 0, 0, 0], preferred_port));
    let listener = match tokio::net::TcpListener::bind(bind_addr).await {
        Ok(l) => l,
        Err(_) => {
            // Fall back to any open port if preferred port is busy
            tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], 0)))
                .await
                .map_err(|e| format!("Failed to bind server socket: {}", e))?
        }
    };

    let actual_port = listener
        .local_addr()
        .map_err(|e| format!("Failed to read bound address: {}", e))?
        .port();

    let state = AppState {
        rooms: Arc::new(RwLock::new(HashMap::new())),
        port: actual_port,
    };

    let ticker_rooms = state.rooms.clone();
    let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();

    let ticker_task = tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(200));
        loop {
            interval.tick().await;
            let mut rooms = ticker_rooms.write().await;
            for handle in rooms.values_mut() {
                if handle.room.tick() {
                    handle.broadcast();
                }
            }
        }
    });

    let app = build_router(state, static_dir);

    tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = shutdown_rx.await;
            })
            .await;
        ticker_task.abort();
    });

    Ok(ServerHandle {
        info: build_server_info(actual_port, true),
        shutdown_tx: Some(shutdown_tx),
    })
}

pub async fn run_standalone_server(port: u16, static_dir: Option<PathBuf>) -> Result<(), String> {
    let bind_addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .map_err(|e| format!("Failed to bind {}: {}", bind_addr, e))?;

    let state = AppState {
        rooms: Arc::new(RwLock::new(HashMap::new())),
        port,
    };

    let ticker_rooms = state.rooms.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(200));
        loop {
            interval.tick().await;
            let mut rooms = ticker_rooms.write().await;
            for handle in rooms.values_mut() {
                if handle.room.tick() {
                    handle.broadcast();
                }
            }
        }
    });

    let info = build_server_info(port, true);
    println!("Can't Say Umm! server listening on 0.0.0.0:{}", port);
    for url in &info.urls {
        println!("  LAN / Browser URL: {}", url);
    }
    if let Some(ref d) = static_dir {
        println!("  Serving static files from: {}", d.display());
    }

    let app = build_router(state, static_dir);
    axum::serve(listener, app)
        .await
        .map_err(|e| format!("Server error: {}", e))
}
