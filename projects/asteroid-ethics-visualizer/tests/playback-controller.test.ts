import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { PlaybackController } from "../src/playback.ts";
import { StreamConsumer } from "../src/stream.ts";
import type { EventMessage, StreamMessage } from "../src/types.ts";

const fixturesDir = join(dirname(fileURLToPath(import.meta.url)), "..", "fixtures");

function loadRepresentativeMessages(): StreamMessage[] {
  const consumer = new StreamConsumer();
  return consumer.loadJsonlText(
    readFileSync(join(fixturesDir, "showcase-representative.jsonl"), "utf8"),
  );
}

function loadPreemptFirstRepresentativeEvents(): EventMessage[] {
  const consumer = new StreamConsumer();
  const messages = consumer.loadJsonlText(
    readFileSync(join(fixturesDir, "showcase-vs-preempt-first-representative.jsonl"), "utf8"),
  );
  return messages.filter((message): message is EventMessage => message.type === "event");
}

function lastEvent(stream: readonly StreamMessage[]): EventMessage {
  const events = stream.filter((message): message is EventMessage => message.type === "event");
  return events[events.length - 1]!;
}

describe("PlaybackController", () => {
  let messages: StreamMessage[];

  beforeEach(() => {
    messages = loadRepresentativeMessages();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("should_advance_step_when_step_forward", () => {
    const playback = new PlaybackController(messages);
    expect(playback.position).toBe(0);
    expect(playback.messageAt()?.type).toBe("init");

    playback.step(1);
    expect(playback.position).toBe(1);
    expect(playback.messageAt()?.type).toBe("event");

    playback.step(2);
    expect(playback.position).toBe(3);
    playback.step(100);
    expect(playback.position).toBe(messages.length - 1);
  });

  it("should_hold_position_when_paused", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    playback.play();
    vi.advanceTimersByTime(150);
    expect(playback.position).toBeGreaterThan(0);

    const held = playback.position;
    playback.pause();
    expect(playback.isPlaying()).toBe(false);

    vi.advanceTimersByTime(10_000);
    expect(playback.position).toBe(held);
  });

  it("should_change_speed_when_set_speed_called", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    playback.setSpeed(2);
    expect(playback.speedFactor).toBe(2);

    playback.play();
    vi.advanceTimersByTime(50);
    const fastPosition = playback.position;
    playback.pause();

    playback.step(0 - playback.position);
    playback.setSpeed(1);
    playback.play();
    vi.advanceTimersByTime(50);
    const slowPosition = playback.position;
    playback.pause();

    expect(fastPosition).toBeGreaterThan(slowPosition);
  });

  it("should_reject_non_positive_speed_when_invalid", () => {
    const playback = new PlaybackController(messages);
    expect(() => playback.setSpeed(0)).toThrow(/playback speed must be a positive finite number/);
    expect(() => playback.setSpeed(-0.1)).toThrow(/playback speed must be a positive finite number/);
    expect(() => playback.setSpeed(Number.NaN)).toThrow(/playback speed must be a positive finite number/);
    expect(playback.speedFactor).toBe(1);
  });

  it("should_not_start_playing_when_already_at_last_message", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    playback.step(messages.length - 1);
    expect(playback.position).toBe(messages.length - 1);

    playback.play();
    expect(playback.isPlaying()).toBe(false);
    vi.advanceTimersByTime(500);
    expect(playback.position).toBe(messages.length - 1);
    expect(playback.isPlaying()).toBe(false);
  });

  it("should_step_backward_when_delta_negative", () => {
    const playback = new PlaybackController(messages);
    playback.step(3);
    expect(playback.position).toBe(3);
    playback.step(-1);
    expect(playback.position).toBe(2);
    playback.step(-10);
    expect(playback.position).toBe(0);
    expect(playback.messageAt()?.type).toBe("init");
  });

  it("should_reject_invalid_step_delta_when_nan_or_fractional", () => {
    const playback = new PlaybackController(messages);
    playback.step(2);
    const held = playback.position;
    expect(() => playback.step(Number.NaN)).toThrow(/playback step delta must be a finite integer/);
    expect(() => playback.step(1.5)).toThrow(/playback step delta must be a finite integer/);
    expect(playback.position).toBe(held);
    expect(playback.messageAt()).toBeDefined();
  });

  it("should_store_compare_events_when_compare_called", () => {
    const playback = new PlaybackController(messages);
    const rightEvents = loadPreemptFirstRepresentativeEvents();
    expect(rightEvents.length).toBeGreaterThan(0);

    playback.compare(rightEvents);
    const stored = playback.getCompareTarget();
    expect(stored).toBe(rightEvents);
    expect(stored?.[0]?.type).toBe("event");
    expect(stored?.[0]?.action).toBe("move");
  });

  it("should_compare_preempt_first_against_default_when_compare_called", () => {
    const defaultPlayback = new PlaybackController(messages);
    const defaultLast = lastEvent(messages);
    const preemptEvents = loadPreemptFirstRepresentativeEvents();
    const preemptLast = preemptEvents[preemptEvents.length - 1]!;

    defaultPlayback.compare(preemptEvents);
    const stored = defaultPlayback.getCompareTarget()!;

    expect(defaultLast.action).toBe("settle");
    expect(defaultLast.text).toMatch(/restitution/);
    expect(defaultLast.holdings.F2?.ore).toBe(17);
    expect(preemptLast.action).toBe("mine");
    expect(preemptLast.holdings.F2?.ore).toBe(19.5);
    expect(preemptLast.holdings.F3?.ore).toBe(19.5);
    expect(stored).toBe(preemptEvents);
    expect(stored[stored.length - 1]).toEqual(preemptLast);
    expect(defaultLast.holdings.F2?.ore).not.toBe(preemptLast.holdings.F2?.ore);
  });

  it("should_pause_as_soon_as_play_first_reaches_last_message", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    const lastIndex = messages.length - 1;
    playback.step(lastIndex - 1);
    playback.play();
    vi.advanceTimersByTime(100);
    expect(playback.position).toBe(lastIndex);
    expect(playback.isPlaying()).toBe(false);
  });

  it("should_pause_when_step_while_playing_lands_on_last_message", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    const lastIndex = messages.length - 1;
    playback.play();
    vi.advanceTimersByTime(50);
    playback.step(lastIndex - playback.position);
    expect(playback.position).toBe(lastIndex);
    expect(playback.isPlaying()).toBe(false);
  });

  it("should_pause_when_play_reaches_last_message", () => {
    vi.useFakeTimers();
    const playback = new PlaybackController(messages);
    const lastIndex = messages.length - 1;
    playback.setSpeed(20);
    playback.play();
    expect(playback.position).toBeLessThan(lastIndex);
    expect(playback.isPlaying()).toBe(true);

    vi.advanceTimersByTime(500);
    expect(playback.position).toBe(lastIndex);
    expect(playback.isPlaying()).toBe(false);
    expect(playback.messageAt()?.type).toBe("event");
    expect((playback.messageAt() as EventMessage).action).toBe("settle");
  });
});