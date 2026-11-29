# RelayChat Cloudflare Worker

Stateless, RAM-only WebSocket relay for RelayChat using Cloudflare Workers + Durable Objects (WebSocket Hibernation API).

- **Free Plan compatible**: Uses `new_sqlite_classes` in `wrangler.toml` (required for Durable Objects on Cloudflare's Free plan), while writing **zero** data to storage.
- **Zero history**: No KV, no D1, no R2, no Durable Object storage writes, and no payload logging.
- **Zero-knowledge**: Private DM and Group messages are encrypted end-to-end on the client with AES-256-CBC + HMAC-SHA256; invite keys are encrypted client-side with RSA-2048 OAEP. The Worker only relays opaque ciphertext.

## Deploy Steps

1. Install dependencies:
   ```powershell
   cd extensions/RelayChat/worker
   npm install
   ```

2. Authenticate Wrangler with your Cloudflare account:
   ```powershell
   npx wrangler login
   ```

3. (Optional) Bind your custom domain in `wrangler.toml`:
   ```toml
   routes = [
     { pattern = "chat.yourdomain.com", custom_domain = true }
   ]
   ```
   Or add the custom domain later in the Cloudflare Dashboard under **Workers & Pages -> relaychat-worker -> Settings -> Domains & Routes**.

4. Deploy:
   ```powershell
   npm run deploy
   ```

5. Verify:
   Open `https://chat.yourdomain.com/health` (or your `*.workers.dev` URL). It should return:
   ```json
   {"ok":true,"service":"relaychat","ephemeral":true}
   ```

6. Put `wss://chat.yourdomain.com` into RelayChat's Settings (or update the default URL in `Settings.cs` before releasing).
