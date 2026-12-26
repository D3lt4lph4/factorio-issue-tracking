// A colour moved towards another, for lit and shaded edges and for tints.

/** A colour is one number, 0xRRGGBB: each channel is eight of its bits. */
const RED_BIT_OFFSET: number = 16;
const GREEN_BIT_OFFSET: number = 8;
const BLUE_BIT_OFFSET: number = 0;
const FULL_CHANNEL_LEVEL: number = 255;

/** `share` is how far to go: 0 keeps `colour`, 1 gives `towards`. */
export function mixedColour(colour: number, { towards, share }: { towards: number; share: number }): number {
  const channel = (shift: number): number => Math.round(((colour >> shift) & FULL_CHANNEL_LEVEL) * (1 - share) + ((towards >> shift) & FULL_CHANNEL_LEVEL) * share);
  return (channel(RED_BIT_OFFSET) << RED_BIT_OFFSET) | (channel(GREEN_BIT_OFFSET) << GREEN_BIT_OFFSET) | channel(BLUE_BIT_OFFSET);
}
