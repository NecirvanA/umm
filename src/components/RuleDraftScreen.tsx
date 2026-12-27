import React from 'react';
import { Check, Lock, Zap } from 'lucide-react';
import { RoomView } from '../types';

interface RuleDraftScreenProps {
  room: RoomView;
  onAction: (payload: Record<string, unknown>) => void;
}

export const RuleDraftScreen: React.FC<RuleDraftScreenProps> = ({
  room,
  onAction,
}) => {
  const myTeam = room.youTeam === 'pink' ? room.pink : room.slate;
  const teams = [
    { id: 'pink', label: 'Comet Team', view: room.pink },
    { id: 'slate', label: 'Orbit Team', view: room.slate },
  ] as const;

  return (
    <div className="page-wrap">
      <div className="card">
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: 14,
          }}
        >
          <div>
            <div className="label">Sabotage Phase</div>
            <h2 className="landing-card-title" style={{ margin: 0, fontSize: '1.8rem' }}>
              Both teams pick 3 modifiers
            </h2>
            <p style={{ margin: '6px 0 0', fontWeight: 700, color: 'var(--muted)' }}>
              Your team&apos;s picks are placed face-down on the opposing
              team&apos;s yellow spaces ({room.yellowSpaces.join(', ')}). Both
              teams pick at the same time, so each team will face modifiers.
            </p>
          </div>
          <div className="draft-team-status">
            {teams.map(({ id, label, view }) => (
              <span
                key={id}
                className={`pill ${room.youTeam === id ? 'draft-team-yours' : ''}`}
              >
                {label}{room.youTeam === id ? ' (you)' : ''}:{' '}
                {view.draftLocked
                  ? 'Locked'
                  : `Picking ${view.draftPickCount}/3`}
              </span>
            ))}
          </div>
        </div>

        <div className="rule-grid">
          {myTeam.draftOptions.map((rule) => {
            const selected = myTeam.draftPicks.includes(rule.id);
            return (
              <button
                key={rule.id}
                type="button"
                disabled={myTeam.draftLocked}
                className={`rule-card ${selected ? 'selected' : ''}`}
                onClick={() =>
                  onAction({ type: 'toggle_draft_pick', ruleId: rule.id })
                }
              >
                <span className="rule-cat">{rule.category}</span>
                {selected && (
                  <span className="rule-check">
                    <Check size={16} strokeWidth={3} />
                  </span>
                )}
                <h3 className="rule-title">{rule.title}</h3>
                <p className="rule-desc">{rule.description}</p>
              </button>
            );
          })}
        </div>

        <div style={{ display: 'flex', gap: 12, flexWrap: 'wrap', alignItems: 'center' }}>
          {!myTeam.draftLocked ? (
            <button
              type="button"
              className={`btn btn-lg ${room.youTeam === 'pink' ? 'btn-pink' : 'btn-slate'}`}
              disabled={myTeam.draftPickCount !== 3}
              onClick={() => onAction({ type: 'lock_draft' })}
            >
              <Lock size={18} />
              Lock In 3 Modifiers ({myTeam.draftPickCount}/3)
            </button>
          ) : (
            <div className="pill" style={{ background: 'var(--green)', color: '#fff', fontSize: '1rem', padding: '10px 18px' }}>
              <Check size={18} /> Locked in! Waiting for the other team...
            </div>
          )}

          {room.youIsHost && (
            <button
              type="button"
              className="btn btn-yellow"
              onClick={() => onAction({ type: 'skip_draft_remaining' })}
            >
              <Zap size={16} />
              Auto-Fill &amp; Start
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
