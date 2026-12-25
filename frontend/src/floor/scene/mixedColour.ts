// A colour moved towards another, for lit and shaded edges and for tints.

/** `share` is how far to go: 0 keeps `colour`, 1 gives `towards`. */
export function mixedColour(colour: number, { towards, share }: { towards: number; share: number }): number {
  const channel = (shift: number) => Math.round(((colour >> shift) & 255) * (1 - share) + ((towards >> shift) & 255) * share);
  return (channel(16) << 16) | (channel(8) << 8) | channel(0);
}
