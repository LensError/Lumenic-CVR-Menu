# RelayChat

Ephemeral, end-to-end encrypted cross-instance text chat for ChilloutVR, built for **LumenicMenu** (Quick Menu & Main Menu).

## Features
- **Cross-Instance Private DMs & Group Chats**: Encrypted end-to-end on your device with AES-256-CBC + HMAC-SHA256 (Encrypt-then-MAC), per-message replay protection (message ID deduplication + timestamp skew check), and optional 256-byte bucket padding.
- **Request-to-Message**: Send and accept encrypted DM or Group Chat requests directly in-game via ephemeral in-RAM RSA-2048 OAEP-SHA256 key exchange (strict 2048-bit modulus validation), or share `RC1:...` Room Codes out-of-band.
- **Zero History**: Messages exist only in RAM on both client and relay. Leaving a room or closing ChilloutVR wipes keys and messages completely.
- **First-Time Privacy Onboarding**: Nothing connects over the network until you review the disclosure, choose your request policy (`Friends Only`, `Everyone`, or `Nobody`), configure Public Lounge opt-in, and explicitly agree.
- **Opt-In Public Lounge**: Disabled by default, with Public Room notifications disabled by default.
- **Local Block & Mute**: Block any user locally to silence their requests and messages.
- **In-Menu Settings Only**: All RelayChat preferences are managed inside RelayChat's own Settings tab and are hidden from UIExpansionKit / external MelonPreferences UIs.

## Requirements
- [LumenicMenu](https://github.com/LensError/Lumenic-CVR-Menu) (MelonLoader mod)

## Network & Privacy Disclosure (GDPR / CVRMG Rule 5)
RelayChat makes **zero** network connections until you complete and agree to the first-time setup screen.

Once enabled, RelayChat connects over TLS (`wss://` required for all remote relays; `ws://` is permitted only for local loopback development) to `wss://relaychat-worker.lenserror.workers.dev` (hosted on Cloudflare Workers, or any self-hosted relay URL you configure in Settings):

- **What is sent**:
  - A one-way SHA-256 hash of your CVR User ID (your raw CVR UUID and friends list are never sent to the relay).
  - Your display name (defaults to your CVR username; overridable in Settings).
  - An ephemeral in-RAM RSA-2048 public key (regenerated on every game launch).
  - Opaque client-encrypted invite and chat message blobs.
- **What is stored or logged**:
  - **Nothing.** The Cloudflare Worker (`worker/src/index.ts`) is 100% open-source, uses RAM-only Durable Object WebSocket Hibernation, performs zero database/storage writes, and logs zero payloads or IP addresses.
  - Note: Cloudflare's network edge inherently processes connecting IP addresses at the TLS/routing layer, as with any HTTPS/WSS service.
- **Encryption & Trust Boundaries**:
  - Private DMs and Group Chats use random 256-bit room keys that never leave the participating clients in plaintext. The relay operator cannot read private messages.
  - The opt-in **Public Lounge** uses a shared public key so any opted-in user can read it while connected (still zero history).
  - Because the relay does not authenticate ChilloutVR account tokens, presence `userHash` values are self-asserted. For sensitive conversations, compare the room Safety Code or share `RC1:` Room Codes out-of-band.
  - Inside a shared room (and especially the Public Lounge), sender display names and hashes are authenticated only by the shared room key; local block/mute is therefore best-effort against determined spoofing in shared rooms.

## Disclaimer
RelayChat is provided **"AS IS"**, without warranty of any kind. Users are solely responsible for the content they send. All rooms are unmoderated; use the local Block/Mute controls or Friends Only setting as needed. You can disconnect, uninstall, or point RelayChat at your own self-hosted Cloudflare Worker (see `worker/README.md`) at any time.
