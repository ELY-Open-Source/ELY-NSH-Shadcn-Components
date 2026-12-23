import numerals from "./numerals.json" with { type: "json" };

export type Digit = keyof typeof numerals;

/** The glasses, by the number the tracer knows them by. */
export const GLASS = { flint: 0, crown: 1, diamond: 2, water: 3 } as const;

const PIECE: Record<string, number> = { M: 0, L: 1, Q: 2 };

/** The points of `digit`'s outline, its baseline starting at (`x`, `y`) and its capitals `height` tall. */
const placed = (digit: Digit, x: number, y: number, height: number) =>
  numerals[digit].pieces.map(([verb, ...points]) => [verb as string, ...(points as number[]).map((point, i) => (i % 2 ? y - point * height : x + point * height))] as const);

/** The width of `text` set in digits `height` tall. */
export const measure = (text: string, height: number) => [...text].reduce((sum, digit) => sum + numerals[digit as Digit].width * height, 0);

/** The outline of `digit` as an SVG path. */
export const outline = (digit: Digit, x: number, y: number, height: number) =>
  placed(digit, x, y, height)
    .map(([verb, ...points]) => `${verb === "M" ? "ZM" : verb}${points.map((point) => (point as number).toFixed(2)).join(" ")}`)
    .join("")
    .slice(1) + "Z";

/** A beam: its opening in the page, its direction and spread in radians, its band in nanometers. */
export interface Beam {
  x: number;
  y: number;
  angle: number;
  width: number;
  spread?: number;
  band?: [first: number, last: number];
  /** The part of the light's way that is shown, by optical length in points. */
  shown?: [from: number, to: number];
  /** How strong it is; 1 unless given. */
  power?: number;
}

/** What stands in the light and the light itself, in points of the page, written as the tracer reads them. */
export class Scene {
  private readonly numbers: number[] = [];
  private readonly lights: number[] = [];
  /** The power of all beams together. */
  power = 0;

  beam({ x, y, angle, width, spread = 0, band = [380, 740], shown = [0, 1e9], power = 1 }: Beam) {
    this.lights.push(x, y, angle, width, spread, ...band, ...shown, power);
    this.power += power;
  }

  rectangle(x: number, y: number, width: number, height: number, radius: number, glass: number = GLASS.flint) {
    this.numbers.push(0, glass, x, y, width, height, radius);
  }

  digit(digit: Digit, x: number, y: number, height: number, glass: number = GLASS.flint) {
    const pieces = placed(digit, x, y, height);
    this.numbers.push(1, glass, pieces.length);
    for (const [verb, ...points] of pieces) this.numbers.push(PIECE[verb], ...(points as number[]));
  }

  get shapes() {
    return new Float32Array(this.numbers);
  }

  get beams() {
    return new Float32Array(this.lights);
  }
}
