import { DurableObject } from "cloudflare:workers";

export interface Env {
  PRESENCE: DurableObjectNamespace<PresenceHub>;
  ROOMS: DurableObjectNamespace<ChatRoom>;
}

const ROOM_ID_RE = /^[A-Za-z0-9_-]{16,64}$/;
const USER_HASH_RE = /^[A-Za-z0-9_-]{16,64}$/;
const MAX_PRESENCE_BYTES = 4096;
const MAX_ROOM_BYTES = 8192;
const MAX_ROOM_PEERS = 64;
const MAX_PRESENCE_PEERS = 256;

interface PresenceAttachment {
  userHash: string;
  name: string;
  pubKey: string;
  acceptFrom: "friends" | "everyone" | "none";
  winStart: number;
  winCount: number;
}

interface RoomAttachment {
  sid: string;
  winStart: number;
  winCount: number;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === "/health") {
      return Response.json({
        ok: true,
        service: "relaychat",
        ephemeral: true,
      });
    }

    const upgrade = request.headers.get("Upgrade");
    if (!upgrade || upgrade.toLowerCase() !== "websocket") {
      return new Response("RelayChat WebSocket endpoint", { status: 426 });
    }

    if (url.pathname === "/ws/presence") {
      const id = env.PRESENCE.idFromName("global-v1");
      return env.PRESENCE.get(id).fetch(request);
    }

    if (url.pathname.startsWith("/ws/room/")) {
      const roomId = url.pathname.slice("/ws/room/".length);
      if (!ROOM_ID_RE.test(roomId)) {
        return new Response("Invalid room id", { status: 400 });
      }
      const id = env.ROOMS.idFromName(roomId);
      return env.ROOMS.get(id).fetch(request);
    }

    return new Response("Not found", { status: 404 });
  },
};

function sanitizeString(value: unknown, maxLen: number): string {
  if (typeof value !== "string") return "";
  return value.trim().slice(0, maxLen);
}

function checkRateLimit(
  att: { winStart: number; winCount: number },
  maxPerWindow: number,
  windowMs: number
): boolean {
  const now = Date.now();
  if (now - att.winStart > windowMs) {
    att.winStart = now;
    att.winCount = 1;
    return true;
  }
  att.winCount += 1;
  return att.winCount <= maxPerWindow;
}

function safeSend(ws: WebSocket, payload: string): void {
  try {
    ws.send(payload);
  } catch {
    // Ignore closed or broken sockets
  }
}

/**
 * Ephemeral Presence & Encrypted Invite Hub.
 * Stores ZERO data to ctx.storage and logs ZERO payloads or IPs.
 * Chat invites carry client-side RSA-OAEP encrypted room keys that this Worker cannot decrypt.
 */
export class PresenceHub extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    // Handle application pings at the edge without waking the Durable Object from hibernation.
    this.ctx.setWebSocketAutoResponse(
      new WebSocketRequestResponsePair('{"t":"ping"}', '{"t":"pong"}')
    );
  }

  async fetch(_request: Request): Promise<Response> {
    if (this.ctx.getWebSockets().length >= MAX_PRESENCE_PEERS) {
      return new Response("Presence hub full", { status: 503 });
    }

    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);

    this.ctx.acceptWebSocket(server);
    const initial: PresenceAttachment = {
      userHash: "",
      name: "",
      pubKey: "",
      acceptFrom: "friends",
      winStart: Date.now(),
      winCount: 0,
    };
    server.serializeAttachment(initial);

    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws: WebSocket, message: string | ArrayBuffer): Promise<void> {
    if (typeof message !== "string" || message.length > MAX_PRESENCE_BYTES) {
      return;
    }

    const att = (ws.deserializeAttachment() as PresenceAttachment | null) ?? {
      userHash: "",
      name: "",
      pubKey: "",
      acceptFrom: "friends",
      winStart: Date.now(),
      winCount: 0,
    };

    if (!checkRateLimit(att, 12, 2000)) {
      ws.serializeAttachment(att);
      return;
    }

    let data: Record<string, unknown>;
    try {
      data = JSON.parse(message) as Record<string, unknown>;
    } catch {
      ws.serializeAttachment(att);
      return;
    }

    const type = data.t;
    if (type === "ping") {
      ws.serializeAttachment(att);
      safeSend(ws, '{"t":"pong"}');
      return;
    }

    if (type === "hello") {
      const userHash = sanitizeString(data.userHash, 64);
      const name = sanitizeString(data.name, 32);
      const pubKey = sanitizeString(data.pubKey, 768);
      const rawAccept = sanitizeString(data.acceptFrom, 16);

      if (!USER_HASH_RE.test(userHash) || !name || !pubKey) {
        ws.serializeAttachment(att);
        return;
      }

      const acceptFrom: PresenceAttachment["acceptFrom"] =
        rawAccept === "everyone" || rawAccept === "none" ? rawAccept : "friends";

      let replacedSocket: WebSocket | undefined;

      // Reject hijacking an already-active session with a different public key
      for (const other of this.ctx.getWebSockets()) {
        if (other === ws) continue;
        const otherAtt = other.deserializeAttachment() as PresenceAttachment | null;
        if (otherAtt && otherAtt.userHash === userHash) {
          if (otherAtt.pubKey === pubKey) {
            replacedSocket = other;
            try {
              other.close(1000, "Replaced by same session");
            } catch {
              // ignore
            }
          } else {
            ws.serializeAttachment(att);
            safeSend(ws, '{"t":"err","code":"in_use"}');
            try {
              ws.close(1008, "Session already active");
            } catch {
              // ignore
            }
            return;
          }
        }
      }

      const changed =
        att.userHash !== userHash ||
        att.name !== name ||
        att.pubKey !== pubKey ||
        att.acceptFrom !== acceptFrom ||
        replacedSocket !== undefined;

      att.userHash = userHash;
      att.name = name;
      att.pubKey = pubKey;
      att.acceptFrom = acceptFrom;
      ws.serializeAttachment(att);

      if (changed) {
        this.broadcastPeers(replacedSocket);
      }
      return;
    }

    if (!att.userHash) {
      ws.serializeAttachment(att);
      return;
    }

    if (type === "req") {
      const to = sanitizeString(data.to, 64);
      const reqId = sanitizeString(data.reqId, 64);
      const blob = sanitizeString(data.blob, 2048);

      ws.serializeAttachment(att);
      if (!USER_HASH_RE.test(to) || !reqId || !blob || to === att.userHash) {
        return;
      }

      for (const target of this.ctx.getWebSockets()) {
        const targetAtt = target.deserializeAttachment() as PresenceAttachment | null;
        if (!targetAtt || targetAtt.userHash !== to) continue;

        if (targetAtt.acceptFrom === "none") {
          safeSend(
            ws,
            JSON.stringify({ t: "req_res", from: to, reqId, accepted: false })
          );
          return;
        }

        safeSend(
          target,
          JSON.stringify({
            t: "req",
            from: att.userHash,
            fromName: att.name,
            reqId,
            blob,
          })
        );
        return;
      }

      // Target not online
      safeSend(
        ws,
        JSON.stringify({ t: "req_res", from: to, reqId, accepted: false })
      );
      return;
    }

    if (type === "req_res") {
      const to = sanitizeString(data.to, 64);
      const reqId = sanitizeString(data.reqId, 64);
      const accepted = Boolean(data.accepted);

      ws.serializeAttachment(att);
      if (!USER_HASH_RE.test(to) || !reqId) {
        return;
      }

      for (const target of this.ctx.getWebSockets()) {
        const targetAtt = target.deserializeAttachment() as PresenceAttachment | null;
        if (targetAtt && targetAtt.userHash === to) {
          safeSend(
            target,
            JSON.stringify({
              t: "req_res",
              from: att.userHash,
              fromName: att.name,
              reqId,
              accepted,
            })
          );
          return;
        }
      }
      return;
    }

    ws.serializeAttachment(att);
  }

  async webSocketClose(ws: WebSocket): Promise<void> {
    try {
      ws.close(1000, "Closed");
    } catch {
      // ignore
    }
    this.broadcastPeers(ws);
  }

  async webSocketError(ws: WebSocket): Promise<void> {
    try {
      ws.close(1011, "Error");
    } catch {
      // ignore
    }
    this.broadcastPeers(ws);
  }

  private broadcastPeers(exclude?: WebSocket): void {
    const sockets = this.ctx.getWebSockets();
    const seen = new Set<string>();
    const peers: Array<{
      userHash: string;
      name: string;
      pubKey: string;
      acceptFrom: string;
    }> = [];

    for (const sock of sockets) {
      if (sock === exclude) continue;
      const att = sock.deserializeAttachment() as PresenceAttachment | null;
      if (!att || !att.userHash || seen.has(att.userHash)) continue;
      seen.add(att.userHash);
      peers.push({
        userHash: att.userHash,
        name: att.name,
        pubKey: att.pubKey,
        acceptFrom: att.acceptFrom,
      });
    }

    const payload = JSON.stringify({ t: "peers", peers });
    for (const sock of sockets) {
      if (sock === exclude) continue;
      safeSend(sock, payload);
    }
  }
}

/**
 * Ephemeral Room Relay.
 * Broadcasts opaque client-encrypted payloads only.
 * Stores ZERO data to ctx.storage and logs ZERO payloads or IPs.
 */
export class ChatRoom extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    // Handle application pings at the edge without waking the Durable Object from hibernation.
    this.ctx.setWebSocketAutoResponse(
      new WebSocketRequestResponsePair('{"t":"ping"}', '{"t":"pong"}')
    );
  }

  async fetch(_request: Request): Promise<Response> {
    if (this.ctx.getWebSockets().length >= MAX_ROOM_PEERS) {
      return new Response("Room full", { status: 503 });
    }

    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);

    this.ctx.acceptWebSocket(server);
    const att: RoomAttachment = {
      sid: crypto.randomUUID(),
      winStart: Date.now(),
      winCount: 0,
    };
    server.serializeAttachment(att);

    this.broadcastPeerCount();
    return new Response(null, { status: 101, webSocket: client });
  }

  async webSocketMessage(ws: WebSocket, message: string | ArrayBuffer): Promise<void> {
    if (typeof message !== "string" || message.length > MAX_ROOM_BYTES) {
      return;
    }

    const att = (ws.deserializeAttachment() as RoomAttachment | null) ?? {
      sid: "",
      winStart: Date.now(),
      winCount: 0,
    };

    if (!checkRateLimit(att, 10, 2000)) {
      ws.serializeAttachment(att);
      return;
    }
    ws.serializeAttachment(att);

    let data: Record<string, unknown>;
    try {
      data = JSON.parse(message) as Record<string, unknown>;
    } catch {
      return;
    }

    if (data.t === "ping") {
      safeSend(ws, '{"t":"pong"}');
      return;
    }

    if (data.t === "msg" && typeof data.p === "string" && data.p.length > 0 && data.p.length <= 7000) {
      const outbound = JSON.stringify({ t: "msg", p: data.p });
      for (const peer of this.ctx.getWebSockets()) {
        if (peer === ws) continue;
        safeSend(peer, outbound);
      }
    }
  }

  async webSocketClose(ws: WebSocket): Promise<void> {
    try {
      ws.close(1000, "Closed");
    } catch {
      // ignore
    }
    this.broadcastPeerCount(ws);
  }

  async webSocketError(ws: WebSocket): Promise<void> {
    try {
      ws.close(1011, "Error");
    } catch {
      // ignore
    }
    this.broadcastPeerCount(ws);
  }

  private broadcastPeerCount(exclude?: WebSocket): void {
    const sockets = this.ctx.getWebSockets();
    let count = 0;
    for (const sock of sockets) {
      if (sock !== exclude) count += 1;
    }
    const payload = JSON.stringify({ t: "peers", count });
    for (const sock of sockets) {
      if (sock === exclude) continue;
      safeSend(sock, payload);
    }
  }
}
