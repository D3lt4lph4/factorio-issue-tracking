// Keeps one drawn object per key across floor reloads: objects whose key stays are updated in place, new keys get a new object, the others are destroyed.
import type { Container } from "pixi.js";

export function reuseByKey<Layout, Drawing extends Container>({
  existing,
  layouts,
  keyOf,
  create,
  update,
}: {
  existing: Map<string, Drawing>;
  layouts: readonly Layout[];
  keyOf: (layout: Layout) => string;
  create: (layout: Layout) => Drawing;
  update: (drawing: Drawing, layout: Layout) => void;
}): Map<string, Drawing> {
  const kept: Map<string, Drawing> = new Map<string, Drawing>();
  for (const layout of layouts) {
    const key: string = keyOf(layout);
    const drawing: Drawing | undefined = existing.get(key);
    if (drawing && !kept.has(key)) {
      update(drawing, layout);
      kept.set(key, drawing);
      existing.delete(key);
    } else if (!kept.has(key)) {
      kept.set(key, create(layout));
    }
  }
  for (const goneDrawing of existing.values()) {
    goneDrawing.destroy({ children: true });
  }
  existing.clear();
  return kept;
}
