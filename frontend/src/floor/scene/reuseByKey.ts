// Keeps one drawn object per key across floor reloads: objects whose key stays are updated in place, new keys get a new object, the others are destroyed.
import type { Container } from "pixi.js";

export function reuseByKey<Layout, Drawing extends Container>({
  existingDrawings,
  layouts,
  keyOf,
  create,
  update,
}: {
  existingDrawings: Map<string, Drawing>;
  layouts: readonly Layout[];
  keyOf: (layout: Layout) => string;
  create: (layout: Layout) => Drawing;
  update: (drawing: Drawing, layout: Layout) => void;
}): Map<string, Drawing> {
  const keptDrawings: Map<string, Drawing> = new Map<string, Drawing>();
  for (const layout of layouts) {
    const key: string = keyOf(layout);
    const drawing: Drawing | undefined = existingDrawings.get(key);
    if (drawing && !keptDrawings.has(key)) {
      update(drawing, layout);
      keptDrawings.set(key, drawing);
      existingDrawings.delete(key);
    } else if (!keptDrawings.has(key)) {
      keptDrawings.set(key, create(layout));
    }
  }
  for (const goneDrawing of existingDrawings.values()) {
    goneDrawing.destroy({ children: true });
  }
  existingDrawings.clear();
  return keptDrawings;
}
