# SimpMusic Connect relay

A small server that passes messages between the devices of one SimpMusic Connect group.
It runs on Cloudflare's free plan (Workers + Durable Objects, WebSocket hibernation) and
**never sees what anyone plays**: every message is encrypted on the device with the group's
key (AES-256-GCM), and the group id is only a hash of that key.

## Deploy (once)

1. Create a Cloudflare account.
2. Install Node.js 20 or newer.
3. From this folder:
   ```
   npm install
   npx wrangler login
   npx wrangler deploy
   ```
4. Wrangler prints an address like `https://simpmusic-connect-relay.<account>.workers.dev`.
   Put it in `ConnectPrefs.DEFAULT_SERVER_URL` (core, `data/.../connect/ConnectPrefs.kt`) so new
   installs need nothing but the group code, or type it on the Devices page.

To deploy from CI instead, run `npx wrangler deploy` with the `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` environment variables set (a token with the "Edit Cloudflare Workers" template).

## Run locally

```
npx wrangler dev --port 8787     # one terminal
npm test                         # another
```

## Protocol

`GET /v1/groups/<groupId>/ws?device=<deviceId>` opens the WebSocket.
`groupId` = 64 hex characters (SHA-256 of the group key), `deviceId` = 1-64 characters `[A-Za-z0-9_-]`.

| Direction | Message |
|---|---|
| device → relay | `{"t":"msg","to":"<id>"?,"d":"<base64>"}` (no `to` = every other device) |
| relay → device | `{"t":"hello","you":"<id>","peers":[...],"v":1}` on join |
| | `{"t":"join","id":"<id>"}` / `{"t":"leave","id":"<id>"}` |
| | `{"t":"msg","from":"<id>","d":"<base64>"}` |
| | `{"t":"err","m":"<reason>"}` |

The text `ping` gets `pong` without waking the server (keep-alive).
Limits: 16 devices per group, 64 KB per message. A device that reconnects replaces its old
connection without a `leave`.
