# Cue Clash

A quick-fire word-clue game for friends. Give your crew clues to a surprise
word pair while the clock ticks; the other crew listens for “umm” or “uh” and
can ring in. Create a room in your browser and share the invite link to play.

## Install and run

You need [Bun](https://bun.sh/docs/installation), [Rust](https://www.rust-lang.org/tools/install) (including Cargo), and [cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/) installed.

```bash
git clone https://github.com/NecirvanA/umm.git
cd umm
bun install
bun run start
```

The first run builds the game and starts a temporary Cloudflare tunnel. When the public `https://*.trycloudflare.com` URL appears in the terminal, open it, create a room, and send your room invite link to your friends. Keep the terminal running while you play; press **Ctrl+C** to stop the server and link.
