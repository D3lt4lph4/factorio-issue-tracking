// Why a typed key cannot be taken; null when it can.

/** JavaScript puts such keys before all others, whatever the order written, and the order of lines and clients matters. */
export const WHOLE_NUMBER_KEY_MESSAGE: string = "a key cannot be a whole number: the order would be lost; add a letter, for example line-10";

export function isWholeNumberKey(key: string): boolean {
  return /^\d+$/.test(key);
}

/** `otherKeys` are the keys of the other lines, or of the other clients. */
export function keyRefusal(typedKey: string, otherKeys: string[]): string | null {
  if (typedKey === "") {
    return "a key cannot be empty";
  }
  if (isWholeNumberKey(typedKey)) {
    return WHOLE_NUMBER_KEY_MESSAGE;
  }
  return otherKeys.includes(typedKey) ? `the key ${typedKey} is already taken` : null;
}

/** The name of a factory is its key; capitals do not tell two apart. */
export function factoryNameRefusal(typedName: string, otherFactoryNames: string[]): string | null {
  if (typedName === "") {
    return "a factory needs a name";
  }
  const isTaken: boolean = otherFactoryNames.some((factoryName: string): boolean => factoryName.trim().toLowerCase() === typedName.toLowerCase());
  return isTaken ? `another factory is already named ${typedName}` : null;
}
