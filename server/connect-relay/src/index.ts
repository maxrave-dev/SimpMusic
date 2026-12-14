/**
 * SimpMusic Connect relay.
 *
 * One Durable Object per device group. Devices of a group open a WebSocket to
 *   GET /v1/groups/<groupId>/ws?device=<deviceId>
 * and the object forwards opaque payloads between them. The relay never sees
 * content: payloads are encrypted on the device with the group's secret
 * (AES-256-GCM), and <groupId> is a SHA-256 of that secret, so it reveals nothing.
 *
 * Wire format (JSON text frames):
 *   client -> relay  {"t":"msg","to":"<deviceId>"?,"d":"<base64>"}   (no "to" = everyone else)
 *   relay  -> client {"t":"hello","you":"<id>","peers":["<id>",...]}
 *                    {"t":"join","id":"<id>"} | {"t":"leave","id":"<id>"}
 *                    {"t":"msg","from":"<id>","d":"<base64>"}
 *                    {"t":"err","m":"<reason>"}
 *   "ping" -> "pong" is answered without waking the object (keep-alive).
 *
 * Uses the WebSocket Hibernation API so idle groups cost nothing.
 */
import { DurableObject } from "cloudflare:workers";

export interface Env {
  GROUPS: DurableObjectNamespace<DeviceGroup>;
}

const GROUP_ID = /^[0-9a-f]{64}$/;
const DEVICE_ID = /^[A-Za-z0-9_-]{1,64}$/;
const MAX_DEVICES = 16;
const MAX_MESSAGE_BYTES = 64 * 1024;
const PROTOCOL_VERSION = 1;

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === "/" || url.pathname === "/health") {
      return Response.json({ service: "simpmusic-connect-relay", protocol: PROTOCOL_VERSION });
    }

    const match = url.pathname.match(/^\/v1\/groups\/([^/]+)\/ws$/);
    if (!match) return new Response("Not found", { status: 404 });

    const groupId = match[1];
    const deviceId = url.searchParams.get("device") ?? "";
    if (!GROUP_ID.test(groupId)) return new Response("Bad group id", { status: 400 });
    if (!DEVICE_ID.test(deviceId)) return new Response("Bad device id", { status: 400 });
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") {
      return new Response("Expected WebSocket upgrade", { status: 426 });
    }

    const stub = env.GROUPS.get(env.GROUPS.idFromName(groupId));
    return stub.fetch(request);
  },
};

type Attachment = { device: string };

export class DeviceGroup extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    // Answered by the runtime itself: keep-alives never wake a hibernated group.
    this.ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));
  }

  async fetch(request: Request): Promise<Response> {
    const deviceId = new URL(request.url).searchParams.get("device")!;

    // A device that reconnects replaces its previous socket instead of appearing twice.
    for (const old of this.ctx.getWebSockets(deviceId)) {
      try {
        old.close(4000, "replaced");
      } catch {
        // already closing
      }
    }

    const others = this.peers().filter((id) => id !== deviceId);
    if (others.length >= MAX_DEVICES) {
      return new Response("Too many devices in this group", { status: 429 });
    }

    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.ctx.acceptWebSocket(server, [deviceId]);
    server.serializeAttachment({ device: deviceId } satisfies Attachment);

    server.send(JSON.stringify({ t: "hello", you: deviceId, peers: others, v: PROTOCOL_VERSION }));
    this.broadcast({ t: "join", id: deviceId }, deviceId);

    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws: WebSocket, message: string | ArrayBuffer): Promise<void> {
    const from = this.deviceOf(ws);
    if (!from) return;

    if (typeof message !== "string") {
      return this.error(ws, "text frames only");
    }
    if (message.length > MAX_MESSAGE_BYTES) {
      return this.error(ws, "message too large");
    }

    let parsed: { t?: unknown; to?: unknown; d?: unknown };
    try {
      parsed = JSON.parse(message);
    } catch {
      return this.error(ws, "invalid json");
    }
    if (parsed.t !== "msg" || typeof parsed.d !== "string") {
      return this.error(ws, "unknown message");
    }

    const out = JSON.stringify({ t: "msg", from, d: parsed.d });
    if (typeof parsed.to === "string") {
      const targets = this.ctx.getWebSockets(parsed.to);
      if (targets.length === 0) return this.error(ws, `device offline: ${parsed.to}`);
      for (const target of targets) this.safeSend(target, out);
    } else {
      for (const other of this.ctx.getWebSockets()) {
        if (other !== ws) this.safeSend(other, out);
      }
    }
  }

  async webSocketClose(ws: WebSocket, code: number, _reason: string, _wasClean: boolean): Promise<void> {
    this.left(ws, code);
  }

  async webSocketError(ws: WebSocket): Promise<void> {
    this.left(ws, 1011);
  }

  private left(ws: WebSocket, code: number) {
    const device = this.deviceOf(ws);
    try {
      ws.close(code === 1005 || code === 1006 ? 1000 : code, "bye");
    } catch {
      // already closed
    }
    // A socket closed because the same device reconnected must not announce a leave.
    if (!device || code === 4000) return;
    const stillHere = this.ctx.getWebSockets(device).some((s) => s !== ws);
    if (!stillHere) this.broadcast({ t: "leave", id: device }, device);
  }

  private peers(): string[] {
    const ids = new Set<string>();
    for (const ws of this.ctx.getWebSockets()) {
      const id = this.deviceOf(ws);
      if (id) ids.add(id);
    }
    return [...ids];
  }

  private deviceOf(ws: WebSocket): string | null {
    const att = ws.deserializeAttachment() as Attachment | null;
    return att?.device ?? null;
  }

  private broadcast(payload: unknown, except: string) {
    const text = JSON.stringify(payload);
    for (const ws of this.ctx.getWebSockets()) {
      if (this.deviceOf(ws) !== except) this.safeSend(ws, text);
    }
  }

  private error(ws: WebSocket, m: string) {
    this.safeSend(ws, JSON.stringify({ t: "err", m }));
  }

  private safeSend(ws: WebSocket, text: string) {
    try {
      ws.send(text);
    } catch {
      // socket went away between lookup and send; its close handler cleans up
    }
  }
}
