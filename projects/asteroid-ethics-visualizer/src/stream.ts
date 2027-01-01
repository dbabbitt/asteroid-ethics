import {
  parseStreamMessage,
  validateEventCatalog,
  type EventMessage,
  type InitMessage,
  type RobotKind,
  type StreamMessage,
} from "./types.ts";

export type StreamEventHandler = (msg: InitMessage | EventMessage) => void;
export type StreamErrorHandler = (error: Error) => void;

export async function decodeWebSocketPayload(data: unknown): Promise<string> {
  if (typeof data === "string") {
    return data;
  }
  if (data instanceof ArrayBuffer) {
    return new TextDecoder().decode(data);
  }
  if (typeof Blob !== "undefined" && data instanceof Blob) {
    return data.text();
  }
  return String(data);
}

export class StreamConsumer {
  private handlers: StreamEventHandler[] = [];
  private errorHandlers: StreamErrorHandler[] = [];
  private robotKindById: Record<string, RobotKind> = {};
  private streamMessageCount = 0;
  private closeTransport: (() => void) | undefined;
  private liveIngestSuspended = false;
  private webSocketIngestChain: Promise<void> = Promise.resolve();
  private lastIngestError: Error | undefined;

  getIngestError(): Error | undefined {
    return this.lastIngestError;
  }

  onEvent(handler: StreamEventHandler): void {
    this.handlers.push(handler);
  }

  onStreamError(handler: StreamErrorHandler): void {
    this.errorHandlers.push(handler);
  }

  disconnect(): void {
    this.suspendLiveIngest();
    this.closeTransport?.();
    this.closeTransport = undefined;
  }

  async connect(url: string): Promise<void> {
    this.disconnect();
    this.resetParserState();

    let parsed: URL;
    try {
      parsed = new URL(url);
    } catch {
      throw new Error(`invalid stream URL: ${url}`);
    }

    if (parsed.protocol === "ws:" || parsed.protocol === "wss:") {
      await this.connectWebSocket(url);
      return;
    }
    if (parsed.protocol === "http:" || parsed.protocol === "https:") {
      await this.connectEventSource(url);
      return;
    }
    throw new Error(`unsupported stream URL protocol: ${parsed.protocol}`);
  }

  async loadJsonl(file: File): Promise<void> {
    const text = await file.text();
    this.loadJsonlText(text);
  }

  loadJsonlText(text: string): StreamMessage[] {
    this.disconnect();
    this.resetParserState();

    const lines = text.split(/\r?\n/);
    const messages: StreamMessage[] = [];

    for (let index = 0; index < lines.length; index++) {
      const line = lines[index];
      if (line === undefined || line.trim().length === 0) {
        continue;
      }
      const lineNumber = index + 1;
      const message = this.ingestLine(line, lineNumber, messages.length);
      messages.push(message);
    }

    if (messages.length === 0) {
      throw new Error("stream must start with init");
    }

    return messages;
  }

  private resetParserState(): void {
    this.robotKindById = {};
    this.streamMessageCount = 0;
    this.lastIngestError = undefined;
    this.liveIngestSuspended = false;
    this.webSocketIngestChain = Promise.resolve();
  }

  private suspendLiveIngest(): void {
    this.liveIngestSuspended = true;
  }

  private enqueueWebSocketPayload(data: unknown): void {
    if (this.liveIngestSuspended) {
      return;
    }
    this.webSocketIngestChain = this.webSocketIngestChain
      .then(async () => {
        if (this.liveIngestSuspended) {
          return;
        }
        const text = await decodeWebSocketPayload(data);
        if (this.liveIngestSuspended) {
          return;
        }
        this.handleTransportPayload(text);
      })
      .catch((error: unknown) => {
        this.surfaceIngestError(error);
      });
  }

  private ingestLine(line: string, lineNumber: number, priorMessageCount: number): StreamMessage {
    let parsed: unknown;
    try {
      parsed = JSON.parse(line);
    } catch {
      throw new Error(`malformed JSONL at line ${lineNumber}`);
    }
    if (
      typeof parsed === "object" &&
      parsed !== null &&
      !Array.isArray(parsed) &&
      (parsed as { type?: unknown }).type === "init" &&
      priorMessageCount > 0
    ) {
      throw new Error(`stream must not contain a second init at line ${lineNumber}`);
    }
    const message = parseStreamMessage(parsed, lineNumber);
    if (priorMessageCount === 0 && message.type !== "init") {
      throw new Error(`stream must start with init at line ${lineNumber}`);
    }
    if (message.type === "init") {
      this.robotKindById = Object.fromEntries(message.robots.map((robot) => [robot.id, robot.kind]));
    } else {
      validateEventCatalog(message, this.robotKindById, lineNumber);
    }
    for (const handler of this.handlers) {
      handler(message);
    }
    return message;
  }

  private handleTransportPayload(raw: string): void {
    const line = raw.trim();
    if (line.length === 0) {
      return;
    }
    const lineNumber = ++this.streamMessageCount;
    this.ingestLine(line, lineNumber, lineNumber - 1);
  }

  private surfaceIngestError(error: unknown): void {
    this.suspendLiveIngest();
    const err = error instanceof Error ? error : new Error(String(error));
    this.lastIngestError = err;
    this.disconnect();
    for (const handler of this.errorHandlers) {
      handler(err);
    }
  }

  private connectWebSocket(url: string): Promise<void> {
    const WebSocketCtor = globalThis.WebSocket;
    if (WebSocketCtor === undefined) {
      throw new Error("WebSocket is not available in this environment");
    }

    return new Promise((resolve, reject) => {
      const socket = new WebSocketCtor(url);
      socket.binaryType = "blob";
      let settled = false;

      const fail = (error: Error): void => {
        if (settled) {
          return;
        }
        settled = true;
        socket.close();
        reject(error);
      };

      socket.addEventListener("open", () => {
        if (settled) {
          return;
        }
        settled = true;
        resolve();
      });

      socket.addEventListener("error", () => {
        fail(new Error(`WebSocket failed to connect to ${url}`));
      });

      socket.addEventListener("message", (event: MessageEvent) => {
        this.enqueueWebSocketPayload(event.data);
      });

      this.closeTransport = () => {
        socket.close();
      };
    });
  }

  private connectEventSource(url: string): Promise<void> {
    const EventSourceCtor = globalThis.EventSource;
    if (EventSourceCtor === undefined) {
      throw new Error("EventSource is not available in this environment");
    }

    return new Promise((resolve, reject) => {
      const source = new EventSourceCtor(url);
      let settled = false;

      const fail = (error: Error): void => {
        if (settled) {
          return;
        }
        settled = true;
        source.close();
        reject(error);
      };

      source.onopen = () => {
        if (settled) {
          return;
        }
        settled = true;
        resolve();
      };

      source.onerror = () => {
        if (settled) {
          return;
        }
        fail(new Error(`EventSource failed to connect to ${url}`));
      };

      source.onmessage = (event) => {
        if (this.liveIngestSuspended) {
          return;
        }
        try {
          this.handleTransportPayload(event.data);
        } catch (error) {
          this.surfaceIngestError(error);
        }
      };

      this.closeTransport = () => {
        source.close();
      };
    });
  }
}

export { parseStreamMessage } from "./types.ts";