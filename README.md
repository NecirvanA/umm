# Can't Say Umm! (Multiplayer Party Game)

A fast, vibrant multiplayer web game inspired by **You Can't Say "Umm"** — plays right in **any browser** on Windows, Linux, macOS, and phones with **one-click invite links** (`?room=ABCD`), plus an optional native desktop app (Tauri v2).

## Play with Friends Right Now (Browser)

### Option A: Local / Same Wi-Fi (or Tailscale)
```bash
bun run start
```
1. Open **`http://localhost:7777`** in your browser.
2. Enter your name and click **Create Room**.
3. Click **Copy Invite Link** in the lobby and send it to friends!
   - On the same Wi-Fi, share `http://<your-lan-ip>:7777/?room=ABCD`.
   - Over the internet without port forwarding, install [Tailscale](https://tailscale.com) or use Option B below.

### Option B: Put It Online (Free HTTPS URL — Best for Friends!)
This repo includes ready-to-deploy configs for **Render**, **Fly.io**, and **Docker** so friends anywhere can click a single `https://.../?room=ABCD` link with zero setup:

- **Render (Blueprint):** push this repo to GitHub → connect on [render.com](https://render.com) → **New → Blueprint** → uses `render.yaml` automatically!
- **Fly.io:**
  ```bash
  fly launch
  fly deploy
  ```
- **Docker:**
  ```bash
  docker build -t cant-say-umm .
  docker run -p 7777:7777 cant-say-umm
  ```
- **Quick temporary public link (no deploy needed!):** while `bun run start` is running locally, expose port `7777` with Cloudflare Tunnel:
  ```bash
  cloudflared tunnel --url http://localhost:7777
  ```
  Send the generated `https://*.trycloudflare.com` link to your friends!

## How to Play
1. **Host** creates a room and clicks **Copy Invite Link**.
2. Friends open the link (the **4-letter Room Code** is pre-filled!), type their name, and click **Join Room**.
3. Split into **Pink Team** and **Slate Team**.
4. **Sabotage Draft:** each team secretly picks **3 Rule Cards** from 6 options to plant on the opposing team's yellow spaces.
5. **Active Turn:**
   - **Describer** gets a Stack A + Stack B combo (e.g. *Sweaty Badger*) and presses `Enter` (**GOT IT! (+1)**) or `S` (**SKIP**).
   - **Guessers** see hidden card backs (server-enforced!) and shout guesses on voice chat or in the Guess Box.
   - **Opposing Team (Bell Guards)** slam the **Desk Bell** (`Space`) whenever they hear *"umm"*, *"err"*, *"ah"*, or a broken rule to score **+1**!
6. Crossing yellow spaces unlocks planted Rule Cards that stack for the rest of the game. First team to the finish star wins!

## Optional Desktop App (Tauri v2)
If you ever want native Windows `.exe`/`.msi` or Linux `.AppImage`/`.deb` builds:
```bash
bun run desktop        # dev mode
bun run desktop:build  # release installer
```
Automated cross-platform desktop builds are configured in `.github/workflows/build.yml`.

## Verify Locally
```bash
bun run build
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features
```
# umm
