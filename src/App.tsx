import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Bell, Volume2, VolumeX } from 'lucide-react';
import { sound } from './audio';
import {
  GameSocket,
  getHostServerInfo,
  getSavedAddress,
  getSavedDeviceId,
  getSavedName,
  getSavedToken,
  isTauriApp,
  normalizeWsUrl,
  saveAddress,
  saveName,
  saveToken,
  startHostServer,
} from './net';
import { GameEvent, RoomView, ServerInfo, ServerMessage } from './types';
import { LandingScreen } from './components/LandingScreen';
import { LobbyScreen } from './components/LobbyScreen';
import { RuleDraftScreen } from './components/RuleDraftScreen';
import { GameScreen } from './components/GameScreen';
import { TurnSummaryModal } from './components/TurnSummaryModal';
import { WinnerScreen } from './components/WinnerScreen';

export const App: React.FC = () => {
  const [room, setRoom] = useState<RoomView | null>(null);
  const [serverInfo, setServerInfo] = useState<ServerInfo | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [banner, setBanner] = useState<GameEvent | null>(null);
  const [muted, setMuted] = useState(false);
  const [shakeKey, setShakeKey] = useState(0);
  const [showHomeConfirm, setShowHomeConfirm] = useState(false);
  const [holdingLeave, setHoldingLeave] = useState(false);

  const [initialRoomCode, setInitialRoomCode] = useState(() =>
    typeof window !== 'undefined'
      ? (new URLSearchParams(window.location.search).get('room') || '')
          .toUpperCase()
          .replace(/[^A-Z0-9]/g, '')
          .slice(0, 4)
      : ''
  );

  const socketRef = useRef<GameSocket | null>(null);
  const lastEventIdRef = useRef<number>(0);
  const lastTickSecRef = useRef<number>(999);
  const bannerTimerRef = useRef<number | null>(null);
  const leaveHoldTimerRef = useRef<number | null>(null);

  const showError = useCallback((msg: string) => {
    setError(msg);
    window.setTimeout(() => {
      setError((prev) => (prev === msg ? null : prev));
    }, 3600);
  }, []);

  const handleServerEvent = useCallback((nextRoom: RoomView) => {
    // Countdown tick sounds during last 10s
    if (nextRoom.phase === 'turn_active') {
      const secs = Math.ceil(nextRoom.remainingMs / 1000);
      if (secs <= 10 && secs > 0 && secs < lastTickSecRef.current) {
        sound.playTick(secs <= 3);
      }
      lastTickSecRef.current = secs;
    } else {
      lastTickSecRef.current = 999;
    }

    const ev = nextRoom.lastEvent;
    if (ev && ev.id !== lastEventIdRef.current) {
      lastEventIdRef.current = ev.id;
      if (ev.kind === 'bell') {
        sound.playBell();
        setShakeKey((k) => k + 1);
      } else if (ev.kind === 'correct') {
        sound.playCorrect();
      } else if (ev.kind === 'skip') {
        sound.playSkip();
      } else if (ev.kind === 'rule_unlocked') {
        sound.playRuleUnlock();
      } else if (ev.kind === 'turn_start') {
        sound.playTurnStart();
      } else if (ev.kind === 'turn_end') {
        sound.playTimeUp();
      } else if (ev.kind === 'winner') {
        sound.playWinner();
      }

      if (ev.kind !== 'info') {
        setBanner(ev);
        if (bannerTimerRef.current !== null) {
          clearTimeout(bannerTimerRef.current);
        }
        bannerTimerRef.current = window.setTimeout(() => {
          setBanner(null);
        }, ev.kind === 'rule_unlocked' ? 3200 : 2100);
      }
    }
  }, []);

  const createSocket = useCallback(() => {
    if (socketRef.current) {
      socketRef.current.close();
    }
    const sock = new GameSocket(
      (msg: ServerMessage) => {
        if (msg.type === 'joined') {
          saveToken(msg.sessionToken);
          setBusy(false);
        } else if (msg.type === 'state') {
          handleServerEvent(msg.room);
          setRoom(msg.room);
          setBusy(false);
        } else if (msg.type === 'error') {
          showError(msg.message);
          setBusy(false);
        }
      },
      (status) => {
        if (status === 'closed') {
          setRoom((curr) => {
            if (curr) showError('Disconnected from server.');
            return null;
          });
          setBusy(false);
        }
      }
    );
    socketRef.current = sock;
    return sock;
  }, [handleServerEvent, showError]);

  useEffect(() => {
    // Load server info if opened from the embedded web server
    if (!isTauriApp()) {
      getHostServerInfo()
        .then((info) => {
          if (info) setServerInfo(info);
        })
        .catch(() => {});
    }
    return () => {
      socketRef.current?.close();
      if (bannerTimerRef.current !== null) clearTimeout(bannerTimerRef.current);
      if (leaveHoldTimerRef.current !== null) {
        clearTimeout(leaveHoldTimerRef.current);
      }
    };
  }, []);

  const handleHost = async (name: string, port: number) => {
    sound.unlock();
    saveName(name);
    setBusy(true);
    try {
      let wsUrl: string;
      if (isTauriApp()) {
        const info = await startHostServer(port);
        if (info) {
          setServerInfo(info);
          wsUrl = `ws://127.0.0.1:${info.port}/ws`;
        } else {
          wsUrl = `ws://127.0.0.1:${port}/ws`;
        }
      } else {
        wsUrl = normalizeWsUrl('');
        getHostServerInfo()
          .then((info) => {
            if (info) setServerInfo(info);
          })
          .catch(() => {});
      }

      const sock = createSocket();
      await sock.connect(wsUrl);
      sock.send({
        type: 'create_room',
        name,
        sessionToken: getSavedToken() || undefined,
        deviceId: getSavedDeviceId(),
      });
    } catch (err) {
      showError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };

  const handleJoin = async (name: string, address: string, code: string) => {
    sound.unlock();
    saveName(name);
    if (address) saveAddress(address);
    setBusy(true);
    try {
      const wsUrl = normalizeWsUrl(address);
      const sock = createSocket();
      await sock.connect(wsUrl);
      sock.send({
        type: 'join_room',
        code,
        name,
        sessionToken: getSavedToken() || undefined,
        deviceId: getSavedDeviceId(),
      });
    } catch (err) {
      showError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };

  const handleFindGame = async (name: string) => {
    if (isTauriApp()) {
      showError('Public matchmaking is available in the browser version.');
      return;
    }

    sound.unlock();
    saveName(name);
    setBusy(true);
    try {
      const sock = createSocket();
      await sock.connect(normalizeWsUrl(''));
      sock.send({
        type: 'find_public_game',
        name,
        sessionToken: getSavedToken() || undefined,
        deviceId: getSavedDeviceId(),
      });
    } catch (err) {
      showError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };

  const sendAction = useCallback((payload: Record<string, unknown>) => {
    sound.unlock();
    socketRef.current?.send(payload);
  }, []);

  const handleLeave = () => {
    socketRef.current?.close();
    socketRef.current = null;
    setRoom(null);
    setBanner(null);
    setShowHomeConfirm(false);
    setInitialRoomCode('');
    const url = new URL(window.location.href);
    url.searchParams.delete('room');
    window.history.replaceState({}, '', `${url.pathname}${url.search}${url.hash}`);
  };

  const stopLeaveHold = () => {
    if (leaveHoldTimerRef.current !== null) {
      clearTimeout(leaveHoldTimerRef.current);
      leaveHoldTimerRef.current = null;
    }
    setHoldingLeave(false);
  };

  const cancelHomeConfirm = () => {
    stopLeaveHold();
    setShowHomeConfirm(false);
  };

  const startLeaveHold = () => {
    if (leaveHoldTimerRef.current !== null) return;
    setHoldingLeave(true);
    leaveHoldTimerRef.current = window.setTimeout(() => {
      leaveHoldTimerRef.current = null;
      setHoldingLeave(false);
      handleLeave();
    }, 1600);
  };

  const toggleMute = () => {
    const next = !muted;
    setMuted(next);
    sound.muted = next;
  };

  return (
    <div className="app-shell">
      <header className="topbar">
        <button
          type="button"
          className="brand-mini brand-home-button"
          disabled={!room}
          aria-label="Return to Cue Clash home"
          title={room ? 'Return home' : 'Cue Clash'}
          onClick={() => room && setShowHomeConfirm(true)}
        >
          <div className="brand-badge">
            <Bell size={18} color="var(--comet)" strokeWidth={2.8} />
          </div>
          <span>CUE CLASH</span>
        </button>

        <div className="topbar-right">
          {room && (
            <>
              <span className="pill pill-code">{room.code}</span>
              <span className={`pill ${room.isPublic ? 'pill-slate' : 'pill-code'}`}>
                {room.isPublic ? 'Public Lobby' : 'Private Lobby'}
              </span>
              <span
                className={`pill ${
                  room.youTeam === 'pink' ? 'pill-pink' : 'pill-slate'
                }`}
              >
                {room.youTeam === 'pink' ? 'Comet Team' : 'Orbit Team'}
              </span>
            </>
          )}
          <button
            type="button"
            className="btn btn-sm btn-icon"
            onClick={toggleMute}
            title={muted ? 'Unmute sounds' : 'Mute sounds'}
          >
            {muted ? <VolumeX size={18} /> : <Volume2 size={18} />}
          </button>
        </div>
      </header>

      {showHomeConfirm && (
        <div
          className="modal-backdrop"
          role="presentation"
          onMouseDown={(event) => {
            if (event.target === event.currentTarget) cancelHomeConfirm();
          }}
        >
          <div
            className="modal-card home-confirm-card"
            role="dialog"
            aria-modal="true"
            aria-labelledby="leave-room-title"
            aria-describedby="leave-room-description"
            onKeyDown={(event) => {
              if (event.key === 'Escape') cancelHomeConfirm();
            }}
          >
            <div className="label">Leave Room</div>
            <h2 id="leave-room-title">Are you sure?</h2>
            <p id="leave-room-description">
              You’ll leave this room and return home. Hold the button for 1.6
              seconds to confirm.
            </p>
            <div className="action-bar">
              <button
                type="button"
                className={`btn btn-red btn-lg hold-confirm-button ${
                  holdingLeave ? 'holding' : ''
                }`}
                aria-label="Hold to confirm leaving this room"
                onPointerDown={(event) => {
                  if (event.button === 0) startLeaveHold();
                }}
                onPointerUp={stopLeaveHold}
                onPointerLeave={stopLeaveHold}
                onPointerCancel={stopLeaveHold}
                onKeyDown={(event) => {
                  if (
                    (event.key === ' ' || event.key === 'Enter') &&
                    !event.repeat
                  ) {
                    event.preventDefault();
                    startLeaveHold();
                  }
                }}
                onKeyUp={(event) => {
                  if (event.key === ' ' || event.key === 'Enter') {
                    stopLeaveHold();
                  }
                }}
              >
                <span>
                  {holdingLeave ? 'Keep holding...' : 'Hold to confirm'}
                </span>
              </button>
              <button
                type="button"
                className="btn btn-lg"
                autoFocus
                onClick={cancelHomeConfirm}
              >
                Stay in Room
              </button>
            </div>
          </div>
        </div>
      )}

      {banner && (
        <div key={banner.id} className={`event-banner ${banner.kind}`}>
          <div className="event-banner-title">{banner.title}</div>
          {banner.subtitle && (
            <div className="event-banner-sub">{banner.subtitle}</div>
          )}
        </div>
      )}

      {!room && (
        <LandingScreen
          initialName={getSavedName()}
          initialAddress={getSavedAddress()}
          initialCode={initialRoomCode}
          busy={busy}
          onHost={handleHost}
          onJoin={handleJoin}
          onFindGame={handleFindGame}
        />
      )}

      {room && room.phase === 'lobby' && (
        <LobbyScreen
          room={room}
          serverInfo={serverInfo}
          onAction={sendAction}
          onLeave={handleLeave}
        />
      )}

      {room && room.phase === 'rule_draft' && (
        <RuleDraftScreen room={room} onAction={sendAction} />
      )}

      {room &&
        (room.phase === 'turn_ready' ||
          room.phase === 'turn_active' ||
          room.phase === 'turn_summary') && (
          <>
            <GameScreen
              room={room}
              shakeKey={shakeKey}
              onAction={sendAction}
            />
            {room.phase === 'turn_summary' && (
              <TurnSummaryModal room={room} onAction={sendAction} />
            )}
          </>
        )}

      {room && room.phase === 'game_over' && (
        <WinnerScreen room={room} onAction={sendAction} />
      )}

      {error && <div className="error-toast">{error}</div>}
    </div>
  );
};

export default App;
