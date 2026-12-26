// The team member chosen in the filter; null means everyone.
import { type Ref, ref } from "vue";

export const selectedTeamMember: Ref<string | null> = ref(null);
