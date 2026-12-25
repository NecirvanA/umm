import React from 'react';
import { Bell, Mic, RotateCcw, Trophy } from 'lucide-react';
import { RoomView } from '../types';
import { Confetti } from './Confetti';

interface WinnerScreenProps {
  room: RoomView;
  onAction: (payload: Record<string, unknown>) => void;
}

export const WinnerScreen: React.FC<WinnerScreenProps> = ({ room, onAction }) => {
  const winPink = room.winner === 'pink';
  const winLabel = winPink ? 'Pink Team' : 'Slate Team';

  const topDescriber = [...room.players].sort(
    (a, b) => b.stats.correctGuesses - a.stats.correctGuesses
  )[0];
  const topBell = [...room.players].sort(
    (a, b) => b.stats.bellsRung - a.stats.bellsRung
  )[0];
  const mostUmmed = [...room.players].sort(
    (a, b) => b.stats.ummsCaught - a.stats.ummsCaught
  )[0];

  return (
    <>
      <Confetti />
      <div className="page-wrap" style={{ maxWidth: 820 }}>
        <div
          className="card"
          style={{
            textAlign: 'center',
            background: winPink ? 'var(--pink-soft)' : 'var(--slate-soft)',
            padding: '36px 26px',
          }}
        >
          <div
            style={{
              width: 82,
              height: 82,
              borderRadius: 24,
              background: 'var(--yellow)',
              border: '4px solid var(--ink)',
              display: 'grid',
              placeItems: 'center',
              margin: '0 auto 14px',
              boxShadow: 'var(--shadow)',
            }}
          >
            <Trophy size={44} color="#181822" />
          </div>

          <div className="label">We Have a Winner!</div>
          <h1
            style={{
              fontFamily: 'var(--font-display)',
              fontSize: 'clamp(2.4rem, 6vw, 4rem)',
              margin: '0 0 8px',
              color: winPink ? 'var(--pink)' : 'var(--slate)',
            }}
          >
            {winLabel} Wins!
          </h1>
          <div
            style={{
              fontFamily: 'var(--font-display)',
              fontSize: '1.5rem',
              fontWeight: 900,
              marginBottom: 24,
            }}
          >
            Pink {room.pink.score} – {room.slate.score} Slate
          </div>

          <div className="stat-row" style={{ marginBottom: 24 }}>
            <div className="stat-box">
              <Mic size={20} color="#16b364" style={{ marginBottom: 4 }} />
              <div className="stat-num" style={{ fontSize: '1.25rem' }}>
                {topDescriber?.name || '—'}
              </div>
              <div className="stat-lbl">
                Top Describer ({topDescriber?.stats.correctGuesses || 0})
              </div>
            </div>
            <div className="stat-box">
              <Bell size={20} color="#ef4444" style={{ marginBottom: 4 }} />
              <div className="stat-num" style={{ fontSize: '1.25rem' }}>
                {topBell?.name || '—'}
              </div>
              <div className="stat-lbl">
                Bell Hawk ({topBell?.stats.bellsRung || 0} dings)
              </div>
            </div>
            <div className="stat-box">
              <div style={{ fontSize: '1.2rem', marginBottom: 2 }}>😬</div>
              <div className="stat-num" style={{ fontSize: '1.25rem' }}>
                {mostUmmed?.name || '—'}
              </div>
              <div className="stat-lbl">
                Most &ldquo;Umms&rdquo; ({mostUmmed?.stats.ummsCaught || 0})
              </div>
            </div>
          </div>

          {room.youIsHost ? (
            <div className="action-bar">
              <button
                type="button"
                className="btn btn-pink btn-lg"
                onClick={() => onAction({ type: 'start_game', quickRandom: false })}
              >
                <RotateCcw size={20} />
                Rematch (Draft Rules)
              </button>
              <button
                type="button"
                className="btn btn-yellow btn-lg"
                onClick={() => onAction({ type: 'return_to_lobby' })}
              >
                Back to Lobby
              </button>
            </div>
          ) : (
            <div className="pill">Waiting for host to start a rematch...</div>
          )}
        </div>
      </div>
    </>
  );
};
