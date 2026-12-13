// Keeps one drawn object per key across floor reloads: objects whose key stays are updated in place, new keys get a new object, the others are destroyed.
import type { Container } from "pixi.js";

export function reuseByKey<L, D extends Container>(
  existing: Map<string, D>,
  layouts: readonly L[],
  keyOf: (layout: L) => string,
  create: (layout: L) => D,
  update: (drawn: D, layout: L) => void,
): Map<string, D> {
  const kept = new Map<string, D>();
  for (const layout of layouts) {
    const key = keyOf(layout);
    const drawn = existing.get(key);
    if (drawn && !kept.has(key)) {
      update(drawn, layout);
      kept.set(key, drawn);
      existing.delete(key);
    } else if (!kept.has(key)) {
      kept.set(key, create(layout));
    }
  }
  for (const gone of existing.values()) {
    gone.destroy({ children: true });
  }
  existing.clear();
  return kept;
}
