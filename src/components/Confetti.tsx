import React, { useMemo } from 'react';

const COLORS = ['#e7622d', '#ffcf33', '#5146b8', '#16b364', '#ef4444', '#ffffff'];

export const Confetti: React.FC = () => {
  const pieces = useMemo(
    () =>
      Array.from({ length: 56 }, (_, i) => ({
        id: i,
        left: `${Math.random() * 100}%`,
        delay: `${Math.random() * 1.4}s`,
        duration: `${2.4 + Math.random() * 2.1}s`,
        color: COLORS[i % COLORS.length],
        rot: Math.random() * 360,
      })),
    []
  );

  return (
    <div className="confetti-layer" aria-hidden="true">
      {pieces.map((p) => (
        <div
          key={p.id}
          className="confetti-piece"
          style={{
            left: p.left,
            background: p.color,
            animationDelay: p.delay,
            animationDuration: p.duration,
            transform: `rotate(${p.rot}deg)`,
          }}
        />
      ))}
    </div>
  );
};
