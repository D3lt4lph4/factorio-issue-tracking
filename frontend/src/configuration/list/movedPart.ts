export interface ListMove {
  movedIndex: number;
  /** The position it takes; what stood there, and what is between, shifts by one towards the position left. */
  takenIndex: number;
}

export function withMovedPart<Part>(parts: Part[], { movedIndex, takenIndex }: ListMove): Part[] {
  const partsWithoutMoved: Part[] = parts.filter((_: Part, partIndex: number): boolean => partIndex !== movedIndex);
  return [...partsWithoutMoved.slice(0, takenIndex), ...parts.slice(movedIndex, movedIndex + 1), ...partsWithoutMoved.slice(takenIndex)];
}
