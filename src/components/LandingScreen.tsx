import React, { useState } from 'react';
import { Bell, Globe, Link2, Search, Sparkles, Users, Wifi } from 'lucide-react';
import { isTauriApp } from '../net';

interface LandingScreenProps {
  initialName: string;
  initialAddress: string;
  initialCode?: string;
  busy: boolean;
  onHost: (name: string, port: number) => void;
  onJoin: (name: string, address: string, code: string) => void;
  onFindGame: (name: string) => void;
}

export const LandingScreen: React.FC<LandingScreenProps> = ({
  initialName,
  initialAddress,
  initialCode = '',
  busy,
  onHost,
  onJoin,
  onFindGame,
}) => {
  const [name, setName] = useState(initialName);
  const [port, setPort] = useState(7777);
  const [address, setAddress] = useState(initialAddress);
  const [code, setCode] = useState(initialCode.toUpperCase().slice(0, 4));
  const desktop = isTauriApp();
  const hasInviteCode = initialCode.trim().length === 4;

  const canHost = name.trim().length > 0 && !busy;
  const canJoin = name.trim().length > 0 && code.trim().length === 4 && !busy;

  return (
    <div className="landing-wrap">
      <div className="hero">
        <div className="hero-kicker">
          {hasInviteCode
            ? `You're invited to room ${initialCode.toUpperCase()}!`
            : 'Quick-fire wordplay • Free to play in any browser'}
        </div>
        <h1 className="hero-title">
          CUE <span className="accent">CLASH</span>
        </h1>
        <p className="hero-sub">
          Guide your crew to a surprise word pair before the clock runs out.
          Don&apos;t say <strong>“umm” or “uh”</strong>: the other crew listens
          for either and can ring in.
        </p>
      </div>

      {/* Player name */}
      <div
        className="card"
        style={{ maxWidth: 460, width: '100%', margin: '0 auto' }}
      >
        <label className="label" htmlFor="player-name">
          Your Display Name
        </label>
        <input
          id="player-name"
          className="input"
          autoFocus={hasInviteCode}
          placeholder="e.g. Sam, Alex, PizzaWizard..."
          maxLength={24}
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
      </div>

      <div className="card matchmaking-card">
        <div>
          <h2 className="landing-card-title">
            <Search size={24} color="var(--orbit-accent)" />
            Find a Public Game
          </h2>
          <p style={{ margin: 0, fontWeight: 700, color: 'var(--muted)' }}>
            {desktop
              ? 'Public matchmaking is available on the browser version.'
              : 'Join an open lobby automatically, or start one if none are waiting.'}
          </p>
        </div>
        <button
          type="button"
          className="btn btn-slate btn-lg"
          disabled={!canHost || desktop}
          onClick={() => onFindGame(name.trim())}
        >
          <Search size={20} />
          {busy ? 'Finding a Game...' : 'Find Me a Game'}
        </button>
      </div>

      {/* Join & Host (prioritize Join if arriving via invite link!) */}
      <div className="landing-grid">
        <div
          className="card"
          style={{
            background: 'var(--orbit-soft)',
            order: hasInviteCode ? 1 : 2,
          }}
        >
          <h2 className="landing-card-title">
            <Users size={24} color="var(--orbit-accent)" />
            Join by Code
          </h2>
          <p style={{ margin: '0 0 14px', fontWeight: 700, color: '#273a3d' }}>
            {hasInviteCode
              ? 'Room code is pre-filled from your invite link — just enter your name and jump in!'
              : desktop
              ? 'Enter the host computer’s IP address and the 4-letter Room Code.'
              : 'Enter the 4-letter Room Code from your host to jump right in.'}
          </p>

          <div style={{ display: 'flex', flexDirection: 'column', gap: 10, marginBottom: 14 }}>
            {desktop && (
              <div>
                <label className="label" htmlFor="host-addr">
                  Host IP / Server Address
                </label>
                <input
                  id="host-addr"
                  className="input"
                  placeholder="e.g. 192.168.1.42:7777"
                  value={address}
                  onChange={(e) => setAddress(e.target.value)}
                />
              </div>
            )}
            <div>
              <label className="label" htmlFor="room-code">
                Room Code
              </label>
              <input
                id="room-code"
                className="input input-code"
                placeholder="ABCD"
                maxLength={4}
                value={code}
                onChange={(e) =>
                  setCode(e.target.value.toUpperCase().replace(/[^A-Z0-9]/g, ''))
                }
              />
            </div>
          </div>

          <button
            type="button"
            className="btn btn-teal btn-lg"
            style={{ width: '100%' }}
            disabled={!canJoin}
            onClick={() => onJoin(name.trim(), desktop ? address.trim() : '', code.trim())}
          >
            {hasInviteCode ? <Link2 size={20} /> : <Wifi size={20} />}
            {busy ? 'Joining...' : 'Join Room'}
          </button>
        </div>

        <div
          className="card"
          style={{
            background: 'var(--comet-soft)',
            order: hasInviteCode ? 2 : 1,
          }}
        >
          <h2 className="landing-card-title">
            <Sparkles size={24} color="var(--comet)" />
            Create a Private Lobby
          </h2>
          <p style={{ margin: '0 0 14px', fontWeight: 700, color: '#3b3240' }}>
            {desktop
              ? 'Starts a built-in server right inside this app. Friends join with your IP or browser link.'
              : 'Create a private room and share its invite link only with the people you choose.'}
          </p>

          {desktop && (
            <div style={{ marginBottom: 14 }}>
              <label className="label" htmlFor="host-port">
                Server Port (LAN / Tailscale / Port-Forward)
              </label>
              <input
                id="host-port"
                type="number"
                min={1024}
                max={65535}
                className="input"
                value={port}
                onChange={(e) => setPort(Number(e.target.value) || 7777)}
              />
            </div>
          )}

          <button
            type="button"
            className="btn btn-pink btn-lg"
            style={{ width: '100%' }}
            disabled={!canHost}
            onClick={() => onHost(name.trim(), port)}
          >
            <Bell size={20} />
            {busy ? 'Starting...' : 'Create Private Lobby'}
          </button>
        </div>
      </div>

      {/* Quick explainer */}
      <div className="landing-rules-strip">
        <div className="mini-step">
          <strong>1. Surprise Word Pairs</strong>
          One clue-giver sees a quirky pair; the crew has to name both before
          time runs out.
        </div>
        <div className="mini-step">
          <strong>2. Listen for a Slip</strong>
          The rival crew can ring in when they hear “umm,” “uh,” or a broken
          house rule.
        </div>
        <div className="mini-step">
          <strong>3. Play from Your Browser</strong>
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
            <Globe size={14} /> Windows, Linux, Mac &amp; phones
          </span>{' '}
          can join the same room from an invite link.
        </div>
      </div>
    </div>
  );
};
