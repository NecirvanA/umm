use crate::game::{
    generate_room_code, now_ms, ClientIdentity, GameRoom, GameSettings, Phase, TeamId,
};
use axum::{
    extract::{
        connect_info::ConnectInfo,
        ws::{Message, WebSocket, WebSocketUpgrade},
        Request, State,
    },
    http::{header, HeaderMap, HeaderValue},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use tokio::sync::{mpsc, oneshot, Mutex, RwLock};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

const DEVICE_COOKIE_NAME: &str = "umm_did";

#[derive(Clone)]
struct CookieId(String);

enum Outbound {
    Text(String),
    Close,
}

pub struct ClientConn {
    pub conn_id: u64,
    pub tx: mpsc::UnboundedSender<Outbound>,
}

pub struct RoomHandle {
    pub room: GameRoom,
    pub clients: HashMap<String, ClientConn>,
    pub is_public: bool,
}

impl RoomHandle {
    fn broadcast(&self) {
        for (player_id, conn) in &self.clients {
            let mut view = self.room.view_for_player(player_id);
            view.is_public = self.is_public;
            let msg = ServerMessage::State { room: view };
            if let Ok(json) = serde_json::to_string(&msg) {
                let _ = conn.tx.send(Outbound::Text(json));
            }
        }
    }
}

fn find_public_room_code(rooms: &HashMap<String, RoomHandle>) -> Option<String> {
    rooms
        .iter()
        .find(|(_, handle)| {
            handle.is_public && handle.room.phase == Phase::Lobby && !handle.room.settings.lock_room
        })
        .map(|(code, _)| code.clone())
}

#[derive(Clone)]
pub struct AppState {
    pub rooms: Arc<RwLock<HashMap<String, RoomHandle>>>,
    pub join_attempts: Arc<Mutex<HashMap<String, Vec<u64>>>>,
    pub next_conn_id: Arc<AtomicU64>,
    pub port: u16,
}

impl AppState {
    pub fn new(port: u16) -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
            join_attempts: Arc::new(Mutex::new(HashMap::new())),
            next_conn_id: Arc::new(AtomicU64::new(1)),
            port,
        }
    }

    async fn check_join_rate_limit(&self, ip: &str) -> Result<(), String> {
        const WINDOW_MS: u64 = 30_000;
        const MAX_ATTEMPTS: usize = 12;
        let now = now_ms();
        let mut map = self.join_attempts.lock().await;
        // Periodically prune stale keys
        if map.len() > 256 {
            map.retain(|_, ts| {
                ts.retain(|&t| now.saturating_sub(t) < WINDOW_MS);
                !ts.is_empty()
            });
        }
        let entries = map.entry(ip.to_string()).or_default();
        entries.retain(|&t| now.saturating_sub(t) < WINDOW_MS);
        if entries.len() >= MAX_ATTEMPTS {
            return Err("Too many join attempts. Please wait a moment and try again.".to_string());
        }
        entries.push(now);
        Ok(())
    }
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
        #[serde(rename = "deviceId", default)]
        device_id: Option<String>,
        #[serde(default)]
        fingerprint: Option<String>,
    },
    JoinRoom {
        code: String,
        name: String,
        #[serde(rename = "preferredTeam")]
        preferred_team: Option<TeamId>,
        #[serde(rename = "sessionToken")]
        session_token: Option<String>,
        #[serde(rename = "deviceId", default)]
        device_id: Option<String>,
        #[serde(default)]
        fingerprint: Option<String>,
    },
    FindPublicGame {
        name: String,
        #[serde(rename = "sessionToken")]
        session_token: Option<String>,
        #[serde(rename = "deviceId", default)]
        device_id: Option<String>,
        #[serde(default)]
        fingerprint: Option<String>,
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
    RenamePlayer {
        #[serde(rename = "targetId")]
        target_id: String,
        name: String,
    },
    KickPlayer {
        #[serde(rename = "targetId")]
        target_id: String,
    },
    ClearBans,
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
    Kicked {
        message: String,
    },
    Replaced {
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

fn parse_cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    for val in headers.get_all(header::COOKIE).iter() {
        if let Ok(raw) = val.to_str() {
            for part in raw.split(';') {
                let mut kv = part.trim().splitn(2, '=');
                if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
                    if k.trim() == name {
                        let trimmed = v.trim();
                        if !trimmed.is_empty() && trimmed.len() <= 128 {
                            return Some(trimmed.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

async fn device_cookie_middleware(mut req: Request, next: Next) -> Response {
    let existing = parse_cookie_value(req.headers(), DEVICE_COOKIE_NAME)
        .filter(|v| Uuid::parse_str(v).is_ok());

    let (cookie_id, needs_set) = match existing {
        Some(v) => (v, false),
        None => (Uuid::new_v4().to_string(), true),
    };

    req.extensions_mut().insert(CookieId(cookie_id.clone()));

    let mut resp = next.run(req).await;
    if needs_set {
        let cookie_val = format!(
            "{}={}; Path=/; Max-Age=31536000; HttpOnly; SameSite=Lax",
            DEVICE_COOKIE_NAME, cookie_id
        );
        if let Ok(hv) = HeaderValue::from_str(&cookie_val) {
            resp.headers_mut().append(header::SET_COOKIE, hv);
        }
    }
    resp
}

fn normalize_ip(ip: IpAddr) -> String {
    match ip {
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                v4.to_string()
            } else {
                v6.to_string()
            }
        }
        IpAddr::V4(v4) => v4.to_string(),
    }
}

fn is_trusted_proxy(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                v4.is_loopback() || v4.is_private() || v4.is_link_local()
            } else {
                v6.is_loopback() || v6.is_unique_local()
            }
        }
    }
}

fn extract_client_ip(headers: &HeaderMap, peer: SocketAddr) -> String {
    if is_trusted_proxy(peer.ip()) {
        for hdr in [
            "cf-connecting-ip",
            "fly-client-ip",
            "true-client-ip",
            "x-real-ip",
        ] {
            if let Some(v) = headers.get(hdr).and_then(|h| h.to_str().ok()) {
                if let Ok(ip) = v.trim().parse::<IpAddr>() {
                    return normalize_ip(ip);
                }
            }
        }
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|h| h.to_str().ok()) {
            if let Some(first) = xff.split(',').next() {
                if let Ok(ip) = first.trim().parse::<IpAddr>() {
                    return normalize_ip(ip);
                }
            }
        }
    }
    normalize_ip(peer.ip())
}

async fn api_info(State(state): State<AppState>) -> Json<ServerInfo> {
    Json(build_server_info(state.port, true))
}

async fn api_health() -> &'static str {
    "ok"
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    ConnectInfo(peer_addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    req_ext: axum::extract::Extension<CookieId>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let client_ip = extract_client_ip(&headers, peer_addr);
    let cookie_id = req_ext.0 .0.clone();
    ws.on_upgrade(move |socket| handle_socket(socket, state, client_ip, cookie_id))
}

fn send_json(tx: &mpsc::UnboundedSender<Outbound>, msg: &ServerMessage) {
    if let Ok(s) = serde_json::to_string(msg) {
        let _ = tx.send(Outbound::Text(s));
    }
}

async fn handle_socket(
    socket: WebSocket,
    state: AppState,
    client_ip: String,
    cookie_id: String,
) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Outbound>();
    let conn_id = state.next_conn_id.fetch_add(1, Ordering::Relaxed);

    let writer_task = tokio::spawn(async move {
        while let Some(out) = rx.recv().await {
            match out {
                Outbound::Text(msg) => {
                    if sender.send(Message::Text(msg)).await.is_err() {
                        break;
                    }
                }
                Outbound::Close => {
                    let _ = sender.send(Message::Close(None)).await;
                    break;
                }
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
                device_id,
                fingerprint,
            } => {
                if let Err(err) = state.check_join_rate_limit(&client_ip).await {
                    send_json(&tx, &ServerMessage::Error { message: err });
                    continue;
                }

                // Leave previous room if any
                if let Some((old_code, old_pid)) = joined.take() {
                    leave_room(&state, &old_code, &old_pid, conn_id).await;
                }

                let mut rooms = state.rooms.write().await;
                let mut code = generate_room_code();
                while rooms.contains_key(&code) {
                    code = generate_room_code();
                }

                let mut room = GameRoom::new(code.clone());
                let identity = ClientIdentity {
                    session_token,
                    device_id,
                    cookie_id: Some(cookie_id.clone()),
                    fingerprint,
                    client_ip: Some(client_ip.clone()),
                };
                match room.join_player(name, preferred_team, identity) {
                    Ok((player_id, token, _)) => {
                        let mut handle = RoomHandle {
                            room,
                            clients: HashMap::new(),
                            is_public: false,
                        };
                        handle.clients.insert(
                            player_id.clone(),
                            ClientConn {
                                conn_id,
                                tx: tx.clone(),
                            },
                        );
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
                device_id,
                fingerprint,
            } => {
                if let Err(err) = state.check_join_rate_limit(&client_ip).await {
                    send_json(&tx, &ServerMessage::Error { message: err });
                    continue;
                }

                let norm_code = code.trim().to_uppercase();
                if let Some((old_code, old_pid)) = joined.take() {
                    leave_room(&state, &old_code, &old_pid, conn_id).await;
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

                let identity = ClientIdentity {
                    session_token,
                    device_id,
                    cookie_id: Some(cookie_id.clone()),
                    fingerprint,
                    client_ip: Some(client_ip.clone()),
                };

                match handle.room.join_player(name, preferred_team, identity) {
                    Ok((player_id, token, _reconnected)) => {
                        // Replace any previous live socket for this same player cleanly
                        if let Some(old_conn) = handle.clients.insert(
                            player_id.clone(),
                            ClientConn {
                                conn_id,
                                tx: tx.clone(),
                            },
                        ) {
                            if old_conn.conn_id != conn_id {
                                send_json(
                                    &old_conn.tx,
                                    &ServerMessage::Replaced {
                                        message: "Your session was opened in another tab or window.".to_string(),
                                    },
                                );
                                let _ = old_conn.tx.send(Outbound::Close);
                            }
                        }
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
            ClientMessage::FindPublicGame {
                name,
                session_token,
                device_id,
                fingerprint,
            } => {
                if let Err(err) = state.check_join_rate_limit(&client_ip).await {
                    send_json(&tx, &ServerMessage::Error { message: err });
                    continue;
                }

                if let Some((old_code, old_pid)) = joined.take() {
                    leave_room(&state, &old_code, &old_pid, conn_id).await;
                }

                let identity = ClientIdentity {
                    session_token,
                    device_id,
                    cookie_id: Some(cookie_id.clone()),
                    fingerprint,
                    client_ip: Some(client_ip.clone()),
                };
                let mut rooms = state.rooms.write().await;
                if let Some(code) = find_public_room_code(&rooms) {
                    let Some(handle) = rooms.get_mut(&code) else {
                        send_json(
                            &tx,
                            &ServerMessage::Error {
                                message: "That public lobby is no longer available.".to_string(),
                            },
                        );
                        continue;
                    };
                    match handle.room.join_player(name, None, identity) {
                        Ok((player_id, token, _)) => {
                            if let Some(old_conn) = handle.clients.insert(
                                player_id.clone(),
                                ClientConn {
                                    conn_id,
                                    tx: tx.clone(),
                                },
                            ) {
                                if old_conn.conn_id != conn_id {
                                    send_json(
                                        &old_conn.tx,
                                        &ServerMessage::Replaced {
                                            message:
                                                "Your session was opened in another tab or window."
                                                    .to_string(),
                                        },
                                    );
                                    let _ = old_conn.tx.send(Outbound::Close);
                                }
                            }
                            send_json(
                                &tx,
                                &ServerMessage::Joined {
                                    code: code.clone(),
                                    player_id: player_id.clone(),
                                    session_token: token,
                                },
                            );
                            handle.broadcast();
                            joined = Some((code, player_id));
                        }
                        Err(err) => {
                            send_json(&tx, &ServerMessage::Error { message: err });
                        }
                    }
                } else {
                    let mut code = generate_room_code();
                    while rooms.contains_key(&code) {
                        code = generate_room_code();
                    }
                    let mut room = GameRoom::new(code.clone());
                    room.settings.allow_same_ip = true;
                    match room.join_player(name, None, identity) {
                        Ok((player_id, token, _)) => {
                            let mut handle = RoomHandle {
                                room,
                                clients: HashMap::new(),
                                is_public: true,
                            };
                            handle.clients.insert(
                                player_id.clone(),
                                ClientConn {
                                    conn_id,
                                    tx: tx.clone(),
                                },
                            );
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
                    ClientMessage::RenamePlayer { target_id, name } => {
                        handle.room.rename_player(player_id, &target_id, name)
                    }
                    ClientMessage::KickPlayer { target_id } => {
                        let r = handle.room.kick_player(player_id, &target_id);
                        if r.is_ok() {
                            kicked_id = Some(target_id);
                        }
                        r
                    }
                    ClientMessage::ClearBans => handle.room.clear_bans(player_id),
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
                    if let Some(kconn) = handle.clients.remove(&kid) {
                        send_json(
                            &kconn.tx,
                            &ServerMessage::Kicked {
                                message: "You were removed from the room by the host.".to_string(),
                            },
                        );
                        let _ = kconn.tx.send(Outbound::Close);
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
        leave_room(&state, &code, &player_id, conn_id).await;
    }

    writer_task.abort();
}

async fn leave_room(state: &AppState, code: &str, player_id: &str, conn_id: u64) {
    let mut rooms = state.rooms.write().await;
    let remove_room = if let Some(handle) = rooms.get_mut(code) {
        let is_current = handle
            .clients
            .get(player_id)
            .map(|c| c.conn_id == conn_id)
            .unwrap_or(false);
        if is_current {
            handle.clients.remove(player_id);
            handle.room.disconnect_player(player_id);
            handle.broadcast();
        }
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

    let router = if let Some(dir) = static_dir {
        if dir.exists() && dir.join("index.html").exists() {
            let index = dir.join("index.html");
            let serve = ServeDir::new(dir).not_found_service(ServeFile::new(index));
            api.fallback_service(serve)
        } else {
            api
        }
    } else {
        api
    };

    router.layer(middleware::from_fn(device_cookie_middleware))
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

    let state = AppState::new(actual_port);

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
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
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

    let state = AppState::new(port);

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
    println!("Cue Clash server listening on 0.0.0.0:{}", port);
    for url in &info.urls {
        println!("  LAN / Browser URL: {}", url);
    }
    if let Some(ref d) = static_dir {
        println!("  Serving static files from: {}", d.display());
    }

    let app = build_router(state, static_dir);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
        .await
        .map_err(|e| format!("Server error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room_handle(is_public: bool) -> RoomHandle {
        RoomHandle {
            room: GameRoom::new("ABCD".to_string()),
            clients: HashMap::new(),
            is_public,
        }
    }

    #[test]
    fn matchmaking_only_selects_open_public_lobbies() {
        let mut rooms = HashMap::new();
        rooms.insert("PRIV".to_string(), room_handle(false));

        let mut locked = room_handle(true);
        locked.room.settings.lock_room = true;
        rooms.insert("LOCK".to_string(), locked);

        let mut playing = room_handle(true);
        playing.room.phase = Phase::TurnActive;
        rooms.insert("PLAY".to_string(), playing);

        rooms.insert("OPEN".to_string(), room_handle(true));

        assert_eq!(find_public_room_code(&rooms).as_deref(), Some("OPEN"));
    }
}
