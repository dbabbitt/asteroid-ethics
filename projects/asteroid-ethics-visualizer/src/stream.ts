import {
  parseStreamMessage,
  validateEventCatalog,
  type EventMessage,
  type InitMessage,
  type RobotKind,
  type StreamMessage,
} from "./types.ts";

export type StreamEventHandler = (msg: InitMessage | EventMessage) => void;

export class StreamConsumer {
  private handlers: StreamEventHandler[] = [];

  onEvent(handler: StreamEventHandler): void {
    this.handlers.push(handler);
  }

  async connect(url: string): Promise<void> {
    void url;
    throw new Error("WebSocket connect is not implemented yet");
  }

  async loadJsonl(file: File): Promise<void> {
    const text = await file.text();
    this.loadJsonlText(text);
  }

  loadJsonlText(text: string): StreamMessage[] {
    const lines = text.split(/\r?\n/);
    const messages: StreamMessage[] = [];
    let robotKindById: Record<string, RobotKind> = {};

    for (let index = 0; index < lines.length; index++) {
      const line = lines[index];
      if (line === undefined || line.trim().length === 0) {
        continue;
      }
      const lineNumber = index + 1;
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
        messages.length > 0
      ) {
        throw new Error(`stream must not contain a second init at line ${lineNumber}`);
      }
      const message = parseStreamMessage(parsed, lineNumber);
      if (messages.length === 0 && message.type !== "init") {
        throw new Error(`stream must start with init at line ${lineNumber}`);
      }
      if (message.type === "init") {
        robotKindById = Object.fromEntries(message.robots.map((robot) => [robot.id, robot.kind]));
      } else {
        validateEventCatalog(message, robotKindById, lineNumber);
      }
      messages.push(message);
      for (const handler of this.handlers) {
        handler(message);
      }
    }

    if (messages.length === 0) {
      throw new Error("stream must start with init");
    }

    return messages;
  }
}

export { parseStreamMessage } from "./types.ts";