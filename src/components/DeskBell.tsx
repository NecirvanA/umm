import React, { useState } from 'react';

interface DeskBellProps {
  disabled?: boolean;
  cooldownMs?: number;
  onRing: () => void;
}

export const DeskBell: React.FC<DeskBellProps> = ({
  disabled = false,
  cooldownMs = 0,
  onRing,
}) => {
  const [pressed, setPressed] = useState(false);

  const handleClick = () => {
    if (disabled || cooldownMs > 0) return;
    setPressed(true);
    onRing();
    window.setTimeout(() => setPressed(false), 180);
  };

  return (
    <div className="bell-wrap">
      <button
        type="button"
        className={`bell-button ${pressed ? 'pressed' : ''}`}
        disabled={disabled || cooldownMs > 0}
        onClick={handleClick}
        aria-label="Ring when someone says umm or uh"
      >
        <svg width="200" height="148" viewBox="0 0 200 148" fill="none">
          {/* Shockwave rings when pressed */}
          {pressed && (
            <>
              <ellipse
                cx="100"
                cy="74"
                rx="78"
                ry="54"
                stroke="#ef4444"
                strokeWidth="5"
                strokeDasharray="10 8"
              />
              <path
                d="M28 32L12 18M172 32L188 18M100 10V0"
                stroke="#181822"
                strokeWidth="5"
                strokeLinecap="round"
              />
            </>
          )}
          {/* Ground shadow */}
          <ellipse cx="100" cy="132" rx="76" ry="12" fill="rgba(24,24,34,0.18)" />
          {/* Plunger stem */}
          <rect
            x="91"
            y={pressed ? 34 : 22}
            width="18"
            height="18"
            rx="4"
            fill="#181822"
          />
          {/* Plunger button */}
          <rect
            x="76"
            y={pressed ? 24 : 12}
            width="48"
            height="14"
            rx="7"
            fill="#ffcf33"
            stroke="#181822"
            strokeWidth="4"
          />
          {/* Bell dome */}
          <path
            d="M32 104C32 60 62 38 100 38C138 38 168 60 168 104H32Z"
            fill="#ef4444"
            stroke="#181822"
            strokeWidth="5"
            strokeLinejoin="round"
          />
          {/* Dome specular shine */}
          <path
            d="M54 88C56 68 69 54 86 50"
            stroke="#fecaca"
            strokeWidth="8"
            strokeLinecap="round"
          />
          {/* Label */}
          <text
            x="100"
            y="89"
            textAnchor="middle"
            fill="#fff"
            fontFamily="Fredoka, Trebuchet MS, sans-serif"
            fontWeight="900"
            fontSize="26"
            letterSpacing="1"
          >
            DING!
          </text>
          {/* Base plate */}
          <rect
            x="22"
            y="104"
            width="156"
            height="24"
            rx="12"
            fill="var(--ink)"
            stroke="#181822"
            strokeWidth="5"
          />
          <rect x="34" y="111" width="132" height="6" rx="3" fill="#475569" />
        </svg>
      </button>
      <div style={{ fontWeight: 900, fontSize: '0.9rem', color: '#5b5e6e' }}>
        {cooldownMs > 0
          ? `Cooldown ${(cooldownMs / 1000).toFixed(1)}s`
          : 'Press SPACE or ring when you hear “umm” or “uh”!'}
      </div>
    </div>
  );
};
