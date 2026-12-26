// The colours and the tile size of the drawn floor. The legend and the station panel read the item colours from here too.
import { AgeTone } from "../../api/servedList/AgeTone";
import { BeltState } from "../../api/servedList/BeltState";
import { StationState } from "../../api/servedList/StationState";

/** Pixels per tile in world space, before the camera's zoom. */
export const TILE: number = 40;

export const FONT_FAMILY: string = "system-ui, -apple-system, 'Segoe UI', Roboto, sans-serif";

export const floorColour: Record<"ground" | "tile" | "tileAlternate" | "seam" | "bolt" | "bay" | "bayEdge", number> = {
  ground: 0x111417,
  tile: 0x1a1e23,
  tileAlternate: 0x181c20,
  seam: 0x0d0f12,
  bolt: 0x2a3038,
  /** The painted bay under each line's row. */
  bay: 0x1e2329,
  bayEdge: 0x6f6640,
};

/** The colours of a belt, moving or stopped. */
export interface BeltColours {
  surface: number;
  slat: number;
  seam: number;
  chevron: number;
  rail: number;
  railLight: number;
  railDark: number;
  roller: number;
}

export const beltColour: Record<BeltState, BeltColours> = {
  [BeltState.Moving]: {
    surface: 0x24282e,
    slat: 0x2e333a,
    seam: 0x181b1f,
    chevron: 0x56606c,
    rail: 0x6a737f,
    railLight: 0x9099a5,
    railDark: 0x363c45,
    roller: 0x1d2025,
  },
  [BeltState.Stopped]: {
    surface: 0x2b2023,
    slat: 0x35272a,
    seam: 0x1c1416,
    chevron: 0x6e3c35,
    rail: 0x8c5444,
    railLight: 0xb0705c,
    railDark: 0x4a2a24,
    roller: 0x221719,
  },
};

/** What a thing casts on what lies under it. */
export const shadowColour: number = 0x000000;
/** Light falls from the top left: laid thinly over a thing or mixed into its colour, on the sides turned to the light and on those turned away from it. */
export const highlightColour: number = 0xffffff;
export const shadeColour: number = 0x000000;

/** A mask shows what it covers, whatever its colour. */
export const maskColour: number = 0xffffff;

export const machineColour: Record<
  "edge" | "body" | "bodyDark" | "plate" | "bay" | "slot" | "slotEdge" | "port" | "rotor" | "rotorHub" | "bolt",
  number
> = {
  edge: 0x15191e,
  body: 0x3a4350,
  bodyDark: 0x2b323c,
  plate: 0x46515f,
  bay: 0x1d2228,
  slot: 0x262c34,
  slotEdge: 0x5a6574,
  port: 0x0f1215,
  rotor: 0x9aa4b1,
  rotorHub: 0x2a3038,
  bolt: 0x7d8896,
};

/** One accent per machine silhouette, so lines are told apart at a glance; muted so the state colours stay the loudest. */
export const silhouetteAccent: number[] = [0x5a7fa8, 0x8a6aa6, 0x4f9a94, 0xa8835a];

export const stateColour: Record<StationState, number> = {
  [StationState.Running]: 0x4cc985,
  [StationState.Bottleneck]: 0xff5b47,
  [StationState.Blocked]: 0xf2b134,
  [StationState.Starved]: 0x8a93a0,
  [StationState.Idle]: 0x6fa8dc,
};

/** The simplified station block's body, a darker shade of the state colour. */
export const stateBlockColour: Record<StationState, number> = {
  [StationState.Running]: 0x1d4a33,
  [StationState.Bottleneck]: 0x5c1f19,
  [StationState.Blocked]: 0x5a4215,
  [StationState.Starved]: 0x2a2f36,
  [StationState.Idle]: 0x1f3347,
};

export const hazardColour: Record<"stripe" | "dark", number> = { stripe: 0xf2b134, dark: 0x1a1a1a };

/** Differ in lightness as well as hue: light blue, mid amber, dark red. */
export const toneColour: Record<AgeTone, number> = {
  [AgeTone.Within]: 0x93cff2,
  [AgeTone.UpToTwice]: 0xd88a1c,
  [AgeTone.Beyond]: 0x9c2a1e,
};

export const workItemColour: Record<"edge" | "warning" | "warningEdge", number> = {
  edge: 0xf1f3f6,
  warning: 0xffd640,
  warningEdge: 0x1a1a1a,
};

export const chestColour: Record<"body" | "seam" | "band" | "rivet", number> = {
  body: 0x4a4136,
  seam: 0x2e2822,
  band: 0x30353d,
  rivet: 0x9aa3ae,
};

/** The rocket silo: a concrete pad trimmed in brass, the dark pit and the rocket standing in it. */
export const siloColour: Record<"pad" | "trim" | "pit" | "rocket" | "fin", number> = {
  pad: 0x3b3a33,
  trim: 0xc9a54a,
  pit: 0x14181d,
  rocket: 0xe6e9ee,
  fin: 0xc8452f,
};

/** The items spilled beside a line: a stain on the ground and the items lying on it. */
export const spillColour: Record<"stain" | "workItem" | "workItemEdge", number> = {
  stain: 0x4a3a2c,
  workItem: 0xc3cad4,
  workItemEdge: 0x1d2127,
};

/** The body of a tank or a mailbox: its shell, the light falling on it and its shaded side. */
export interface ShellColours {
  shell: number;
  shellLight: number;
  shellDark: number;
}

/** A parked tank of a line: a squat tank lying on its side, its pipe, and bands whose colour tells the tanks of one line apart. */
export const parkedColour: ShellColours & { bands: number[] } & Record<"pipe" | "pipeDark", number> = {
  shell: 0x4f4a40,
  shellLight: 0x6a6456,
  shellDark: 0x2e2b25,
  bands: [0xd9a441, 0x5aa9e6, 0xc77dd6],
  pipe: 0x6f7a86,
  pipeDark: 0x2c333c,
};

/** An ore patch: darker ground and copper-coloured nuggets. */
export const oreColour: Record<"ground" | "nugget" | "nuggetLight", number> = {
  ground: 0x241d17,
  nugget: 0xb8683a,
  nuggetLight: 0xe0935c,
};

/** The defence around the floor: gun turrets, the biters they shoot and what is left of them. */
export const defenceColour: Record<
  "base" | "ring" | "gun" | "gunLight" | "barrel" | "tracer" | "flash" | "biter" | "biterLight" | "biterDark" | "blood" | "wall" | "wallLight" | "post" | "gate" | "gateEdge",
  number
> = {
  base: 0x4a5462,
  ring: 0x232a32,
  gun: 0x6f7986,
  gunLight: 0x8e98a5,
  barrel: 0xaab3bf,
  tracer: 0xffe27a,
  flash: 0xfff3b0,
  biter: 0xa98a52,
  biterLight: 0xc9aa6c,
  biterDark: 0x5a4326,
  blood: 0x5c2a3a,
  wall: 0x6b6f76,
  wallLight: 0x8b9098,
  post: 0x3a3f46,
  gate: 0xb8862e,
  gateEdge: 0x6e4f18,
};

/** The platform of a line that ships by train, the track beside it and the train standing on it. */
export const railColour: Record<
  "bed" | "sleeper" | "rail" | "platform" | "platformEdge" | "engine" | "engineDark" | "cab" | "wagon" | "wagonEdge" | "hold" | "tank" | "load" | "stripe" | "glass" | "lamp",
  number
> = {
  bed: 0x2a2622,
  sleeper: 0x5a4636,
  rail: 0x9aa3ae,
  platform: 0x45484d,
  platformEdge: 0xe0b83a,
  engine: 0xb8442e,
  engineDark: 0x6e2a1d,
  cab: 0x2b323c,
  wagon: 0x55606e,
  wagonEdge: 0x2b323c,
  hold: 0x1d2228,
  tank: 0x7a8794,
  load: 0xc9a54a,
  stripe: 0xe0b83a,
  glass: 0x9cc4e4,
  lamp: 0xfff3b0,
};

/** The belt of work items created by e-mail: a mailbox for a storage and a blue bay under the row. */
export const mailColour: ShellColours & Record<"bay" | "envelope" | "flag", number> = {
  shell: 0x2f6aa8,
  shellLight: 0x4f8dcc,
  shellDark: 0x1d4470,
  bay: 0x1d3a5c,
  envelope: 0xf1f3f6,
  flag: 0xd64b3a,
};

/** The storage tank: steel shell, the stored work as a fluid behind the sight glass, and the overflowing look. */
export const tankColour: ShellColours & Record<"hoop" | "glass" | "fluid" | "fluidLight" | "overflow" | "overflowLight" | "tick", number> = {
  shell: 0x46505c,
  shellLight: 0x5d6976,
  shellDark: 0x2c333c,
  hoop: 0x272d35,
  glass: 0x10161c,
  fluid: 0x3fa7b8,
  fluidLight: 0x7fd3df,
  overflow: 0xff7a45,
  overflowLight: 0xffb08a,
  tick: 0xc9d3df,
};

export const selectionColour: number = 0x5ee3ff;
export const hoverColour: number = 0xc9d3df;

export const textColour: Record<"strong" | "muted" | "warning", number> = {
  strong: 0xeef1f5,
  muted: 0xa3acb8,
  warning: 0xffb35c,
};

const HEXADECIMAL_BASE: number = 16;
const COLOUR_DIGIT_COUNT: number = 6;

/** For CSS: `#rrggbb`. */
export function cssColour(colour: number): string {
  return `#${colour.toString(HEXADECIMAL_BASE).padStart(COLOUR_DIGIT_COUNT, "0")}`;
}
