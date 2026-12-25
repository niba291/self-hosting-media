export type WatchProgressSender = (
  id: number,
  positionSecs: number,
  durationSecs: number,
) => Promise<unknown>;

interface ProgressQueue {
  pending: { positionSecs: number; durationSecs: number } | null;
  running: boolean;
}

const queues = new Map<number, ProgressQueue>();

export function enqueueWatchProgress(
  id: number,
  positionSecs: number,
  durationSecs: number,
  send: WatchProgressSender,
): void {
  let queue = queues.get(id);
  if (!queue) {
    queue = { pending: null, running: false };
    queues.set(id, queue);
  }
  queue.pending = { positionSecs, durationSecs };
  if (queue.running) {
    return;
  }
  queue.running = true;
  const current = queue;
  void (async () => {
    while (current.pending) {
      const next = current.pending;
      current.pending = null;
      try {
        await send(id, next.positionSecs, next.durationSecs);
      } catch {
        // A failed report is dropped; the next progress update will retry.
      }
    }
    current.running = false;
    if (queues.get(id) === current) {
      queues.delete(id);
    }
  })();
}
