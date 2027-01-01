import type { EventMessage, StreamMessage } from "./types.ts";

const BASE_TICK_MS = 100;

export class PlaybackController {
  private readonly messages: readonly StreamMessage[];
  private index = 0;
  private playing = false;
  private speed = 1;
  private intervalId: ReturnType<typeof setInterval> | undefined;
  private compareTarget: EventMessage[] | undefined;

  constructor(messages: readonly StreamMessage[]) {
    if (messages.length === 0) {
      throw new Error("playback requires at least one stream message");
    }
    this.messages = messages;
  }

  get position(): number {
    return this.index;
  }

  get speedFactor(): number {
    return this.speed;
  }

  isPlaying(): boolean {
    return this.playing;
  }

  play(): void {
    if (this.playing) {
      return;
    }
    if (this.index >= this.messages.length - 1) {
      return;
    }
    this.playing = true;
    this.scheduleTick();
  }

  pause(): void {
    this.playing = false;
    this.clearTimer();
  }

  step(delta: number): void {
    if (delta === 0) {
      return;
    }
    if (!Number.isFinite(delta) || !Number.isInteger(delta)) {
      throw new Error("playback step delta must be a finite integer");
    }
    const max = this.messages.length - 1;
    this.index = Math.max(0, Math.min(max, this.index + delta));
    if (this.playing && this.index >= max) {
      this.pause();
    }
  }

  setSpeed(factor: number): void {
    if (!Number.isFinite(factor) || factor <= 0) {
      throw new Error("playback speed must be a positive finite number");
    }
    const wasPlaying = this.playing;
    if (wasPlaying) {
      this.pause();
    }
    this.speed = factor;
    if (wasPlaying) {
      this.play();
    }
  }

  compare(other: EventMessage[]): void {
    this.compareTarget = other;
  }

  getCompareTarget(): EventMessage[] | undefined {
    return this.compareTarget;
  }

  messageAt(position: number = this.index): StreamMessage | undefined {
    return this.messages[position];
  }

  private scheduleTick(): void {
    this.clearTimer();
    if (this.speed === 0) {
      return;
    }
    const delay = BASE_TICK_MS / this.speed;
    this.intervalId = setInterval(() => {
      if (this.index >= this.messages.length - 1) {
        this.pause();
        return;
      }
      this.index += 1;
      if (this.index >= this.messages.length - 1) {
        this.pause();
      }
    }, delay);
  }

  private clearTimer(): void {
    if (this.intervalId !== undefined) {
      clearInterval(this.intervalId);
      this.intervalId = undefined;
    }
  }
}