type Save = () => Promise<void>;

/**
 * Sends saves one at a time. A newer save of the same thing takes the place of one that still
 * waits, and a short rest after each save groups quick repeats.
 */
export class SaveQueue {
  readonly #failed: (error: unknown) => void;
  readonly #restTime: number;
  readonly #waiting = new Map<string, Save>();
  #running: Promise<boolean> | undefined;
  #skipRests = () => {};

  constructor(failed: (error: unknown) => void, restTime = 300) {
    this.#failed = failed;
    this.#restTime = restTime;
  }

  add(thing: string, save: Save): void {
    this.#waiting.set(thing, save);
    this.#running ??= this.#run();
  }

  /**
   * Goes on without rests. The promise becomes true when everything is saved, and false when a
   * save failed. There is none when nothing is being saved.
   */
  finish(): Promise<boolean> | undefined {
    this.#skipRests();
    return this.#running;
  }

  /** Sends what still waits right now. For a page that goes away and cannot wait for answers. */
  flush(): void {
    for (const save of this.#waiting.values()) save().catch(() => {});
    this.#waiting.clear();
  }

  async #run(): Promise<boolean> {
    const hurry = new Promise<void>((resolve) => (this.#skipRests = resolve));
    try {
      // A map also visits what is added to it on the way.
      for (const [thing, save] of this.#waiting) {
        this.#waiting.delete(thing);
        const rest = new Promise<void>((resolve) => setTimeout(resolve, this.#restTime));
        await Promise.all([save(), Promise.race([rest, hurry])]);
      }
      return true;
    } catch (error) {
      this.#waiting.clear();
      this.#failed(error);
      return false;
    } finally {
      this.#running = undefined;
    }
  }
}
