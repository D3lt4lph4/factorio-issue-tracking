// A name as it is written on the floor: its first letter a capital, the rest as configured.

export function capitalised(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}
