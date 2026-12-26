// The storage selected on the floor (by tapping its tank), named by its line; null when none is.
import { type Ref, ref } from "vue";

export interface StorageSelection {
  lineKey: string;
}

export const selectedStorage: Ref<StorageSelection | null> = ref(null);
