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
  const otherTeam = room.youTeam === 'pink' ? room.slate : room.pink;
  const otherLabel = room.youTeam === 'pink' ? 'Slate Team' : 'Pink Team';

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
              Pick 3 Evil Rule Cards for {otherLabel}!
            </h2>
            <p style={{ margin: '6px 0 0', fontWeight: 700, color: 'var(--muted)' }}>
              These will be placed face-down on {otherLabel}&apos;s yellow board
              spaces ({room.yellowSpaces.join(', ')}) and unlock as they advance.
            </p>
          </div>
          <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
            <span className="pill" style={{ background: 'var(--yellow)' }}>
              Picked {myTeam.draftPickCount}/3
            </span>
            <span className="pill">
              {otherLabel}:{' '}
              {otherTeam.draftLocked
                ? 'Locked In!'
                : `Picking (${otherTeam.draftPickCount}/3)`}
            </span>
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
              className="btn btn-pink btn-lg"
              disabled={myTeam.draftPickCount !== 3}
              onClick={() => onAction({ type: 'lock_draft' })}
            >
              <Lock size={18} />
              Lock In 3 Rules ({myTeam.draftPickCount}/3)
            </button>
          ) : (
            <div className="pill" style={{ background: 'var(--green)', color: '#fff', fontSize: '1rem', padding: '10px 18px' }}>
              <Check size={18} /> Locked in! Waiting for {otherLabel}...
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
