import React, { useEffect, useState } from 'react';
import {
  AlertTriangle,
  Bell,
  CheckCircle2,
  EyeOff,
  Lock,
  Mic,
  Play,
  RefreshCw,
  Send,
  SkipForward,
  Undo2,
  Volume2,
} from 'lucide-react';
import { RoomView } from '../types';
import { BoardTrack } from './BoardTrack';
import { DeskBell } from './DeskBell';

interface GameScreenProps {
  room: RoomView;
  shakeKey: number;
  onAction: (payload: Record<string, unknown>) => void;
}

export const GameScreen: React.FC<GameScreenProps> = ({
  room,
  shakeKey,
  onAction,
}) => {
  const [chatText, setChatText] = useState('');
  const [localShake, setLocalShake] = useState(false);

  useEffect(() => {
    if (shakeKey > 0) {
      setLocalShake(true);
      const t = window.setTimeout(() => setLocalShake(false), 460);
      return () => clearTimeout(t);
    }
  }, [shakeKey]);

  // Keyboard shortcuts during active play
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')
      ) {
        return;
      }
      if (room.phase !== 'turn_active') return;

      if (e.code === 'Space' && room.role === 'bell') {
        e.preventDefault();
        if (room.bellCooldownRemainingMs <= 0) {
          onAction({ type: 'ring_bell' });
        }
      } else if (e.code === 'Enter' && (room.role === 'describer' || room.youIsHost)) {
        e.preventDefault();
        onAction({ type: 'mark_correct' });
      } else if (e.key.toLowerCase() === 's' && (room.role === 'describer' || room.youIsHost)) {
        e.preventDefault();
        onAction({ type: 'skip_card' });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [room.phase, room.role, room.youIsHost, room.bellCooldownRemainingMs, onAction]);

  const activeLabel = room.activeTeam === 'pink' ? 'Comet Team' : 'Orbit Team';
  const describer = room.players.find((p) => p.id === room.currentDescriberId);
  const describerName = describer?.name || 'Describer';
  const teamViews = [
    { id: 'pink' as const, label: 'Comet Team', view: room.pink },
    { id: 'slate' as const, label: 'Orbit Team', view: room.slate },
  ];

  const secsLeft = Math.ceil(room.remainingMs / 1000);
  const pct = Math.max(
    0,
    Math.min(1, room.remainingMs / (room.settings.turnSeconds * 1000))
  );
  const radius = 28;
  const circum = 2 * Math.PI * radius;
  const isUrgent = room.phase === 'turn_active' && secsLeft <= 10;

  const sendChat = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = chatText.trim();
    if (!trimmed) return;
    onAction({ type: 'chat', text: trimmed });
    setChatText('');
  };

  return (
    <div className="page-wrap">
      <BoardTrack room={room} />

      <div className="game-layout">
        {/* Main Stage */}
        <div className={`card stage-card ${localShake ? 'shake' : ''}`}>
          {/* Top Role + Timer */}
          <div className="stage-top">
            <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
              <div
                className={`role-banner ${
                  room.role === 'describer'
                    ? 'role-describer'
                    : room.role === 'guesser'
                    ? 'role-guesser'
                    : 'role-bell'
                }`}
              >
                {room.role === 'describer' && (
                  <>
                    <Mic size={18} />
                    YOU ARE DESCRIBING!
                  </>
                )}
                {room.role === 'guesser' && (
                  <>
                    <Volume2 size={18} />
                    GUESS {describerName.toUpperCase()}&apos;S CLUES!
                  </>
                )}
                {room.role === 'bell' && (
                  <>
                    <Bell size={18} />
                    BELL GUARD — LISTEN FOR A VERBAL SLIP!
                  </>
                )}
              </div>
              <div style={{ fontSize: '0.88rem', fontWeight: 800, color: 'var(--muted)' }}>
                {activeLabel}&apos;s turn • Describer:{' '}
                <span style={{ color: 'var(--ink)' }}>{describerName}</span>
              </div>
            </div>

            <div className={`timer-box ${isUrgent ? 'timer-urgent' : ''}`}>
              <div className="timer-ring">
                <svg width="68" height="68" viewBox="0 0 68 68">
                  <circle
                    cx="34"
                    cy="34"
                    r={radius}
                    fill="#fff"
                    stroke="#ece5d3"
                    strokeWidth="7"
                  />
                  <circle
                    cx="34"
                    cy="34"
                    r={radius}
                    fill="none"
                    stroke={
                      isUrgent
                        ? '#ef4444'
                        : room.activeTeam === 'pink'
                        ? 'var(--comet)'
                        : 'var(--orbit-accent)'
                    }
                    strokeWidth="7"
                    strokeLinecap="round"
                    strokeDasharray={circum}
                    strokeDashoffset={
                      circum * (room.phase === 'turn_ready' ? 0 : 1 - pct)
                    }
                    transform="rotate(-90 34 34)"
                  />
                </svg>
                <span className="timer-text">
                  {room.phase === 'turn_ready'
                    ? room.settings.turnSeconds
                    : secsLeft}
                </span>
              </div>
            </div>
          </div>

          {/* TURN READY state */}
          {room.phase === 'turn_ready' && (
            <div
              style={{
                textAlign: 'center',
                padding: '28px 16px',
                background:
                  room.activeTeam === 'pink'
                    ? 'var(--comet-soft)'
                    : 'var(--orbit-soft)',
                border: '3px dashed var(--ink)',
                borderRadius: 20,
              }}
            >
              <h2
                style={{
                  fontFamily: 'var(--font-display)',
                  fontSize: '2rem',
                  margin: '0 0 8px',
                }}
              >
                {room.role === 'describer'
                  ? 'You’re up! Ready to describe?'
                  : `${describerName} is up for ${activeLabel}!`}
              </h2>
              <p
                style={{
                  margin: '0 0 18px',
                  fontWeight: 700,
                  color: 'var(--muted)',
                  maxWidth: 480,
                  marginInline: 'auto',
                }}
              >
                {room.role === 'describer'
                  ? 'You have ' +
                    room.settings.turnSeconds +
                    ' seconds to guide your crew to both words. Keep filler sounds out of your clues!'
                  : room.role === 'guesser'
                  ? 'Listen closely to your teammate and shout your guesses! Cards stay hidden for you.'
                  : 'Get your finger on the bell! Ring it anytime you hear a filler sound or forbidden word.'}
              </p>

              <div className="action-bar">
                {(room.role === 'describer' || room.youIsHost) && (
                  <button
                    type="button"
                    className="btn btn-green btn-lg"
                    onClick={() => onAction({ type: 'start_turn' })}
                  >
                    <Play size={22} />
                    Start {room.settings.turnSeconds}s Timer!
                  </button>
                )}
                {(room.youTeam === room.activeTeam || room.youIsHost) && (
                  <button
                    type="button"
                    className="btn btn-yellow"
                    onClick={() => onAction({ type: 'reroll_describer' })}
                  >
                    <RefreshCw size={17} />
                    Switch Describer
                  </button>
                )}
              </div>
            </div>
          )}

          {/* TURN ACTIVE state */}
          {room.phase === 'turn_active' && (
            <>
              <div className="pair-stage">
                {room.currentPair ? (
                  <>
                    <div
                      key={`a-${room.currentPair.a}`}
                      className="word-card word-card-a"
                    >
                      <span className="word-stack-tag">Stack A</span>
                      <div className="word-text">{room.currentPair.a}</div>
                    </div>
                    <div
                      key={`b-${room.currentPair.b}`}
                      className="word-card word-card-b"
                    >
                      <span className="word-stack-tag">Stack B</span>
                      <div className="word-text">{room.currentPair.b}</div>
                    </div>
                  </>
                ) : (
                  <>
                    <div className="word-card word-card-hidden">
                      <span className="word-stack-tag">Stack A</span>
                      <div className="word-text">
                        <EyeOff size={48} />
                      </div>
                      <div style={{ fontWeight: 900, marginTop: 8 }}>
                        {room.role === 'guesser' ? 'HIDDEN FOR GUESSERS' : 'LISTEN ONLY'}
                      </div>
                    </div>
                    <div className="word-card word-card-hidden">
                      <span className="word-stack-tag">Stack B</span>
                      <div className="word-text">
                        <EyeOff size={48} />
                      </div>
                      <div style={{ fontWeight: 900, marginTop: 8 }}>
                        {room.role === 'guesser' ? 'CALL THE WORD!' : 'RING IN ON A SLIP!'}
                      </div>
                    </div>
                  </>
                )}
              </div>

              {/* Describer controls */}
              {(room.role === 'describer' || (room.youIsHost && room.role !== 'bell')) && (
                <div className="action-bar">
                  <button
                    type="button"
                    className="btn btn-green btn-lg"
                    onClick={() => onAction({ type: 'mark_correct' })}
                  >
                    <CheckCircle2 size={22} />
                    GOT IT! (+1)
                    <span style={{ fontSize: '0.75rem', opacity: 0.85 }}>[Enter]</span>
                  </button>
                  <button
                    type="button"
                    className="btn btn-yellow btn-lg"
                    onClick={() => onAction({ type: 'skip_card' })}
                  >
                    <SkipForward size={20} />
                    SKIP
                    <span style={{ fontSize: '0.75rem', opacity: 0.85 }}>[S]</span>
                  </button>
                </div>
              )}

              {/* Bell Guard controls */}
              {room.role === 'bell' && (
                <DeskBell
                  cooldownMs={room.bellCooldownRemainingMs}
                  onRing={() => onAction({ type: 'ring_bell' })}
                />
              )}

              {/* Guesser hint */}
              {room.role === 'guesser' && (
                <div
                  style={{
                    textAlign: 'center',
                    padding: '10px 14px',
                    borderRadius: 12,
                    border: '2.5px solid var(--ink)',
                    background: 'var(--yellow-soft)',
                    fontWeight: 800,
                  }}
                >
                  Shout guesses over voice chat or type them in the Guess Box →
                </div>
              )}
            </>
          )}

          {/* Modifiers are assigned to each team by the opposing team's draft. */}
          <div style={{ borderTop: '2.5px dashed #d6cab0', paddingTop: 14 }}>
            <div className="label" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <AlertTriangle size={14} color="#ca8a04" />
              Team Modifiers
            </div>
            <div className="team-modifier-grid">
              {teamViews.map(({ id, label, view }) => (
                <div
                  key={id}
                  className={`team-modifier-panel team-modifier-${id} ${
                    room.activeTeam === id ? 'team-modifier-active' : ''
                  }`}
                >
                  <div className="team-modifier-heading">
                    <strong>{label}</strong>
                    <span>{room.activeTeam === id ? 'On turn' : ''}</span>
                  </div>
                  <div className="rules-strip">
                    {view.unlockedRules.map((rule) => (
                      <div key={rule.id} className="rule-chip">
                        <div className="rule-chip-title">
                          <span>{rule.title}</span>
                          <span className="rule-cat" style={{ fontSize: '0.66rem' }}>
                            {rule.category}
                          </span>
                        </div>
                        <div>{rule.description}</div>
                      </div>
                    ))}
                    {Array.from({ length: view.lockedRuleCount }).map((_, i) => (
                      <div key={i} className="rule-chip rule-chip-locked">
                        <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
                          <Lock size={14} />
                          Hidden modifier (unlocks at space{' '}
                          {room.yellowSpaces[view.unlockedRules.length + i] ?? '?'})
                        </span>
                      </div>
                    ))}
                    {view.unlockedRules.length === 0 && view.lockedRuleCount === 0 && (
                      <div className="team-modifier-empty">No modifiers assigned.</div>
                    )}
                  </div>
                </div>
              ))}
            </div>
          </div>

          {/* Host utility bar */}
          {room.youIsHost && (
            <div
              style={{
                display: 'flex',
                gap: 8,
                flexWrap: 'wrap',
                justifyContent: 'flex-end',
                borderTop: '2px solid #eee5d0',
                paddingTop: 10,
              }}
            >
              {room.canUndo && (
                <button
                  type="button"
                  className="btn btn-sm btn-yellow"
                  onClick={() => onAction({ type: 'undo_last' })}
                >
                  <Undo2 size={15} />
                  Undo Last Point
                </button>
              )}
              {room.phase === 'turn_active' && (
                <button
                  type="button"
                  className="btn btn-sm"
                  onClick={() => onAction({ type: 'end_turn' })}
                >
                  End Turn
                </button>
              )}
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => onAction({ type: 'return_to_lobby' })}
              >
                Back to Lobby
              </button>
            </div>
          )}
        </div>

        {/* Sidebar: Turn Log + Guess Chat */}
        <div className="sidebar">
          <div className="card team-roster-card">
            <div className="label">Teams &amp; Players</div>
            {teamViews.map(({ id, label }) => {
              const members = room.players.filter((player) => player.team === id);
              return (
                <div
                  key={id}
                  className={`team-roster team-roster-${id} ${
                    room.youTeam === id ? 'team-roster-yours' : ''
                  } ${room.activeTeam === id ? 'team-roster-active' : ''}`}
                >
                  <div className="team-roster-heading">
                    <strong>{label}</strong>
                    <span>
                      {room.youTeam === id ? 'Your team' : ''}
                      {room.activeTeam === id
                        ? `${room.youTeam === id ? ' • ' : ''}On turn`
                        : ''}
                    </span>
                  </div>
                  <div className="team-roster-members">
                    {members.map((player) => (
                      <span
                        key={player.id}
                        className={`team-roster-member ${player.connected ? '' : 'offline'}`}
                      >
                        {player.name}
                        {player.id === room.youId && ' (you)'}
                        {player.id === room.currentDescriberId && ' • Describer'}
                        {!player.connected && ' • Offline'}
                      </span>
                    ))}
                    {members.length === 0 && (
                      <span className="team-roster-member empty">No players</span>
                    )}
                  </div>
                </div>
              );
            })}
          </div>

          <div className="card" style={{ padding: 14 }}>
            <div className="label">This Turn&apos;s Action</div>
            <div className="feed-list">
              {room.turnLog.length === 0 ? (
                <div style={{ color: 'var(--muted)', fontSize: '0.86rem', fontWeight: 700 }}>
                  Points and bell dings show up here live!
                </div>
              ) : (
                [...room.turnLog].reverse().map((item) => (
                  <div key={item.id} className={`feed-item ${item.kind}`}>
                    {item.text}
                  </div>
                ))
              )}
            </div>
          </div>

          <div className="card" style={{ padding: 14 }}>
            <div className="label">Guess Box / Chat</div>
            <div className="feed-list" style={{ maxHeight: 165 }}>
              {room.chat.length === 0 ? (
                <div style={{ color: 'var(--muted)', fontSize: '0.86rem', fontWeight: 700 }}>
                  No mic? Shout guesses right here!
                </div>
              ) : (
                room.chat.map((m) => (
                  <div key={m.id} className="feed-item">
                    <span
                      style={{
                        color: m.team === 'pink' ? 'var(--comet)' : 'var(--orbit-accent)',
                        fontWeight: 900,
                      }}
                    >
                      {m.senderName}:
                    </span>{' '}
                    {m.text}
                  </div>
                ))
              )}
            </div>
            <form className="chat-form" onSubmit={sendChat}>
              <input
                className="input"
                style={{ padding: '8px 10px', fontSize: '0.9rem' }}
                placeholder="Type a guess..."
                maxLength={120}
                value={chatText}
                onChange={(e) => setChatText(e.target.value)}
              />
              <button type="submit" className="btn btn-sm btn-teal btn-icon">
                <Send size={16} />
              </button>
            </form>
          </div>
        </div>
      </div>
    </div>
  );
};
