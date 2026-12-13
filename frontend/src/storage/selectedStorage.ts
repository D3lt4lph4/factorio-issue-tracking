// The storage selected on the floor (by tapping its tank), named by its line; null when none is. A station and a storage are never selected together.
import { ref } from "vue";

export interface StorageSelection {
  lineKey: string;
}

export const selectedStorage = ref<StorageSelection | null>(null);
