// Writes what a tree of display objects draws as text, one paragraph per object, so that two drawings can be compared to the last number.
// An object starts with its place in the tree and its class. What has Pixi's default value is left out: position 0 0, scale 1 1, rotation 0,
// alpha 1, visible, anchor 0 0. Under a Graphics stands every fill and stroke with the shapes it paints; colours are hexadecimal.
import { type Container, type ConvertedStrokeStyle, type FillInstruction, type GraphicsContext, type StrokeInstruction, type TextStyle, type Texture, Graphics, Matrix, Sprite, Text, TilingSprite, type PathInstruction, type ContainerChild } from "pixi.js";

/** The paragraph of every display object, by its place in the tree ("0/3/2" is the third child of the fourth child of the first child). */
export type WrittenDrawing = Map<string, string>;

type GraphicsInstruction = GraphicsContext["instructions"][number];

/** Enough decimals to show any change of a drawn value, too few to show the noise of floating point arithmetic. */
const DECIMAL_COUNT: number = 6;

function writtenNumber(value: number): string {
  // Adding 0 turns -0 into 0.
  return String(Number(value.toFixed(DECIMAL_COUNT)) + 0);
}

function writtenPoint({ x, y }: { x: number; y: number }): string {
  return `${writtenNumber(x)} ${writtenNumber(y)}`;
}

function writtenColour(colour: number): string {
  return `#${colour.toString(16).padStart(6, "0")}`;
}

function writtenArgument(argument: unknown): string {
  if (typeof argument === "number") {
    return writtenNumber(argument);
  }
  if (Array.isArray(argument)) {
    return `[${argument.map(writtenArgument).join(" ")}]`;
  }
  if (argument instanceof Matrix) {
    const { a, b, c, d, tx, ty }: Matrix = argument;
    return `matrix ${writtenArgument([a, b, c, d, tx, ty])}`;
  }
  return JSON.stringify(argument);
}

/** Pixi fills up the arguments a shape was not given with nothing, or with the transform that changes nothing. */
function isLeftOut(argument: unknown): boolean {
  return argument === undefined || argument === null || (argument instanceof Matrix && argument.isIdentity());
}

function writtenInstruction(instruction: GraphicsInstruction): string {
  if (instruction.action === "texture") {
    throw new Error("The floor draws no texture inside a Graphics: writing one is not foreseen.");
  }
  const { style, path }: FillInstruction["data"] | StrokeInstruction["data"] = instruction.data;
  const styleWords: string[] = [instruction.action, writtenColour(style.color), `alpha ${writtenNumber(style.alpha)}`];
  if (instruction.action === "stroke") {
    const { width, cap, join, alignment, miterLimit }: ConvertedStrokeStyle = instruction.data.style;
    styleWords.push(`width ${writtenNumber(width)}`, `cap ${cap}`, `join ${join}`, `alignment ${alignment}`, `miter ${miterLimit}`);
  }
  const shapes: string[] = path.instructions.map(({ action, data: shapeArguments }: PathInstruction): string =>
    [action, ...(shapeArguments as unknown[]).filter((argument: unknown): boolean => !isLeftOut(argument)).map(writtenArgument)].join(" "),
  );
  return `  ${styleWords.join(" ")}: ${shapes.join(", ")}`;
}

export function writtenGraphics(graphics: Graphics): string[] {
  return graphics.context.instructions.map(writtenInstruction);
}

function writtenText(text: Text): string[] {
  const { fontFamily, fontSize, fontWeight, fill, align, letterSpacing, lineHeight, wordWrap, wordWrapWidth }: TextStyle = text.style;
  return [
    `  text ${JSON.stringify(text.text)} resolution ${text.resolution}`,
    `  style size ${fontSize} weight ${fontWeight} fill ${writtenColour(fill as number)} align ${align} letter spacing ${writtenNumber(letterSpacing)} line height ${writtenNumber(lineHeight)} wrap ${
      wordWrap ? writtenNumber(wordWrapWidth) : "none"
    } font ${JSON.stringify(fontFamily)}`,
  ];
}

function writtenTexture(texture: Texture): string {
  return `  texture ${texture.label}`;
}

function writtenContent(displayObject: Container): string[] {
  if (displayObject instanceof Graphics) {
    return writtenGraphics(displayObject);
  }
  if (displayObject instanceof Text) {
    return writtenText(displayObject);
  }
  if (displayObject instanceof TilingSprite) {
    const { width, height, tilePosition, tileScale }: TilingSprite = displayObject;
    return [`${writtenTexture(displayObject.texture)} size ${writtenNumber(width)} ${writtenNumber(height)} tiles from ${writtenPoint(tilePosition)} tile scale ${writtenPoint(tileScale)}`];
  }
  if (displayObject instanceof Sprite) {
    return [writtenTexture(displayObject.texture)];
  }
  return [];
}

function writtenDisplayObject(displayObject: Container, treePlace: string): string {
  const { position, scale, rotation, alpha, visible, mask }: Container = displayObject;
  const words: string[] = [treePlace, displayObject.constructor.name];
  if (position.x !== 0 || position.y !== 0) {
    words.push(`at ${writtenPoint(position)}`);
  }
  if (scale.x !== 1 || scale.y !== 1) {
    words.push(`scale ${writtenPoint(scale)}`);
  }
  if (rotation !== 0) {
    words.push(`rotation ${writtenNumber(rotation)}`);
  }
  if (alpha !== 1) {
    words.push(`alpha ${writtenNumber(alpha)}`);
  }
  if (!visible) {
    words.push("hidden");
  }
  if (mask) {
    words.push("masked");
  }
  if ((displayObject instanceof Text || displayObject instanceof Sprite) && (displayObject.anchor.x !== 0 || displayObject.anchor.y !== 0)) {
    words.push(`anchor ${writtenPoint(displayObject.anchor)}`);
  }
  return [words.join(" "), ...writtenContent(displayObject)].join("\n");
}

export function writtenDrawing(root: Container): WrittenDrawing {
  const paragraphs: WrittenDrawing = new Map();
  const write = (displayObject: Container, treePlace: string): void => {
    paragraphs.set(treePlace, writtenDisplayObject(displayObject, treePlace));
    displayObject.children.forEach((child: ContainerChild, index: number): void => write(child, `${treePlace}/${index}`));
  };
  write(root, "0");
  return paragraphs;
}

/** The paragraphs of `next` that are not the same in `previous`, and the places in the tree that are empty in `next`. */
export function drawingChanges(previous: WrittenDrawing, next: WrittenDrawing): string[] {
  const changedParagraphs: string[] = [...next].filter(([treePlace, paragraph]: [string, string]): boolean => previous.get(treePlace) !== paragraph).map(([, paragraph]: [string, string]): string => paragraph);
  const emptiedPlaces: string[] = [...previous.keys()].filter((treePlace: string): boolean => !next.has(treePlace)).map((treePlace: string): string => `${treePlace} gone`);
  return [...changedParagraphs, ...emptiedPlaces];
}
