import React from 'react';
import { ArrowRight, Bell, Sparkles } from 'lucide-react';
import { RoomView } from '../types';

interface TurnSummaryModalProps {
  room: RoomView;
  onAction: (payload: Record<string, unknown>) => void;
}

export const TurnSummaryModal: React.FC<TurnSummaryModalProps> = ({
  room,
  onAction,
}) => {
  const activeLabel = room.activeTeam === 'pink' ? 'Comet Team' : 'Orbit Team';
  const nextLabel = room.activeTeam === 'pink' ? 'Orbit Team' : 'Comet Team';
  const canAdvance = room.youIsHost || room.youTeam !== room.activeTeam;

  return (
    <div className="modal-backdrop">
      <div className="modal-card">
        <div className="label">Time&apos;s Up!</div>
        <h2
          style={{
            fontFamily: 'var(--font-display)',
            fontSize: '2.1rem',
            margin: '0 0 6px',
          }}
        >
          {activeLabel} Turn Recap
        </h2>

        <div className="stat-row">
          <div className="stat-box" style={{ background: '#dcfce7' }}>
            <div className="stat-num">{room.turnSummary.cardsGuessed}</div>
            <div className="stat-lbl">Guessed</div>
          </div>
          <div className="stat-box" style={{ background: '#ffe2e2' }}>
            <div className="stat-num">{room.turnSummary.bellsRung}</div>
            <div className="stat-lbl">Umm / Uh Calls</div>
          </div>
          <div className="stat-box" style={{ background: 'var(--yellow-soft)' }}>
            <div className="stat-num">{room.turnSummary.skips}</div>
            <div className="stat-lbl">Skipped</div>
          </div>
        </div>

        {room.turnSummary.rulesUnlocked.length > 0 && (
          <div style={{ marginBottom: 14 }}>
            <div className="label" style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <Sparkles size={14} color="#ca8a04" />
              New Rule Card(s) Unlocked!
            </div>
            <div className="rules-strip">
              {room.turnSummary.rulesUnlocked.map((rule) => (
                <div key={rule.id} className="rule-chip">
                  <div className="rule-chip-title">{rule.title}</div>
                  <div>{rule.description}</div>
                </div>
              ))}
            </div>
          </div>
        )}

        <div className="label">Round Log</div>
        <div className="feed-list" style={{ maxHeight: 190, marginBottom: 18 }}>
          {room.turnLog.length === 0 ? (
            <div className="feed-item">Quiet round — no points scored!</div>
          ) : (
            room.turnLog.map((item) => (
              <div key={item.id} className={`feed-item ${item.kind}`}>
                {item.kind === 'bell' && (
                  <Bell size={12} style={{ marginRight: 5, verticalAlign: -1 }} />
                )}
                {item.text}
              </div>
            ))
          )}
        </div>

        <div className="action-bar">
          <button
            type="button"
            className="btn btn-pink btn-lg"
            disabled={!canAdvance}
            onClick={() => onAction({ type: 'next_turn' })}
          >
            Next Up: {nextLabel}
            <ArrowRight size={20} />
          </button>
        </div>
        {!canAdvance && (
          <div
            style={{
              textAlign: 'center',
              marginTop: 8,
              fontSize: '0.85rem',
              fontWeight: 700,
              color: 'var(--muted)',
            }}
          >
            Waiting for host or {nextLabel} to start the next turn...
          </div>
        )}
      </div>
    </div>
  );
};
