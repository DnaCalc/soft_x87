export type Model = "intel" | "amd" | "rounded";
export type Rounding = "nearest" | "down" | "up" | "zero";

/** No answer is known for this instruction, model and operand. */
export class NotModelled extends Error {}

/** An 80-bit number: ten bytes, lowest first. */
export class F80 {
  constructor(bytes: Uint8Array);
  readonly bytes: Uint8Array;
  static from(value: number | F80): F80;
  /** From sign and exponent, a colon, and the significand, in hexadecimal: `3fff:8000000000000000` is 1. */
  static parse(text: string): F80;
  static readonly ONE: F80;
  static readonly PI: F80;
  static readonly LN_2: F80;
  static readonly LOG10_2: F80;
  static readonly LOG2_E: F80;
  static readonly LOG2_10: F80;
  toString(): string;
  toNumber(rounding?: Rounding): number;
  /** The same bits. */
  equals(other: F80): boolean;
  add(other: number | F80, rounding?: Rounding): F80;
  sub(other: number | F80, rounding?: Rounding): F80;
  mul(other: number | F80, rounding?: Rounding): F80;
  div(other: number | F80, rounding?: Rounding): F80;
  sqrt(rounding?: Rounding): F80;
  roundToInteger(rounding?: Rounding): F80;
  /** This number times 2^n. */
  scale(n: number, rounding?: Rounding): F80;
}

export function ln(x: number, model: Model): number;
export function log2(x: number, model: Model): number;
export function log10(x: number, model: Model): number;
export function atan(x: number, model: Model): number;
export function atan2(y: number, x: number, model: Model): number;
/** For x below 2^63 in size. */
export function tan(x: number, model: Model): number;
/** Not modelled for AMD. */
export function sin(x: number, model: Model): number;
/** Not modelled for AMD. */
export function cos(x: number, model: Model): number;

/** 2^x - 1, for x from -1 to 1. */
export function f2xm1(x: number | F80, model: Model, rounding?: Rounding): F80;
/** y * log2(x). */
export function fyl2x(y: number | F80, x: number | F80, model: Model, rounding?: Rounding): F80;
/** y * log2(x + 1), for x near 0. Not modelled for AMD. */
export function fyl2xp1(y: number | F80, x: number | F80, model: Model, rounding?: Rounding): F80;
/** The angle of the point (x, y) in radians. */
export function fpatan(y: number | F80, x: number | F80, model: Model, rounding?: Rounding): F80;
export function fptan(x: number | F80, model: Model, rounding?: Rounding): F80;
/** Not modelled for AMD. */
export function fsin(x: number | F80, model: Model, rounding?: Rounding): F80;
/** Not modelled for AMD. */
export function fcos(x: number | F80, model: Model, rounding?: Rounding): F80;
/** The sine and the cosine. Not modelled for AMD. */
export function fsincos(x: number | F80, model: Model, rounding?: Rounding): [F80, F80];
