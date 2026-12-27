import React, { useState } from 'react';
import {
  Check,
  Copy,
  Crown,
  Link2,
  Play,
  Shuffle,
  Sparkles,
  UserMinus,
  Zap,
} from 'lucide-react';
import { isTauriApp } from '../net';
import { GameSettings, RoomView, ServerInfo, TeamId } from '../types';

interface LobbyScreenProps {
  room: RoomView;
  serverInfo: ServerInfo | null;
  onAction: (payload: Record<string, unknown>) => void;
  onLeave: () => void;
}

export const LobbyScreen: React.FC<LobbyScreenProps> = ({
  room,
  serverInfo,
  onAction,
  onLeave,
}) => {
  const [copiedKey, setCopiedKey] = useState<string | null>(null);

  const copyText = (key: string, text: string) => {
    navigator.clipboard?.writeText(text).catch(() => {});
    setCopiedKey(key);
    window.setTimeout(() => setCopiedKey(null), 1600);
  };

  const updateSetting = <K extends keyof GameSettings>(
    key: K,
    val: GameSettings[K]
  ) => {
    onAction({
      type: 'update_settings',
      settings: { ...room.settings, [key]: val },
    });
  };

  const pinkPlayers = room.players.filter((p) => p.team === 'pink');
  const slatePlayers = room.players.filter((p) => p.team === 'slate');
  const canStart =
    room.youIsHost &&
    pinkPlayers.some((p) => p.connected) &&
    slatePlayers.some((p) => p.connected);

  const renderTeam = (team: TeamId, list: typeof pinkPlayers) => (
    <div
      className={`team-panel ${
        team === 'pink' ? 'team-panel-pink' : 'team-panel-slate'
      }`}
    >
      <div className="team-header">
        <h3 className="team-title">
          <span
            style={{
              width: 14,
              height: 14,
              borderRadius: 99,
              background: team === 'pink' ? 'var(--comet)' : 'var(--orbit)',
              border: '2px solid var(--ink)',
              display: 'inline-block',
            }}
          />
          {team === 'pink' ? 'Comet Team' : 'Orbit Team'} ({list.length})
        </h3>
        {room.youTeam !== team && (
          <button
            type="button"
            className={`btn btn-sm ${
              team === 'pink' ? 'btn-pink' : 'btn-slate'
            }`}
            onClick={() => onAction({ type: 'set_team', team })}
          >
            Join Team
          </button>
        )}
      </div>

      <div className="player-list">
        {list.length === 0 ? (
          <div
            style={{
              color: 'var(--muted)',
              fontWeight: 700,
              fontSize: '0.92rem',
              padding: '12px 4px',
            }}
          >
            Waiting for players to join this team...
          </div>
        ) : (
          list.map((p) => (
            <div
              key={p.id}
              className={`player-row ${p.connected ? '' : 'offline'}`}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                {p.isHost && <Crown size={16} color="#ca8a04" />}
                <span>{p.name}</span>
                {p.id === room.youId && (
                  <span className="badge badge-you">You</span>
                )}
                {!p.connected && <span className="badge">Offline</span>}
              </div>
              {room.youIsHost && p.id !== room.youId && (
                <div style={{ display: 'flex', gap: 6 }}>
                  <button
                    type="button"
                    className="btn btn-sm"
                    title="Move to other team"
                    onClick={() =>
                      onAction({
                        type: 'set_team',
                        targetId: p.id,
                        team: team === 'pink' ? 'slate' : 'pink',
                      })
                    }
                  >
                    ⇄
                  </button>
                  <button
                    type="button"
                    className="btn btn-sm btn-red btn-icon"
                    title="Kick player"
                    onClick={() =>
                      onAction({ type: 'kick_player', targetId: p.id })
                    }
                  >
                    <UserMinus size={14} />
                  </button>
                </div>
              )}
            </div>
          ))
        )}
      </div>
    </div>
  );

  return (
    <div className="page-wrap">
      <div className="card lobby-banner">
        <div style={{ display: 'flex', alignItems: 'center', gap: 16, flexWrap: 'wrap' }}>
          <div>
            <div className="label">Room Code</div>
            <div className="room-code-big">
              <span>{room.code}</span>
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => copyText('code', room.code)}
                title="Copy room code"
              >
                {copiedKey === 'code' ? <Check size={16} /> : <Copy size={16} />}
              </button>
            </div>
            <div className="lobby-visibility-note">
              {room.isPublic
                ? 'Anyone using Find Me a Game can join this lobby.'
                : 'Only people with this invite code or link can join.'}
            </div>
          </div>

          {(() => {
            const desktop = isTauriApp();
            const webInviteUrl =
              !desktop && typeof window !== 'undefined'
                ? `${window.location.origin}/?room=${room.code}`
                : null;
            const lanUrls =
              desktop && serverInfo && serverInfo.urls.length > 0
                ? serverInfo.urls.slice(0, 3).map((u) => `${u}/?room=${room.code}`)
                : [];

            if (webInviteUrl) {
              return (
                <div className="invite-box">
                  <div className="label">Invite Friends (One-Click Link)</div>
                  <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8, alignItems: 'center' }}>
                    <button
                      type="button"
                      className="btn btn-sm btn-teal"
                      onClick={() => copyText('invite', webInviteUrl)}
                    >
                      {copiedKey === 'invite' ? <Check size={16} /> : <Link2 size={16} />}
                      {copiedKey === 'invite' ? 'Copied Invite Link!' : 'Copy Invite Link'}
                    </button>
                    <span className="invite-chip">{webInviteUrl}</span>
                  </div>
                  <div style={{ fontSize: '0.78rem', fontWeight: 700, color: 'var(--muted)' }}>
                    Send this link to friends — works on Windows, Linux, Mac &amp; phones!
                  </div>
                </div>
              );
            }

            if (lanUrls.length > 0) {
              return (
                <div className="invite-box">
                  <div className="label">
                    Share Invite Link (Browser or Desktop App)
                  </div>
                  <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
                    {lanUrls.map((url) => (
                      <button
                        key={url}
                        type="button"
                        className="invite-chip"
                        style={{ cursor: 'pointer' }}
                        onClick={() => copyText(url, url)}
                        title="Click to copy invite link"
                      >
                        <span>{url}</span>
                        {copiedKey === url ? (
                          <Check size={14} color="#16b364" />
                        ) : (
                          <Copy size={14} />
                        )}
                      </button>
                    ))}
                  </div>
                  <div style={{ fontSize: '0.78rem', fontWeight: 700, color: 'var(--muted)' }}>
                    Friends can open this link directly in any browser!
                  </div>
                </div>
              );
            }
            return null;
          })()}
        </div>

        <div style={{ display: 'flex', gap: 10 }}>
          {room.youIsHost && (
            <button
              type="button"
              className="btn btn-yellow"
              onClick={() => onAction({ type: 'auto_balance' })}
            >
              <Shuffle size={18} />
              Shuffle Teams
            </button>
          )}
          <button type="button" className="btn" onClick={onLeave}>
            Leave
          </button>
        </div>
      </div>

      <div className="teams-grid">
        {renderTeam('pink', pinkPlayers)}
        {renderTeam('slate', slatePlayers)}
      </div>

      {/* Host game settings */}
      <div className="card">
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 12 }}>
          <h3 className="landing-card-title" style={{ margin: 0 }}>
            <Sparkles size={20} color="var(--comet)" />
            Game Rules &amp; Settings
          </h3>
          {!room.youIsHost && (
            <span className="pill">Waiting for host to start...</span>
          )}
        </div>

        <div className="settings-grid">
          <div>
            <div className="label">Turn Timer</div>
            <div className="seg-group">
              {[30, 45, 60, 90].map((sec) => (
                <button
                  key={sec}
                  type="button"
                  disabled={!room.youIsHost}
                  className={`seg-btn ${room.settings.turnSeconds === sec ? 'active' : ''}`}
                  onClick={() => updateSetting('turnSeconds', sec)}
                >
                  {sec}s
                </button>
              ))}
            </div>
          </div>

          <div>
            <div className="label">Board Length</div>
            <div className="seg-group">
              {[
                { val: 12, label: 'Quick (12)' },
                { val: 20, label: 'Classic (20)' },
                { val: 28, label: 'Long (28)' },
              ].map((opt) => (
                <button
                  key={opt.val}
                  type="button"
                  disabled={!room.youIsHost}
                  className={`seg-btn ${room.settings.boardLength === opt.val ? 'active' : ''}`}
                  onClick={() => updateSetting('boardLength', opt.val)}
                >
                  {opt.label}
                </button>
              ))}
            </div>
          </div>

          <div>
            <div className="label">Bell Guards See Card?</div>
            <div className="seg-group">
              <button
                type="button"
                disabled={!room.youIsHost}
                className={`seg-btn ${room.settings.opponentsSeeCard ? 'active' : ''}`}
                onClick={() => updateSetting('opponentsSeeCard', true)}
              >
                Yes (check rules)
              </button>
              <button
                type="button"
                disabled={!room.youIsHost}
                className={`seg-btn ${!room.settings.opponentsSeeCard ? 'active' : ''}`}
                onClick={() => updateSetting('opponentsSeeCard', false)}
              >
                No (listen only)
              </button>
            </div>
          </div>

          <div>
            <div className="label">Finish the Round?</div>
            <div className="seg-group">
              <button
                type="button"
                disabled={!room.youIsHost}
                className={`seg-btn ${!room.settings.finishRound ? 'active' : ''}`}
                onClick={() => updateSetting('finishRound', false)}
              >
                Instant Win
              </button>
              <button
                type="button"
                disabled={!room.youIsHost}
                className={`seg-btn ${room.settings.finishRound ? 'active' : ''}`}
                onClick={() => updateSetting('finishRound', true)}
              >
                Equal Turns
              </button>
            </div>
          </div>
        </div>

        {room.youIsHost && (
          <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap' }}>
            <button
              type="button"
              className="btn btn-pink btn-lg"
              disabled={!canStart}
              onClick={() => onAction({ type: 'start_game', quickRandom: false })}
            >
              <Play size={20} />
              Start &amp; Draft Rule Cards
            </button>
            <button
              type="button"
              className="btn btn-yellow btn-lg"
              disabled={!canStart}
              onClick={() => onAction({ type: 'start_game', quickRandom: true })}
            >
              <Zap size={20} />
              Quick Start (Random Rules)
            </button>
          </div>
        )}
        {room.youIsHost && !canStart && (
          <div style={{ marginTop: 10, fontWeight: 700, color: 'var(--red)', fontSize: '0.9rem' }}>
            Put at least one connected player on both Comet and Orbit teams to start!
          </div>
        )}
      </div>
    </div>
  );
};
