export type TeamId = 'pink' | 'slate';

export type Phase =
  | 'lobby'
  | 'rule_draft'
  | 'turn_ready'
  | 'turn_active'
  | 'turn_summary'
  | 'game_over';

export interface RuleCard {
  id: string;
  title: string;
  description: string;
  category: string;
}

export interface GameSettings {
  turnSeconds: number;
  boardLength: number;
  opponentsSeeCard: boolean;
  finishRound: boolean;
  bellCooldownMs: number;
}

export interface CardPair {
  a: string;
  b: string;
}

export interface PlayerStats {
  correctGuesses: number;
  bellsRung: number;
  ummsCaught: number;
  turnsDescribed: number;
  skips: number;
}

export interface PublicPlayer {
  id: string;
  name: string;
  team: TeamId;
  connected: boolean;
  isHost: boolean;
  stats: PlayerStats;
}

export interface TeamView {
  id: TeamId;
  score: number;
  draftOptions: RuleCard[];
  draftPicks: string[];
  draftPickCount: number;
  draftLocked: boolean;
  unlockedRules: RuleCard[];
  lockedRuleCount: number;
}

export interface TurnLogEntry {
  id: number;
  kind: 'guessed' | 'skipped' | 'bell' | 'rule_unlocked' | 'info' | string;
  text: string;
  pair?: CardPair | null;
  actorName?: string | null;
  team?: TeamId | null;
  timestampMs: number;
}

export interface ChatMessage {
  id: number;
  senderName: string;
  team: TeamId;
  text: string;
  timestampMs: number;
}

export interface GameEvent {
  id: number;
  kind:
    | 'bell'
    | 'correct'
    | 'skip'
    | 'rule_unlocked'
    | 'turn_start'
    | 'turn_end'
    | 'winner'
    | 'undo'
    | 'info'
    | string;
  title: string;
  subtitle?: string | null;
  team?: TeamId | null;
  rule?: RuleCard | null;
}

export interface TurnSummaryView {
  cardsGuessed: number;
  bellsRung: number;
  skips: number;
  rulesUnlocked: RuleCard[];
}

export interface RoomView {
  code: string;
  isPublic: boolean;
  phase: Phase;
  settings: GameSettings;
  yellowSpaces: number[];
  youId: string;
  youTeam: TeamId;
  youIsHost: boolean;
  role: 'describer' | 'guesser' | 'bell' | 'spectator';
  players: PublicPlayer[];
  pink: TeamView;
  slate: TeamView;
  activeTeam: TeamId;
  currentDescriberId?: string | null;
  roundNumber: number;
  remainingMs: number;
  currentPair?: CardPair | null;
  hasHiddenCard: boolean;
  turnLog: TurnLogEntry[];
  chat: ChatMessage[];
  lastEvent?: GameEvent | null;
  canUndo: boolean;
  winner?: TeamId | null;
  bellCooldownRemainingMs: number;
  turnSummary: TurnSummaryView;
}

export interface ServerInfo {
  running: boolean;
  port: number;
  localIps: string[];
  urls: string[];
  version: string;
}

export type ServerMessage =
  | {
      type: 'joined';
      code: string;
      playerId: string;
      sessionToken: string;
    }
  | {
      type: 'state';
      room: RoomView;
    }
  | {
      type: 'error';
      message: string;
    }
  | {
      type: 'pong';
    };
