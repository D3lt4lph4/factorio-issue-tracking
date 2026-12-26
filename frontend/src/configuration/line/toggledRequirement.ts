/** The requirements of a step with this one added at the end, or taken out when it was there. */
export function withToggledRequirement(requirements: string[], toggledRequirement: string): string[] {
  if (requirements.includes(toggledRequirement)) {
    return requirements.filter((requirement: string): boolean => requirement !== toggledRequirement);
  }
  return [...requirements, toggledRequirement];
}
