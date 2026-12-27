use crate::cards::{all_rule_cards, RuleCard, ADJECTIVES, NOUNS};
use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum TeamId {
    Pink,
    Slate,
}

impl TeamId {
    pub fn other(self) -> Self {
        match self {
            TeamId::Pink => TeamId::Slate,
            TeamId::Slate => TeamId::Pink,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TeamId::Pink => "Comet Team",
            TeamId::Slate => "Orbit Team",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Lobby,
    RuleDraft,
    TurnReady,
    TurnActive,
    TurnSummary,
    GameOver,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSettings {
    pub turn_seconds: u32,
    pub board_length: u32,
    pub opponents_see_card: bool,
    pub finish_round: bool,
    pub bell_cooldown_ms: u64,
    #[serde(default)]
    pub allow_same_ip: bool,
    #[serde(default)]
    pub lock_room: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            turn_seconds: 45,
            board_length: 20,
            opponents_see_card: true,
            finish_round: false,
            bell_cooldown_ms: 1400,
            allow_same_ip: false,
            lock_room: false,
        }
    }
}

impl GameSettings {
    pub fn yellow_spaces(&self) -> Vec<u32> {
        let len = self.board_length.max(8);
        vec![len / 4, (len * 2) / 4, (len * 3) / 4]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CardPair {
    pub a: String,
    pub b: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStats {
    pub correct_guesses: u32,
    pub bells_rung: u32,
    pub umms_caught: u32,
    pub turns_described: u32,
    pub skips: u32,
}

fn is_invisible_or_control(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'
                | '\u{1160}'
                | '\u{17B4}'
                | '\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
        )
}

pub fn clean_display_name(raw: &str) -> String {
    let stripped: String = raw
        .chars()
        .map(|c| if is_invisible_or_control(c) { ' ' } else { c })
        .collect();
    stripped
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(24)
        .collect()
}

pub fn normalize_name(name: &str) -> String {
    clean_display_name(name).to_lowercase()
}

fn clean_id(opt: Option<String>, max_len: usize) -> Option<String> {
    let s = opt?.trim().to_string();
    if s.is_empty() || s.len() > max_len {
        return None;
    }
    Some(s)
}

#[derive(Debug, Clone, Default)]
pub struct ClientIdentity {
    pub session_token: Option<String>,
    pub device_id: Option<String>,
    pub cookie_id: Option<String>,
    pub fingerprint: Option<String>,
    pub client_ip: Option<String>,
}

impl ClientIdentity {
    pub fn sanitized(self) -> Self {
        Self {
            session_token: clean_id(self.session_token, 128),
            device_id: clean_id(self.device_id, 128),
            cookie_id: clean_id(self.cookie_id, 128),
            fingerprint: clean_id(self.fingerprint, 128),
            client_ip: clean_id(self.client_ip, 64),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BannedIdentity {
    pub session_token: String,
    pub device_id: Option<String>,
    pub cookie_id: Option<String>,
    pub fingerprint: Option<String>,
    pub client_ip: Option<String>,
}

impl BannedIdentity {
    fn matches(&self, id: &ClientIdentity, strict: bool) -> bool {
        if let Some(ref t) = id.session_token {
            if t == &self.session_token {
                return true;
            }
        }
        if let (Some(ref a), Some(ref b)) = (&id.cookie_id, &self.cookie_id) {
            if a == b {
                return true;
            }
        }
        if let (Some(ref a), Some(ref b)) = (&id.device_id, &self.device_id) {
            if a == b {
                return true;
            }
        }
        if strict {
            if let (Some(ref a), Some(ref b)) = (&id.client_ip, &self.client_ip) {
                if a == b {
                    return true;
                }
            }
            if let (Some(ref a), Some(ref b)) = (&id.fingerprint, &self.fingerprint) {
                if a == b {
                    return true;
                }
            }
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub team: TeamId,
    pub connected: bool,
    pub is_host: bool,
    pub session_token: String,
    pub device_id: Option<String>,
    pub cookie_id: Option<String>,
    pub fingerprint: Option<String>,
    pub client_ip: Option<String>,
    pub stats: PlayerStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicPlayer {
    pub id: String,
    pub name: String,
    pub team: TeamId,
    pub connected: bool,
    pub is_host: bool,
    pub stats: PlayerStats,
}

impl From<&Player> for PublicPlayer {
    fn from(p: &Player) -> Self {
        Self {
            id: p.id.clone(),
            name: p.name.clone(),
            team: p.team,
            connected: p.connected,
            is_host: p.is_host,
            stats: p.stats.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TeamState {
    pub score: u32,
    pub draft_options: Vec<RuleCard>,
    pub draft_picks: Vec<String>,
    pub draft_locked: bool,
    pub assigned_rules: Vec<RuleCard>,
    pub unlocked_rule_count: usize,
    pub next_describer_idx: usize,
}

impl Default for TeamState {
    fn default() -> Self {
        Self {
            score: 0,
            draft_options: Vec::new(),
            draft_picks: Vec::new(),
            draft_locked: false,
            assigned_rules: Vec::new(),
            unlocked_rule_count: 0,
            next_describer_idx: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnLogEntry {
    pub id: u64,
    pub kind: String, // "guessed" | "skipped" | "bell" | "rule_unlocked" | "info"
    pub text: String,
    pub pair: Option<CardPair>,
    pub actor_name: Option<String>,
    pub team: Option<TeamId>,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: u64,
    pub sender_name: String,
    pub team: TeamId,
    pub text: String,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEvent {
    pub id: u64,
    pub kind: String, // "bell" | "correct" | "skip" | "rule_unlocked" | "turn_start" | "turn_end" | "winner" | "undo"
    pub title: String,
    pub subtitle: Option<String>,
    pub team: Option<TeamId>,
    pub rule: Option<RuleCard>,
}

#[derive(Debug, Clone)]
enum UndoAction {
    Correct { team: TeamId, describer_id: String, prev_unlocked: usize },
    Bell { bell_team: TeamId, ringer_id: String, describer_id: String, prev_unlocked: usize },
}

pub struct GameRoom {
    pub code: String,
    pub phase: Phase,
    pub settings: GameSettings,
    pub players: Vec<Player>,
    pub banned: Vec<BannedIdentity>,
    pub teams: HashMap<TeamId, TeamState>,
    pub active_team: TeamId,
    pub current_describer_id: Option<String>,
    pub round_number: u32,
    pub turn_deadline_ms: Option<u64>,
    pub last_broadcast_secs: Option<u32>,
    pub current_pair: Option<CardPair>,
    pub adj_deck: Vec<String>,
    pub noun_deck: Vec<String>,
    pub turn_log: Vec<TurnLogEntry>,
    pub chat: Vec<ChatMessage>,
    pub last_event: Option<GameEvent>,
    pub next_seq: u64,
    pub last_bell_ms: u64,
    last_undo: Option<UndoAction>,
    pub winner: Option<TeamId>,
    pub turns_played_in_round: u32,
    pub pending_finish_round_winner: bool,
    pub cards_guessed_this_turn: u32,
    pub bells_this_turn: u32,
    pub skips_this_turn: u32,
    pub rules_unlocked_this_turn: Vec<RuleCard>,
}

impl GameRoom {
    pub fn new(code: String) -> Self {
        let mut teams = HashMap::new();
        teams.insert(TeamId::Pink, TeamState::default());
        teams.insert(TeamId::Slate, TeamState::default());

        let mut room = Self {
            code,
            phase: Phase::Lobby,
            settings: GameSettings::default(),
            players: Vec::new(),
            banned: Vec::new(),
            teams,
            active_team: TeamId::Pink,
            current_describer_id: None,
            round_number: 0,
            turn_deadline_ms: None,
            last_broadcast_secs: None,
            current_pair: None,
            adj_deck: Vec::new(),
            noun_deck: Vec::new(),
            turn_log: Vec::new(),
            chat: Vec::new(),
            last_event: None,
            next_seq: 1,
            last_bell_ms: 0,
            last_undo: None,
            winner: None,
            turns_played_in_round: 0,
            pending_finish_round_winner: false,
            cards_guessed_this_turn: 0,
            bells_this_turn: 0,
            skips_this_turn: 0,
            rules_unlocked_this_turn: Vec::new(),
        };
        room.refill_decks();
        room
    }

    fn next_id(&mut self) -> u64 {
        let id = self.next_seq;
        self.next_seq += 1;
        id
    }

    fn emit_event(
        &mut self,
        kind: &str,
        title: String,
        subtitle: Option<String>,
        team: Option<TeamId>,
        rule: Option<RuleCard>,
    ) {
        let id = self.next_id();
        self.last_event = Some(GameEvent {
            id,
            kind: kind.to_string(),
            title,
            subtitle,
            team,
            rule,
        });
    }

    fn refill_decks(&mut self) {
        let mut rng = rand::thread_rng();
        if self.adj_deck.is_empty() {
            self.adj_deck = ADJECTIVES.iter().map(|s| s.to_string()).collect();
            self.adj_deck.shuffle(&mut rng);
        }
        if self.noun_deck.is_empty() {
            self.noun_deck = NOUNS.iter().map(|s| s.to_string()).collect();
            self.noun_deck.shuffle(&mut rng);
        }
    }

    fn draw_pair(&mut self) -> CardPair {
        self.refill_decks();
        let a = self.adj_deck.pop().unwrap_or_else(|| "Mystery".to_string());
        let b = self.noun_deck.pop().unwrap_or_else(|| "Llama".to_string());
        CardPair { a, b }
    }

    pub fn join_player(
        &mut self,
        name: String,
        preferred_team: Option<TeamId>,
        identity: ClientIdentity,
    ) -> Result<(String, String, bool), String> {
        let clean_name = clean_display_name(&name);
        if clean_name.is_empty() {
            return Err("Please enter a display name.".to_string());
        }
        let id_info = identity.sanitized();
        let strict = !self.settings.allow_same_ip;

        // 1. Reconnect existing player by session token (never overwrite host-assigned name!)
        if let Some(ref token) = id_info.session_token {
            if let Some(player) = self.players.iter_mut().find(|p| &p.session_token == token) {
                if let (Some(ref existing), Some(ref incoming)) = (&player.cookie_id, &id_info.cookie_id) {
                    if existing != incoming {
                        return Err("This session belongs to another browser.".to_string());
                    }
                }
                if let (Some(ref existing), Some(ref incoming)) = (&player.device_id, &id_info.device_id) {
                    if existing != incoming {
                        return Err("This session belongs to another device.".to_string());
                    }
                }
                player.connected = true;
                if player.cookie_id.is_none() {
                    player.cookie_id = id_info.cookie_id.clone();
                }
                if player.device_id.is_none() {
                    player.device_id = id_info.device_id.clone();
                }
                if player.fingerprint.is_none() {
                    player.fingerprint = id_info.fingerprint.clone();
                }
                if id_info.client_ip.is_some() {
                    player.client_ip = id_info.client_ip.clone();
                }
                return Ok((player.id.clone(), player.session_token.clone(), true));
            }
        }

        // 2. Enforce kick bans
        if self.banned.iter().any(|b| b.matches(&id_info, strict)) {
            return Err("You were removed from this room by the host and cannot rejoin.".to_string());
        }

        // 3. Reclaim a disconnected seat by strong device identity (HttpOnly cookie or persistent device ID)
        if let Some(player) = self.players.iter_mut().find(|p| {
            !p.connected
                && ((id_info.cookie_id.is_some() && p.cookie_id == id_info.cookie_id)
                    || (id_info.device_id.is_some() && p.device_id == id_info.device_id))
        }) {
            player.connected = true;
            if player.cookie_id.is_none() {
                player.cookie_id = id_info.cookie_id.clone();
            }
            if player.device_id.is_none() {
                player.device_id = id_info.device_id.clone();
            }
            if player.fingerprint.is_none() {
                player.fingerprint = id_info.fingerprint.clone();
            }
            if id_info.client_ip.is_some() {
                player.client_ip = id_info.client_ip.clone();
            }
            return Ok((player.id.clone(), player.session_token.clone(), true));
        }

        // 4. Respect host room lock for brand-new players
        if self.settings.lock_room {
            return Err("This room is locked by the host.".to_string());
        }

        // 5. Block duplicate joins from the same browser, device, or (in strict mode) network / fingerprint
        if let Some(existing) = self.players.iter().find(|p| {
            id_info.cookie_id.is_some() && p.cookie_id == id_info.cookie_id
        }) {
            return Err(format!(
                "You are already in this room as '{}'.",
                existing.name
            ));
        }
        if let Some(existing) = self.players.iter().find(|p| {
            id_info.device_id.is_some() && p.device_id == id_info.device_id
        }) {
            return Err(format!(
                "You are already in this room as '{}'.",
                existing.name
            ));
        }
        if strict {
            if let Some(existing) = self.players.iter().find(|p| {
                id_info.client_ip.is_some() && p.client_ip == id_info.client_ip
            }) {
                return Err(format!(
                    "Another player ('{}') is already in this room from your network. Ask the host to enable 'Allow Same Wi-Fi' if you're sharing a connection.",
                    existing.name
                ));
            }
            if let Some(existing) = self.players.iter().find(|p| {
                id_info.fingerprint.is_some() && p.fingerprint == id_info.fingerprint
            }) {
                return Err(format!(
                    "This device is already in this room as '{}'. Ask the host to enable 'Allow Same Wi-Fi' if this is a different person.",
                    existing.name
                ));
            }
        }

        // 6. Block duplicate normalized names (case-insensitive, invisible chars stripped)
        let norm_new = normalize_name(&clean_name);
        if self
            .players
            .iter()
            .any(|p| normalize_name(&p.name) == norm_new)
        {
            return Err(format!(
                "The name '{}' is already taken in this room. Pick another name.",
                clean_name
            ));
        }

        let pink_count = self.players.iter().filter(|p| p.team == TeamId::Pink).count();
        let slate_count = self.players.iter().filter(|p| p.team == TeamId::Slate).count();
        let team = preferred_team.unwrap_or(if pink_count <= slate_count {
            TeamId::Pink
        } else {
            TeamId::Slate
        });

        let is_host = self.players.is_empty();
        let id = Uuid::new_v4().to_string();
        let token = Uuid::new_v4().to_string();

        self.players.push(Player {
            id: id.clone(),
            name: clean_name,
            team,
            connected: true,
            is_host,
            session_token: token.clone(),
            device_id: id_info.device_id,
            cookie_id: id_info.cookie_id,
            fingerprint: id_info.fingerprint,
            client_ip: id_info.client_ip,
            stats: PlayerStats::default(),
        });

        Ok((id, token, false))
    }

    pub fn disconnect_player(&mut self, player_id: &str) {
        let was_host = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .map(|p| p.is_host)
            .unwrap_or(false);

        if let Some(player) = self.players.iter_mut().find(|p| p.id == player_id) {
            player.connected = false;
            player.is_host = false;
        }

        // Promote a connected player to host if the host left
        if was_host {
            if let Some(next_host) = self.players.iter_mut().find(|p| p.connected) {
                next_host.is_host = true;
            } else if let Some(first) = self.players.first_mut() {
                first.is_host = true;
            }
        }
    }

    pub fn is_host(&self, player_id: &str) -> bool {
        self.players
            .iter()
            .find(|p| p.id == player_id)
            .map(|p| p.is_host)
            .unwrap_or(false)
    }

    pub fn set_team(&mut self, actor_id: &str, target_id: Option<&str>, team: TeamId) -> Result<(), String> {
        let actual_target = target_id.unwrap_or(actor_id);
        if actual_target != actor_id && !self.is_host(actor_id) {
            return Err("Only the host can move other players.".to_string());
        }
        if self.phase != Phase::Lobby {
            return Err("Teams can only be changed in the lobby.".to_string());
        }
        let player = self
            .players
            .iter_mut()
            .find(|p| p.id == actual_target)
            .ok_or_else(|| "Player not found.".to_string())?;
        player.team = team;
        Ok(())
    }

    pub fn auto_balance(&mut self, actor_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can balance teams.".to_string());
        }
        if self.phase != Phase::Lobby {
            return Err("Teams can only be balanced in the lobby.".to_string());
        }
        let mut rng = rand::thread_rng();
        let mut indices: Vec<usize> = (0..self.players.len()).collect();
        indices.shuffle(&mut rng);
        for (pos, idx) in indices.into_iter().enumerate() {
            self.players[idx].team = if pos % 2 == 0 {
                TeamId::Pink
            } else {
                TeamId::Slate
            };
        }
        Ok(())
    }

    pub fn update_settings(&mut self, actor_id: &str, settings: GameSettings) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can update settings.".to_string());
        }
        if self.phase != Phase::Lobby {
            return Err("Settings can only be changed in the lobby.".to_string());
        }
        self.settings.turn_seconds = settings.turn_seconds.clamp(15, 180);
        self.settings.board_length = settings.board_length.clamp(8, 40);
        self.settings.opponents_see_card = settings.opponents_see_card;
        self.settings.finish_round = settings.finish_round;
        self.settings.bell_cooldown_ms = settings.bell_cooldown_ms.clamp(500, 4000);
        self.settings.allow_same_ip = settings.allow_same_ip;
        self.settings.lock_room = settings.lock_room;
        Ok(())
    }

    pub fn rename_player(
        &mut self,
        actor_id: &str,
        target_id: &str,
        new_name: String,
    ) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can change player names.".to_string());
        }
        let cleaned = clean_display_name(&new_name);
        if cleaned.is_empty() {
            return Err("Name cannot be empty.".to_string());
        }
        let norm_new = normalize_name(&cleaned);
        if self
            .players
            .iter()
            .any(|p| p.id != target_id && normalize_name(&p.name) == norm_new)
        {
            return Err(format!(
                "The name '{}' is already taken in this room.",
                cleaned
            ));
        }
        let player = self
            .players
            .iter_mut()
            .find(|p| p.id == target_id)
            .ok_or_else(|| "Player not found.".to_string())?;
        let old_name = player.name.clone();
        player.name = cleaned.clone();
        let team = player.team;
        if old_name != cleaned && self.phase != Phase::Lobby {
            self.log_entry(
                "info",
                format!("Host renamed {} to {}.", old_name, cleaned),
                None,
                None,
                Some(team),
            );
        }
        self.emit_event(
            "info",
            format!("{} is now {}", old_name, cleaned),
            None,
            Some(team),
            None,
        );
        Ok(())
    }

    pub fn kick_player(&mut self, actor_id: &str, target_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can kick players.".to_string());
        }
        if actor_id == target_id {
            return Err("You cannot kick yourself.".to_string());
        }
        if let Some(pos) = self.players.iter().position(|p| p.id == target_id) {
            let kicked = self.players.remove(pos);
            self.banned.push(BannedIdentity {
                session_token: kicked.session_token,
                device_id: kicked.device_id,
                cookie_id: kicked.cookie_id,
                fingerprint: kicked.fingerprint,
                client_ip: kicked.client_ip,
            });
            Ok(())
        } else {
            Err("Player not found.".to_string())
        }
    }

    pub fn clear_bans(&mut self, actor_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can clear bans.".to_string());
        }
        self.banned.clear();
        Ok(())
    }

    fn ensure_two_teams(&self) -> Result<(), String> {
        let pink = self.players.iter().filter(|p| p.team == TeamId::Pink && p.connected).count();
        let slate = self.players.iter().filter(|p| p.team == TeamId::Slate && p.connected).count();
        if pink == 0 || slate == 0 {
            return Err("Each team needs at least 1 connected player to start!".to_string());
        }
        Ok(())
    }

    pub fn start_rule_draft(&mut self, actor_id: &str, quick_random: bool) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can start the game.".to_string());
        }
        self.ensure_two_teams()?;

        // Reset scores and stats
        for p in &mut self.players {
            p.stats = PlayerStats::default();
        }
        self.teams.insert(TeamId::Pink, TeamState::default());
        self.teams.insert(TeamId::Slate, TeamState::default());
        self.winner = None;
        self.pending_finish_round_winner = false;
        self.round_number = 0;
        self.turns_played_in_round = 0;
        self.turn_log.clear();
        self.chat.clear();
        self.last_undo = None;
        self.adj_deck.clear();
        self.noun_deck.clear();
        self.refill_decks();

        let mut rules = all_rule_cards();
        rules.shuffle(&mut rand::thread_rng());
        let pink_options: Vec<RuleCard> = rules.drain(0..6).collect();
        let slate_options: Vec<RuleCard> = rules.drain(0..6).collect();

        if let Some(t) = self.teams.get_mut(&TeamId::Pink) {
            t.draft_options = pink_options;
        }
        if let Some(t) = self.teams.get_mut(&TeamId::Slate) {
            t.draft_options = slate_options;
        }

        if quick_random {
            let pink_picks: Vec<String> = self.teams[&TeamId::Pink]
                .draft_options
                .iter()
                .take(3)
                .map(|r| r.id.clone())
                .collect();
            let slate_picks: Vec<String> = self.teams[&TeamId::Slate]
                .draft_options
                .iter()
                .take(3)
                .map(|r| r.id.clone())
                .collect();
            self.teams.get_mut(&TeamId::Pink).unwrap().draft_picks = pink_picks;
            self.teams.get_mut(&TeamId::Pink).unwrap().draft_locked = true;
            self.teams.get_mut(&TeamId::Slate).unwrap().draft_picks = slate_picks;
            self.teams.get_mut(&TeamId::Slate).unwrap().draft_locked = true;
            self.finalize_rule_draft();
        } else {
            self.phase = Phase::RuleDraft;
            self.emit_event(
                "info",
                "Pick 3 Sabotage Rules!".to_string(),
                Some("Choose 3 evil rule cards to plant on the other team's yellow spaces.".to_string()),
                None,
                None,
            );
        }
        Ok(())
    }

    pub fn toggle_draft_pick(&mut self, actor_id: &str, rule_id: &str) -> Result<(), String> {
        if self.phase != Phase::RuleDraft {
            return Err("Not currently drafting rules.".to_string());
        }
        let team_id = self
            .players
            .iter()
            .find(|p| p.id == actor_id)
            .map(|p| p.team)
            .ok_or_else(|| "Player not found.".to_string())?;

        let team = self.teams.get_mut(&team_id).unwrap();
        if team.draft_locked {
            return Err("Your team has already locked in!".to_string());
        }
        if !team.draft_options.iter().any(|r| r.id == rule_id) {
            return Err("Invalid rule card.".to_string());
        }

        if let Some(pos) = team.draft_picks.iter().position(|id| id == rule_id) {
            team.draft_picks.remove(pos);
        } else if team.draft_picks.len() < 3 {
            team.draft_picks.push(rule_id.to_string());
        } else {
            return Err("You can only pick 3 rule cards. Unselect one first!".to_string());
        }
        Ok(())
    }

    pub fn lock_draft(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::RuleDraft {
            return Err("Not currently drafting rules.".to_string());
        }
        let team_id = self
            .players
            .iter()
            .find(|p| p.id == actor_id)
            .map(|p| p.team)
            .ok_or_else(|| "Player not found.".to_string())?;

        let team = self.teams.get_mut(&team_id).unwrap();
        if team.draft_picks.len() != 3 {
            return Err("Pick exactly 3 rule cards before locking in!".to_string());
        }
        team.draft_locked = true;

        let both_locked =
            self.teams[&TeamId::Pink].draft_locked && self.teams[&TeamId::Slate].draft_locked;
        if both_locked {
            self.finalize_rule_draft();
        }
        Ok(())
    }

    pub fn skip_draft_remaining(&mut self, actor_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can auto-fill rule picks.".to_string());
        }
        if self.phase != Phase::RuleDraft {
            return Err("Not currently drafting rules.".to_string());
        }
        for tid in [TeamId::Pink, TeamId::Slate] {
            let team = self.teams.get_mut(&tid).unwrap();
            let option_ids: Vec<String> = team.draft_options.iter().map(|r| r.id.clone()).collect();
            for id in option_ids {
                if team.draft_picks.len() >= 3 {
                    break;
                }
                if !team.draft_picks.contains(&id) {
                    team.draft_picks.push(id);
                }
            }
            team.draft_locked = true;
        }
        self.finalize_rule_draft();
        Ok(())
    }

    fn finalize_rule_draft(&mut self) {
        let mut rng = rand::thread_rng();
        let pink_chosen: Vec<RuleCard> = {
            let t = &self.teams[&TeamId::Pink];
            let mut v: Vec<RuleCard> = t
                .draft_options
                .iter()
                .filter(|r| t.draft_picks.contains(&r.id))
                .cloned()
                .collect();
            v.shuffle(&mut rng);
            v
        };
        let slate_chosen: Vec<RuleCard> = {
            let t = &self.teams[&TeamId::Slate];
            let mut v: Vec<RuleCard> = t
                .draft_options
                .iter()
                .filter(|r| t.draft_picks.contains(&r.id))
                .cloned()
                .collect();
            v.shuffle(&mut rng);
            v
        };

        // Pink's picks sabotage Slate; Slate's picks sabotage Pink!
        self.teams.get_mut(&TeamId::Slate).unwrap().assigned_rules = pink_chosen;
        self.teams.get_mut(&TeamId::Pink).unwrap().assigned_rules = slate_chosen;

        let starter = if rand::thread_rng().gen_bool(0.5) {
            TeamId::Pink
        } else {
            TeamId::Slate
        };
        self.active_team = starter;
        self.round_number = 1;
        self.turns_played_in_round = 0;
        self.prepare_next_turn(starter);
    }

    fn pick_describer(&mut self, team: TeamId) -> Option<String> {
        let members: Vec<String> = self
            .players
            .iter()
            .filter(|p| p.team == team && p.connected)
            .map(|p| p.id.clone())
            .collect();
        let fallback_members: Vec<String> = self
            .players
            .iter()
            .filter(|p| p.team == team)
            .map(|p| p.id.clone())
            .collect();
        let pool = if !members.is_empty() {
            members
        } else {
            fallback_members
        };
        if pool.is_empty() {
            return None;
        }
        let state = self.teams.get_mut(&team).unwrap();
        let idx = state.next_describer_idx % pool.len();
        state.next_describer_idx = (idx + 1) % pool.len();
        Some(pool[idx].clone())
    }

    fn prepare_next_turn(&mut self, team: TeamId) {
        self.active_team = team;
        self.current_describer_id = self.pick_describer(team);
        self.current_pair = None;
        self.turn_deadline_ms = None;
        self.last_broadcast_secs = None;
        self.turn_log.clear();
        self.last_undo = None;
        self.cards_guessed_this_turn = 0;
        self.bells_this_turn = 0;
        self.skips_this_turn = 0;
        self.rules_unlocked_this_turn.clear();
        self.phase = Phase::TurnReady;

        let desc_name = self.describer_name().unwrap_or_else(|| "Player".to_string());
        self.emit_event(
            "info",
            format!("{} is up!", team.label()),
            Some(format!("{} is describing next.", desc_name)),
            Some(team),
            None,
        );
    }

    fn describer_name(&self) -> Option<String> {
        let did = self.current_describer_id.as_ref()?;
        self.players.iter().find(|p| &p.id == did).map(|p| p.name.clone())
    }

    pub fn reroll_describer(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnReady {
            return Err("Can only switch describer before the turn starts.".to_string());
        }
        let actor_team = self
            .players
            .iter()
            .find(|p| p.id == actor_id)
            .map(|p| p.team)
            .ok_or_else(|| "Player not found.".to_string())?;
        if actor_team != self.active_team && !self.is_host(actor_id) {
            return Err("Only the active team or host can swap the describer.".to_string());
        }
        self.current_describer_id = self.pick_describer(self.active_team);
        Ok(())
    }

    pub fn start_turn(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnReady {
            return Err("Turn is not ready to start.".to_string());
        }
        let is_describer = self.current_describer_id.as_deref() == Some(actor_id);
        let is_host = self.is_host(actor_id);
        if !is_describer && !is_host {
            return Err("Only the describer or host can start the timer.".to_string());
        }

        if let Some(did) = self.current_describer_id.clone() {
            if let Some(p) = self.players.iter_mut().find(|p| p.id == did) {
                p.stats.turns_described += 1;
            }
        }

        self.phase = Phase::TurnActive;
        self.current_pair = Some(self.draw_pair());
        self.turn_deadline_ms = Some(now_ms() + (self.settings.turn_seconds as u64) * 1000);
        self.last_broadcast_secs = Some(self.settings.turn_seconds);
        self.last_bell_ms = 0;

        let desc_name = self.describer_name().unwrap_or_else(|| "Describer".to_string());
        self.emit_event(
            "turn_start",
            "Clock's running! Don't say 'umm' or 'uh'!".to_string(),
            Some(format!("{} is describing!", desc_name)),
            Some(self.active_team),
            None,
        );
        Ok(())
    }

    fn check_unlock_rules(&mut self, team: TeamId) -> Vec<RuleCard> {
        let yellow = self.settings.yellow_spaces();
        let score = self.teams[&team].score;
        let should_be_unlocked = yellow.iter().filter(|&&space| score >= space).count();
        let state = self.teams.get_mut(&team).unwrap();
        let mut newly_unlocked = Vec::new();
        while state.unlocked_rule_count < should_be_unlocked
            && state.unlocked_rule_count < state.assigned_rules.len()
        {
            let rule = state.assigned_rules[state.unlocked_rule_count].clone();
            state.unlocked_rule_count += 1;
            newly_unlocked.push(rule);
        }
        newly_unlocked
    }

    fn check_win_condition(&mut self) -> bool {
        let target = self.settings.board_length;
        let pink = self.teams[&TeamId::Pink].score;
        let slate = self.teams[&TeamId::Slate].score;

        if pink < target && slate < target {
            return false;
        }

        if self.settings.finish_round && self.turns_played_in_round % 2 == 0 {
            self.pending_finish_round_winner = true;
            return false;
        }

        if pink >= target || slate >= target {
            if pink == slate && self.settings.finish_round {
                return false; // Sudden death!
            }
            let winner = if pink > slate {
                TeamId::Pink
            } else if slate > pink {
                TeamId::Slate
            } else {
                self.active_team
            };
            self.winner = Some(winner);
            self.phase = Phase::GameOver;
            self.turn_deadline_ms = None;
            self.emit_event(
                "winner",
                format!("{} WINS!", winner.label()),
                Some(format!("Final score: {} – {}", pink, slate)),
                Some(winner),
                None,
            );
            return true;
        }
        false
    }

    fn log_entry(
        &mut self,
        kind: &str,
        text: String,
        pair: Option<CardPair>,
        actor_name: Option<String>,
        team: Option<TeamId>,
    ) {
        let id = self.next_id();
        self.turn_log.push(TurnLogEntry {
            id,
            kind: kind.to_string(),
            text,
            pair,
            actor_name,
            team,
            timestamp_ms: now_ms(),
        });
    }

    pub fn mark_correct(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnActive {
            return Err("No active turn.".to_string());
        }
        let is_describer = self.current_describer_id.as_deref() == Some(actor_id);
        let is_host = self.is_host(actor_id);
        if !is_describer && !is_host {
            return Err("Only the describer or host can mark a guess correct.".to_string());
        }

        let team = self.active_team;
        let pair = self.current_pair.take();
        let desc_id = self.current_describer_id.clone().unwrap_or_default();
        let desc_name = self.describer_name().unwrap_or_else(|| "Describer".to_string());

        let prev_unlocked = self.teams[&team].unlocked_rule_count;
        self.teams.get_mut(&team).unwrap().score =
            (self.teams[&team].score + 1).min(self.settings.board_length);
        self.cards_guessed_this_turn += 1;

        if let Some(p) = self.players.iter_mut().find(|p| p.id == desc_id) {
            p.stats.correct_guesses += 1;
        }

        self.last_undo = Some(UndoAction::Correct {
            team,
            describer_id: desc_id,
            prev_unlocked,
        });

        let phrase = pair
            .as_ref()
            .map(|p| format!("{} {}", p.a, p.b))
            .unwrap_or_else(|| "Card".to_string());
        self.log_entry("guessed", format!("Guessed: {}", phrase), pair, Some(desc_name), Some(team));

        let unlocked = self.check_unlock_rules(team);
        if let Some(first_rule) = unlocked.first().cloned() {
            for r in &unlocked {
                self.rules_unlocked_this_turn.push(r.clone());
                self.log_entry(
                    "rule_unlocked",
                    format!("{} unlocked rule: {}!", team.label(), r.title),
                    None,
                    None,
                    Some(team),
                );
            }
            self.emit_event(
                "rule_unlocked",
                format!("RULE UNLOCKED: {}", first_rule.title),
                Some(first_rule.description.clone()),
                Some(team),
                Some(first_rule),
            );
        } else {
            self.emit_event(
                "correct",
                format!("+1 {}!", team.label()),
                Some(phrase),
                Some(team),
                None,
            );
        }

        if self.check_win_condition() {
            return Ok(());
        }

        self.current_pair = Some(self.draw_pair());
        Ok(())
    }

    pub fn skip_card(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnActive {
            return Err("No active turn.".to_string());
        }
        let is_describer = self.current_describer_id.as_deref() == Some(actor_id);
        let is_host = self.is_host(actor_id);
        if !is_describer && !is_host {
            return Err("Only the describer or host can skip a card.".to_string());
        }

        let pair = self.current_pair.take();
        let desc_id = self.current_describer_id.clone().unwrap_or_default();
        let desc_name = self.describer_name().unwrap_or_else(|| "Describer".to_string());
        self.skips_this_turn += 1;

        if let Some(p) = self.players.iter_mut().find(|p| p.id == desc_id) {
            p.stats.skips += 1;
        }

        let phrase = pair
            .as_ref()
            .map(|p| format!("{} {}", p.a, p.b))
            .unwrap_or_else(|| "Card".to_string());
        self.log_entry("skipped", format!("Skipped: {}", phrase), pair, Some(desc_name), Some(self.active_team));

        self.emit_event(
            "skip",
            "Card Skipped".to_string(),
            Some("New combo drawn!".to_string()),
            Some(self.active_team),
            None,
        );

        self.current_pair = Some(self.draw_pair());
        Ok(())
    }

    pub fn ring_bell(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnActive {
            return Err("Bell only works during an active turn!".to_string());
        }
        let actor = self
            .players
            .iter()
            .find(|p| p.id == actor_id)
            .ok_or_else(|| "Player not found.".to_string())?;
        let ringer_team = actor.team;
        let ringer_name = actor.name.clone();

        if ringer_team == self.active_team {
            return Err("You can't ring the bell on your own team!".to_string());
        }

        let now = now_ms();
        if now.saturating_sub(self.last_bell_ms) < self.settings.bell_cooldown_ms {
            return Err("Bell is cooling down!".to_string());
        }
        self.last_bell_ms = now;

        let desc_id = self.current_describer_id.clone().unwrap_or_default();
        let desc_name = self.describer_name().unwrap_or_else(|| "Describer".to_string());
        let prev_unlocked = self.teams[&ringer_team].unlocked_rule_count;

        self.teams.get_mut(&ringer_team).unwrap().score =
            (self.teams[&ringer_team].score + 1).min(self.settings.board_length);
        self.bells_this_turn += 1;

        if let Some(p) = self.players.iter_mut().find(|p| p.id == actor_id) {
            p.stats.bells_rung += 1;
        }
        if let Some(p) = self.players.iter_mut().find(|p| p.id == desc_id) {
            p.stats.umms_caught += 1;
        }

        self.last_undo = Some(UndoAction::Bell {
            bell_team: ringer_team,
            ringer_id: actor_id.to_string(),
            describer_id: desc_id,
            prev_unlocked,
        });

        self.log_entry(
            "bell",
            format!("{} DINGED {}! (+1 {})", ringer_name, desc_name, ringer_team.label()),
            None,
            Some(ringer_name.clone()),
            Some(ringer_team),
        );

        let unlocked = self.check_unlock_rules(ringer_team);
        if let Some(first_rule) = unlocked.first().cloned() {
            for r in &unlocked {
                self.rules_unlocked_this_turn.push(r.clone());
                self.log_entry(
                    "rule_unlocked",
                    format!("{} unlocked rule: {}!", ringer_team.label(), r.title),
                    None,
                    None,
                    Some(ringer_team),
                );
            }
            self.emit_event(
                "bell",
                format!("DING! {} caught {}!", ringer_name, desc_name),
                Some(format!("Rule unlocked for {}: {}", ringer_team.label(), first_rule.title)),
                Some(ringer_team),
                Some(first_rule),
            );
        } else {
            self.emit_event(
                "bell",
                format!("DING! {} caught {}!", ringer_name, desc_name),
                Some(format!("+1 point for {}!", ringer_team.label())),
                Some(ringer_team),
                None,
            );
        }

        self.check_win_condition();
        Ok(())
    }

    pub fn undo_last(&mut self, actor_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can undo the last point.".to_string());
        }
        if self.phase != Phase::TurnActive && self.phase != Phase::TurnSummary {
            return Err("Nothing to undo right now.".to_string());
        }
        let undo = self
            .last_undo
            .take()
            .ok_or_else(|| "Nothing to undo.".to_string())?;

        match undo {
            UndoAction::Correct {
                team,
                describer_id,
                prev_unlocked,
            } => {
                let state = self.teams.get_mut(&team).unwrap();
                state.score = state.score.saturating_sub(1);
                state.unlocked_rule_count = prev_unlocked;
                self.cards_guessed_this_turn = self.cards_guessed_this_turn.saturating_sub(1);
                if let Some(p) = self.players.iter_mut().find(|p| p.id == describer_id) {
                    p.stats.correct_guesses = p.stats.correct_guesses.saturating_sub(1);
                }
                self.log_entry("info", "Host undid the last point.".to_string(), None, None, Some(team));
                self.emit_event("undo", "Point Undone".to_string(), Some("Score reverted by host.".to_string()), Some(team), None);
            }
            UndoAction::Bell {
                bell_team,
                ringer_id,
                describer_id,
                prev_unlocked,
            } => {
                let state = self.teams.get_mut(&bell_team).unwrap();
                state.score = state.score.saturating_sub(1);
                state.unlocked_rule_count = prev_unlocked;
                self.bells_this_turn = self.bells_this_turn.saturating_sub(1);
                if let Some(p) = self.players.iter_mut().find(|p| p.id == ringer_id) {
                    p.stats.bells_rung = p.stats.bells_rung.saturating_sub(1);
                }
                if let Some(p) = self.players.iter_mut().find(|p| p.id == describer_id) {
                    p.stats.umms_caught = p.stats.umms_caught.saturating_sub(1);
                }
                self.log_entry("info", "Host undid the last bell ding.".to_string(), None, None, Some(bell_team));
                self.emit_event("undo", "Bell Undone".to_string(), Some("Contested ding reverted by host.".to_string()), Some(bell_team), None);
            }
        }
        Ok(())
    }

    pub fn end_turn(&mut self, actor_id: Option<&str>) -> Result<(), String> {
        if self.phase != Phase::TurnActive {
            return Ok(());
        }
        if let Some(aid) = actor_id {
            if !self.is_host(aid) {
                return Err("Only the host can end the turn early.".to_string());
            }
        }

        self.turn_deadline_ms = None;
        self.last_broadcast_secs = None;
        self.current_pair = None;
        self.turns_played_in_round += 1;

        if self.pending_finish_round_winner || self.settings.finish_round {
            if self.turns_played_in_round % 2 == 0 {
                let target = self.settings.board_length;
                let pink = self.teams[&TeamId::Pink].score;
                let slate = self.teams[&TeamId::Slate].score;
                if (pink >= target || slate >= target) && pink != slate {
                    let winner = if pink > slate { TeamId::Pink } else { TeamId::Slate };
                    self.winner = Some(winner);
                    self.phase = Phase::GameOver;
                    self.emit_event(
                        "winner",
                        format!("{} WINS!", winner.label()),
                        Some(format!("Final score: {} – {}", pink, slate)),
                        Some(winner),
                        None,
                    );
                    return Ok(());
                }
            }
        }

        self.phase = Phase::TurnSummary;
        self.emit_event(
            "turn_end",
            "TIME'S UP!".to_string(),
            Some(format!(
                "{} guessed {} • {} ding(s)",
                self.active_team.label(),
                self.cards_guessed_this_turn,
                self.bells_this_turn
            )),
            Some(self.active_team),
            None,
        );
        Ok(())
    }

    pub fn next_turn(&mut self, actor_id: &str) -> Result<(), String> {
        if self.phase != Phase::TurnSummary {
            return Err("Not on turn summary screen.".to_string());
        }
        if !self.is_host(actor_id) && self.current_describer_id.as_deref() != Some(actor_id) {
            // Allow anyone on the upcoming team too for smooth party flow
            let actor_team = self.players.iter().find(|p| p.id == actor_id).map(|p| p.team);
            if actor_team != Some(self.active_team.other()) {
                return Err("Only the host or next team can advance.".to_string());
            }
        }
        if self.turns_played_in_round % 2 == 0 {
            self.round_number += 1;
        }
        let next_team = self.active_team.other();
        self.prepare_next_turn(next_team);
        Ok(())
    }

    pub fn return_to_lobby(&mut self, actor_id: &str) -> Result<(), String> {
        if !self.is_host(actor_id) {
            return Err("Only the host can return to the lobby.".to_string());
        }
        self.phase = Phase::Lobby;
        self.turn_deadline_ms = None;
        self.current_pair = None;
        self.winner = None;
        self.turn_log.clear();
        self.last_undo = None;
        self.emit_event("info", "Back to Lobby".to_string(), None, None, None);
        Ok(())
    }

    pub fn send_chat(&mut self, actor_id: &str, text: String) -> Result<(), String> {
        let clean = text.trim().chars().take(120).collect::<String>();
        if clean.is_empty() {
            return Ok(());
        }
        let player = self
            .players
            .iter()
            .find(|p| p.id == actor_id)
            .ok_or_else(|| "Player not found.".to_string())?;
        let name = player.name.clone();
        let team = player.team;
        let id = self.next_id();
        self.chat.push(ChatMessage {
            id,
            sender_name: name,
            team,
            text: clean,
            timestamp_ms: now_ms(),
        });
        if self.chat.len() > 40 {
            let excess = self.chat.len() - 40;
            self.chat.drain(0..excess);
        }
        Ok(())
    }

    /// Called periodically by the server task. Returns true if state changed and should be broadcast.
    pub fn tick(&mut self) -> bool {
        if self.phase != Phase::TurnActive {
            return false;
        }
        let Some(deadline) = self.turn_deadline_ms else {
            return false;
        };
        let now = now_ms();
        if now >= deadline {
            let _ = self.end_turn(None);
            return true;
        }
        let remaining = ((deadline - now) + 999) / 1000;
        let rem_u32 = remaining as u32;
        if self.last_broadcast_secs != Some(rem_u32) {
            self.last_broadcast_secs = Some(rem_u32);
            return true;
        }
        false
    }

    pub fn view_for_player(&self, viewer_id: &str) -> RoomView {
        let viewer = self.players.iter().find(|p| p.id == viewer_id);
        let viewer_team = viewer.map(|p| p.team).unwrap_or(TeamId::Pink);
        let is_describer = self.current_describer_id.as_deref() == Some(viewer_id);

        let can_see_card = match self.phase {
            Phase::TurnActive => {
                if is_describer {
                    true
                } else if viewer_team == self.active_team {
                    false // Guessers NEVER receive the secret card!
                } else {
                    self.settings.opponents_see_card
                }
            }
            _ => false,
        };

        let remaining_ms = self
            .turn_deadline_ms
            .map(|d| d.saturating_sub(now_ms()))
            .unwrap_or(0);

        let build_team_view = |tid: TeamId| -> TeamView {
            let t = &self.teams[&tid];
            let show_draft = self.phase == Phase::RuleDraft && viewer_team == tid;
            let unlocked_rules = t
                .assigned_rules
                .iter()
                .take(t.unlocked_rule_count)
                .cloned()
                .collect::<Vec<_>>();
            let locked_count = t.assigned_rules.len().saturating_sub(t.unlocked_rule_count);
            TeamView {
                id: tid,
                score: t.score,
                draft_options: if show_draft {
                    t.draft_options.clone()
                } else {
                    Vec::new()
                },
                draft_picks: if show_draft {
                    t.draft_picks.clone()
                } else {
                    Vec::new()
                },
                draft_pick_count: t.draft_picks.len(),
                draft_locked: t.draft_locked,
                unlocked_rules,
                locked_rule_count: locked_count,
            }
        };

        let role = match self.phase {
            Phase::TurnActive | Phase::TurnReady => {
                if is_describer {
                    "describer".to_string()
                } else if viewer_team == self.active_team {
                    "guesser".to_string()
                } else {
                    "bell".to_string()
                }
            }
            _ => "spectator".to_string(),
        };

        RoomView {
            code: self.code.clone(),
            is_public: false,
            phase: self.phase,
            settings: self.settings.clone(),
            yellow_spaces: self.settings.yellow_spaces(),
            you_id: viewer_id.to_string(),
            you_team: viewer_team,
            you_is_host: self.is_host(viewer_id),
            role,
            players: self.players.iter().map(PublicPlayer::from).collect(),
            pink: build_team_view(TeamId::Pink),
            slate: build_team_view(TeamId::Slate),
            active_team: self.active_team,
            current_describer_id: self.current_describer_id.clone(),
            round_number: self.round_number,
            remaining_ms,
            current_pair: if can_see_card {
                self.current_pair.clone()
            } else {
                None
            },
            has_hidden_card: self.phase == Phase::TurnActive && !can_see_card,
            turn_log: self.turn_log.clone(),
            chat: self.chat.clone(),
            last_event: self.last_event.clone(),
            can_undo: self.last_undo.is_some(),
            winner: self.winner,
            bell_cooldown_remaining_ms: self
                .last_bell_ms
                .saturating_add(self.settings.bell_cooldown_ms)
                .saturating_sub(now_ms()),
            banned_count: self.banned.len(),
            turn_summary: TurnSummaryView {
                cards_guessed: self.cards_guessed_this_turn,
                bells_rung: self.bells_this_turn,
                skips: self.skips_this_turn,
                rules_unlocked: self.rules_unlocked_this_turn.clone(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamView {
    pub id: TeamId,
    pub score: u32,
    pub draft_options: Vec<RuleCard>,
    pub draft_picks: Vec<String>,
    pub draft_pick_count: usize,
    pub draft_locked: bool,
    pub unlocked_rules: Vec<RuleCard>,
    pub locked_rule_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TurnSummaryView {
    pub cards_guessed: u32,
    pub bells_rung: u32,
    pub skips: u32,
    pub rules_unlocked: Vec<RuleCard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomView {
    pub code: String,
    pub is_public: bool,
    pub phase: Phase,
    pub settings: GameSettings,
    pub yellow_spaces: Vec<u32>,
    pub you_id: String,
    pub you_team: TeamId,
    pub you_is_host: bool,
    pub role: String, // "describer" | "guesser" | "bell" | "spectator"
    pub players: Vec<PublicPlayer>,
    pub pink: TeamView,
    pub slate: TeamView,
    pub active_team: TeamId,
    pub current_describer_id: Option<String>,
    pub round_number: u32,
    pub remaining_ms: u64,
    pub current_pair: Option<CardPair>,
    pub has_hidden_card: bool,
    pub turn_log: Vec<TurnLogEntry>,
    pub chat: Vec<ChatMessage>,
    pub last_event: Option<GameEvent>,
    pub can_undo: bool,
    pub winner: Option<TeamId>,
    pub bell_cooldown_remaining_ms: u64,
    pub banned_count: usize,
    pub turn_summary: TurnSummaryView,
}

pub fn generate_room_code() -> String {
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..4)
        .map(|_| {
            let idx = rng.gen_range(0..CHARS.len());
            CHARS[idx] as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(cookie: &str, device: &str, fp: &str, ip: &str) -> ClientIdentity {
        ClientIdentity {
            session_token: None,
            device_id: Some(device.to_string()),
            cookie_id: Some(cookie.to_string()),
            fingerprint: Some(fp.to_string()),
            client_ip: Some(ip.to_string()),
        }
    }

    #[test]
    fn hidden_cards_are_stripped_for_guessers_only() {
        let mut room = GameRoom::new("TEST".to_string());
        let (p1, _, _) = room
            .join_player("Alice".into(), Some(TeamId::Pink), ClientIdentity::default())
            .unwrap();
        let (p2, _, _) = room
            .join_player("Bob".into(), Some(TeamId::Pink), ClientIdentity::default())
            .unwrap();
        let (s1, _, _) = room
            .join_player("Cara".into(), Some(TeamId::Slate), ClientIdentity::default())
            .unwrap();

        room.start_rule_draft(&p1, true).unwrap();
        // Ensure Pink is active for predictable test
        room.active_team = TeamId::Pink;
        room.current_describer_id = Some(p1.clone());
        room.start_turn(&p1).unwrap();

        let desc_view = room.view_for_player(&p1);
        let guesser_view = room.view_for_player(&p2);
        let bell_view = room.view_for_player(&s1);

        assert!(desc_view.current_pair.is_some());
        assert_eq!(desc_view.role, "describer");
        assert!(guesser_view.current_pair.is_none());
        assert!(guesser_view.has_hidden_card);
        assert_eq!(guesser_view.role, "guesser");
        assert!(bell_view.current_pair.is_some());
        assert_eq!(bell_view.role, "bell");
    }

    #[test]
    fn crossing_yellow_space_unlocks_rule_card() {
        let mut room = GameRoom::new("TEST".to_string());
        let (p1, _, _) = room
            .join_player("Alice".into(), Some(TeamId::Pink), ClientIdentity::default())
            .unwrap();
        let (_s1, _, _) = room
            .join_player("Bob".into(), Some(TeamId::Slate), ClientIdentity::default())
            .unwrap();
        room.settings.board_length = 12; // yellow spaces: 3, 6, 9

        room.start_rule_draft(&p1, true).unwrap();
        room.active_team = TeamId::Pink;
        room.current_describer_id = Some(p1.clone());
        room.start_turn(&p1).unwrap();

        assert_eq!(room.teams[&TeamId::Pink].unlocked_rule_count, 0);
        room.mark_correct(&p1).unwrap();
        room.mark_correct(&p1).unwrap();
        assert_eq!(room.teams[&TeamId::Pink].unlocked_rule_count, 0);
        room.mark_correct(&p1).unwrap(); // score = 3 -> unlock 1st rule!
        assert_eq!(room.teams[&TeamId::Pink].unlocked_rule_count, 1);
    }

    #[test]
    fn bell_cooldown_and_undo_work() {
        let mut room = GameRoom::new("TEST".to_string());
        let (p1, _, _) = room
            .join_player("Alice".into(), Some(TeamId::Pink), ClientIdentity::default())
            .unwrap();
        let (s1, _, _) = room
            .join_player("Bob".into(), Some(TeamId::Slate), ClientIdentity::default())
            .unwrap();

        room.start_rule_draft(&p1, true).unwrap();
        room.active_team = TeamId::Pink;
        room.current_describer_id = Some(p1.clone());
        room.start_turn(&p1).unwrap();

        assert!(room.ring_bell(&p1).is_err(), "cannot bell own team");
        room.ring_bell(&s1).unwrap();
        assert_eq!(room.teams[&TeamId::Slate].score, 1);
        assert!(room.ring_bell(&s1).is_err(), "cooldown should reject rapid bell");

        room.undo_last(&p1).unwrap();
        assert_eq!(room.teams[&TeamId::Slate].score, 0);
    }

    #[test]
    fn reaching_board_length_wins_game() {
        let mut room = GameRoom::new("TEST".to_string());
        let (p1, _, _) = room
            .join_player("Alice".into(), Some(TeamId::Pink), ClientIdentity::default())
            .unwrap();
        let (_s1, _, _) = room
            .join_player("Bob".into(), Some(TeamId::Slate), ClientIdentity::default())
            .unwrap();
        room.settings.board_length = 8;

        room.start_rule_draft(&p1, true).unwrap();
        room.active_team = TeamId::Pink;
        room.current_describer_id = Some(p1.clone());
        room.start_turn(&p1).unwrap();

        for _ in 0..8 {
            room.mark_correct(&p1).unwrap();
        }
        assert_eq!(room.phase, Phase::GameOver);
        assert_eq!(room.winner, Some(TeamId::Pink));
    }

    #[test]
    fn blocks_duplicate_joins_by_cookie_device_ip_fp_and_name() {
        let mut room = GameRoom::new("TEST".to_string());
        room.join_player("Alice".into(), None, id("c1", "d1", "fp1", "1.1.1.1"))
            .unwrap();

        // Same cookie
        assert!(room
            .join_player("Eve".into(), None, id("c1", "d2", "fp2", "2.2.2.2"))
            .is_err());
        // Same device_id
        assert!(room
            .join_player("Eve".into(), None, id("c2", "d1", "fp2", "2.2.2.2"))
            .is_err());
        // Same IP (strict default)
        assert!(room
            .join_player("Eve".into(), None, id("c2", "d2", "fp2", "1.1.1.1"))
            .is_err());
        // Same fingerprint even on different IP (VPN + incognito)
        assert!(room
            .join_player("Eve".into(), None, id("c2", "d2", "fp1", "3.3.3.3"))
            .is_err());
        // Duplicate name (case + zero-width char trick)
        assert!(room
            .join_player("aLiCe\u{200B}".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .is_err());

        // Distinct person succeeds
        room.join_player("Bob".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .unwrap();
        assert_eq!(room.players.len(), 2);
    }

    #[test]
    fn allow_same_ip_permits_roommates_but_still_blocks_same_browser() {
        let mut room = GameRoom::new("TEST".to_string());
        let (host, _, _) = room
            .join_player("Alice".into(), None, id("c1", "d1", "fp1", "1.1.1.1"))
            .unwrap();
        let mut settings = room.settings.clone();
        settings.allow_same_ip = true;
        room.update_settings(&host, settings).unwrap();

        // Different browser/device on same Wi-Fi succeeds
        room.join_player("Bob".into(), None, id("c2", "d2", "fp2", "1.1.1.1"))
            .unwrap();
        // Same cookie still blocked
        assert!(room
            .join_player("Clone".into(), None, id("c1", "d9", "fp9", "1.1.1.1"))
            .is_err());
        // Same device_id still blocked
        assert!(room
            .join_player("Clone".into(), None, id("c9", "d1", "fp9", "1.1.1.1"))
            .is_err());
        // Duplicate name still blocked
        assert!(room
            .join_player("bob".into(), None, id("c3", "d3", "fp3", "1.1.1.1"))
            .is_err());
    }

    #[test]
    fn disconnect_reclaim_and_kick_ban_and_lock_room() {
        let mut room = GameRoom::new("TEST".to_string());
        let (host, _, _) = room
            .join_player("Alice".into(), None, id("c1", "d1", "fp1", "1.1.1.1"))
            .unwrap();
        let (bob, bob_tok, _) = room
            .join_player("Bob".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .unwrap();

        // Disconnect Bob and reclaim by cookie (even without session token)
        room.disconnect_player(&bob);
        let (reclaimed_id, reclaimed_tok, reconnected) = room
            .join_player("OtherName".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .unwrap();
        assert!(reconnected);
        assert_eq!(reclaimed_id, bob);
        assert_eq!(reclaimed_tok, bob_tok);
        assert_eq!(room.players[1].name, "Bob");

        // Lock room blocks brand-new players but lets existing player reconnect
        let mut settings = room.settings.clone();
        settings.lock_room = true;
        room.update_settings(&host, settings).unwrap();
        assert!(room
            .join_player("Cara".into(), None, id("c3", "d3", "fp3", "3.3.3.3"))
            .is_err());
        let mut tok_id = id("c2", "d2", "fp2", "2.2.2.2");
        tok_id.session_token = Some(bob_tok.clone());
        assert!(room.join_player("Bob".into(), None, tok_id).is_ok());

        // Kick bans Bob across name/token/device/IP changes in strict mode
        let mut settings = room.settings.clone();
        settings.lock_room = false;
        room.update_settings(&host, settings).unwrap();
        room.kick_player(&host, &bob).unwrap();
        assert_eq!(room.banned.len(), 1);
        assert!(room
            .join_player("NewBob".into(), None, id("c9", "d9", "fp9", "2.2.2.2"))
            .is_err());
        let mut old_tok = id("c9", "d9", "fp9", "9.9.9.9");
        old_tok.session_token = Some(bob_tok);
        assert!(room.join_player("NewBob".into(), None, old_tok).is_err());

        // Clearing bans lets them join again
        room.clear_bans(&host).unwrap();
        assert!(room
            .join_player("BobBack".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .is_ok());
    }

    #[test]
    fn host_can_rename_players_and_reconnect_keeps_host_name() {
        let mut room = GameRoom::new("TEST".to_string());
        let (host, _, _) = room
            .join_player("Alice".into(), None, id("c1", "d1", "fp1", "1.1.1.1"))
            .unwrap();
        let (bob, bob_tok, _) = room
            .join_player("Bob".into(), None, id("c2", "d2", "fp2", "2.2.2.2"))
            .unwrap();

        // Non-host cannot rename
        assert!(room.rename_player(&bob, &host, "Nope".into()).is_err());
        assert!(room.rename_player(&bob, &bob, "Nope".into()).is_err());

        // Host cannot set empty or duplicate name
        assert!(room.rename_player(&host, &bob, " \u{200B} ".into()).is_err());
        assert!(room.rename_player(&host, &bob, "alice".into()).is_err());

        // Host can change case of own name and rename other player
        room.rename_player(&host, &host, "ALICE".into()).unwrap();
        room.rename_player(&host, &bob, "Robert".into()).unwrap();
        assert_eq!(room.players[0].name, "ALICE");
        assert_eq!(room.players[1].name, "Robert");

        // Reconnecting with old saved client name does NOT revert host's rename
        room.disconnect_player(&bob);
        let mut tok_id = id("c2", "d2", "fp2", "2.2.2.2");
        tok_id.session_token = Some(bob_tok);
        room.join_player("Bob".into(), None, tok_id).unwrap();
        assert_eq!(room.players[1].name, "Robert");
    }
}
