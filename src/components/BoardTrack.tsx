import React from 'react';
import { RoomView } from '../types';
import { Flag, Lock, Unlock } from 'lucide-react';

interface BoardTrackProps {
  room: RoomView;
}

export const BoardTrack: React.FC<BoardTrackProps> = ({ room }) => {
  const total = room.settings.boardLength;
  const yellowSet = new Set(room.yellowSpaces);

  const renderLane = (
    team: 'pink' | 'slate',
    score: number,
    unlockedCount: number
  ) => {
    const isPink = team === 'pink';
    const isActive =
      room.activeTeam === team &&
      (room.phase === 'turn_active' || room.phase === 'turn_ready');
    const color = isPink ? '#e7622d' : '#5146b8';
    const trackBg = isPink ? '#fce3d7' : '#e4e8ff';
    const cells = Array.from({ length: total + 1 }, (_, i) => i);
    const width = 940;
    const padX = 28;
    const step = (width - padX * 2) / total;
    const y = isPink ? 36 : 88;

    return (
      <g key={team}>
        {/* Track bar */}
        <line
          x1={padX}
          y1={y}
          x2={width - padX}
          y2={y}
          stroke="#181822"
          strokeWidth="12"
          strokeLinecap="round"
        />
        <line
          x1={padX}
          y1={y}
          x2={width - padX}
          y2={y}
          stroke={trackBg}
          strokeWidth="7"
          strokeLinecap="round"
        />
        {/* Filled progress */}
        {score > 0 && (
          <line
            x1={padX}
            y1={y}
            x2={padX + Math.min(score, total) * step}
            y2={y}
            stroke={color}
            strokeWidth="7"
            strokeLinecap="round"
          />
        )}

        {/* Tiles */}
        {cells.map((idx) => {
          const cx = padX + idx * step;
          const isYellow = yellowSet.has(idx);
          const isFinish = idx === total;
          const ruleNum = room.yellowSpaces.indexOf(idx);
          const ruleUnlocked = ruleNum >= 0 && ruleNum < unlockedCount;
          const r = isFinish ? 11 : isYellow ? 9.5 : 5;
          const fill = isFinish
            ? '#181822'
            : isYellow
            ? ruleUnlocked
              ? '#ffcf33'
              : '#ffe07a'
            : idx <= score
            ? color
            : '#ffffff';

          return (
            <g key={idx}>
              <circle
                cx={cx}
                cy={y}
                r={r}
                fill={fill}
                stroke="#181822"
                strokeWidth={isYellow || isFinish ? 2.5 : 2}
              />
              {isYellow && (
                <text
                  x={cx}
                  y={y + 3.5}
                  textAnchor="middle"
                  fontSize="9"
                  fontWeight="900"
                  fill="#181822"
                >
                  {ruleUnlocked ? '!' : '?'}
                </text>
              )}
              {isFinish && (
                <text
                  x={cx}
                  y={y + 3.5}
                  textAnchor="middle"
                  fontSize="9"
                  fontWeight="900"
                  fill="#ffcf33"
                >
                  ★
                </text>
              )}
            </g>
          );
        })}

        {/* Animated team token */}
        <g
          style={{
            transform: `translate(${padX + Math.min(score, total) * step}px, ${y - 20}px)`,
            transition: 'transform 0.35s cubic-bezier(0.22, 1, 0.36, 1)',
          }}
        >
          <path
            d="M0 15L-6 5A7 7 0 1 1 6 5Z"
            fill={color}
            stroke="#181822"
            strokeWidth="2.5"
          />
          {isActive && (
            <circle
              cx="0"
              cy="1"
              r="3"
              fill="#ffcf33"
              stroke="#181822"
              strokeWidth="1.2"
            />
          )}
        </g>
      </g>
    );
  };

  return (
    <div className="card board-card">
      <div className="board-header">
        <div
          className={`score-pill pink ${
            room.activeTeam === 'pink' && room.phase === 'turn_active'
              ? 'active-ring'
              : ''
          }`}
        >
          <span>COMET</span>
          <span>
            {room.pink.score}/{total}
          </span>
          <span
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: 3,
              fontSize: '0.78rem',
              opacity: 0.92,
            }}
            title="Rule cards unlocked"
          >
            {room.pink.unlockedRules.length > 0 ? (
              <Unlock size={13} />
            ) : (
              <Lock size={13} />
            )}
            {room.pink.unlockedRules.length}/3
          </span>
        </div>

        <div
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            gap: 8,
            fontFamily: 'var(--font-display)',
            fontWeight: 900,
            fontSize: '0.92rem',
            color: 'var(--muted)',
          }}
        >
          <Flag size={16} />
          <span>
            {room.roundNumber > 0 ? `Round ${room.roundNumber}` : 'Ready'} •
            Yellow spaces unlock Rule Cards!
          </span>
        </div>

        <div
          className={`score-pill slate ${
            room.activeTeam === 'slate' && room.phase === 'turn_active'
              ? 'active-ring'
              : ''
          }`}
        >
          <span>ORBIT</span>
          <span>
            {room.slate.score}/{total}
          </span>
          <span
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: 3,
              fontSize: '0.78rem',
              opacity: 0.92,
            }}
            title="Rule cards unlocked"
          >
            {room.slate.unlockedRules.length > 0 ? (
              <Unlock size={13} />
            ) : (
              <Lock size={13} />
            )}
            {room.slate.unlockedRules.length}/3
          </span>
        </div>
      </div>

      <svg className="board-svg" viewBox="0 0 940 118" aria-label="Game board">
        {renderLane('pink', room.pink.score, room.pink.unlockedRules.length)}
        {renderLane('slate', room.slate.score, room.slate.unlockedRules.length)}
      </svg>
    </div>
  );
};
