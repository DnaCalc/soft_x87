// The x87 in software, with the last bits of an Intel or an AMD processor. See the README.
// The work is done by soft_x87.wasm, which lies beside this file. It runs in Node, Deno, Bun and browsers.

const address = new URL("./soft_x87.wasm", import.meta.url);

async function load() {
  if (address.protocol === "file:") {
    const { readFile } = await import("node:fs/promises");
    return readFile(address);
  }
  const answer = await fetch(address);
  if (!answer.ok) throw new Error(`soft_x87: ${address} gave ${answer.status}`);
  return answer.arrayBuffer();
}

const wasm = (await WebAssembly.instantiate(await load())).instance.exports;
const scratch = wasm.soft_x87_scratch();

const MODELS = { intel: 0, amd: 1, rounded: 2 };
const ROUNDINGS = { nearest: 0, down: 1, up: 2, zero: 3 };

/** No answer is known for this instruction, model and operand. */
export class NotModelled extends Error {
  name = "NotModelled";
}

function choice(table, value, what) {
  if (!Object.hasOwn(table, value)) throw new TypeError(`${what} must be one of ${Object.keys(table).join(", ")}, not ${value}`);
  return table[value];
}

function check(code, name) {
  if (code === 1) throw new NotModelled(`no answer is known for ${name} with this model and operand`);
  if (code !== 0) throw new TypeError(`${name}: bad argument`);
}

function ofNumbers(name, operands, model) {
  if (operands.some((x) => typeof x !== "number")) throw new TypeError(`${name} takes numbers`);
  check(wasm[`soft_x87_${name}`](...operands, choice(MODELS, model, "model"), scratch), name);
  return new DataView(wasm.memory.buffer).getFloat64(scratch, true);
}

/** Puts 80-bit operands into the scratch space, calls, and reads the results. */
function of80(name, operands, settings, results = 1) {
  // F80.from uses the same space, so it comes first.
  const bytes = operands.map((x) => F80.from(x).bytes);
  const places = bytes.map((ten, at) => {
    new Uint8Array(wasm.memory.buffer).set(ten, scratch + 10 * at);
    return scratch + 10 * at;
  });
  const outs = Array.from({ length: results }, (_, at) => scratch + 20 + 10 * at);
  check(wasm[`soft_x87_${name}`](...places, ...settings, ...outs), name);
  return outs.map((at) => new F80(new Uint8Array(wasm.memory.buffer).slice(at, at + 10)));
}

/** An 80-bit number: ten bytes, lowest first. */
export class F80 {
  constructor(bytes) {
    if (!(bytes instanceof Uint8Array) || bytes.length !== 10) throw new TypeError("an 80-bit number has ten bytes");
    this.bytes = bytes;
  }

  static from(value) {
    if (value instanceof F80) return value;
    if (typeof value !== "number") throw new TypeError("a number or an F80 is needed");
    wasm.soft_x87_from_double(value, scratch);
    return new F80(new Uint8Array(wasm.memory.buffer).slice(scratch, scratch + 10));
  }

  /** From sign and exponent, a colon, and the significand, in hexadecimal: `3fff:8000000000000000` is 1. */
  static parse(text) {
    const parts = /^([0-9a-f]{4}):([0-9a-f]{16})$/i.exec(text);
    if (!parts) throw new TypeError(`not an 80-bit number: ${text}`);
    return new F80(Uint8Array.from((parts[1] + parts[2]).match(/../g).reverse(), (byte) => parseInt(byte, 16)));
  }

  toString() {
    const text = Array.from(this.bytes, (byte) => byte.toString(16).padStart(2, "0")).reverse().join("");
    return `${text.slice(0, 4)}:${text.slice(4)}`;
  }

  toNumber(rounding = "nearest") {
    new Uint8Array(wasm.memory.buffer).set(this.bytes, scratch);
    check(wasm.soft_x87_to_double(scratch, choice(ROUNDINGS, rounding, "rounding"), scratch + 16), "toNumber");
    return new DataView(wasm.memory.buffer).getFloat64(scratch + 16, true);
  }

  /** The same bits. */
  equals(other) {
    return String(this) === String(other);
  }

  add(other, rounding = "nearest") {
    return of80("add", [this, other], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  sub(other, rounding = "nearest") {
    return of80("sub", [this, other], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  mul(other, rounding = "nearest") {
    return of80("mul", [this, other], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  div(other, rounding = "nearest") {
    return of80("div", [this, other], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  sqrt(rounding = "nearest") {
    return of80("sqrt", [this], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  roundToInteger(rounding = "nearest") {
    return of80("round_to_integer", [this], [choice(ROUNDINGS, rounding, "rounding")])[0];
  }
  /** This number times 2^n. */
  scale(n, rounding = "nearest") {
    return of80("scale", [this], [Math.max(-40000, Math.min(40000, n)), choice(ROUNDINGS, rounding, "rounding")])[0];
  }

  // The constants that the x87 can load, rounded to nearest.
  static ONE = F80.parse("3fff:8000000000000000");
  static PI = F80.parse("4000:c90fdaa22168c235");
  static LN_2 = F80.parse("3ffe:b17217f7d1cf79ac");
  static LOG10_2 = F80.parse("3ffd:9a209a84fbcff799");
  static LOG2_E = F80.parse("3fff:b8aa3b295c17f0bc");
  static LOG2_10 = F80.parse("4000:d49a784bcd1b8afe");
}

// Numbers: one instruction, its result stored as a 64-bit number.
export const ln = (x, model) => ofNumbers("ln", [x], model);
export const log2 = (x, model) => ofNumbers("log2", [x], model);
export const log10 = (x, model) => ofNumbers("log10", [x], model);
export const atan = (x, model) => ofNumbers("atan", [x], model);
export const atan2 = (y, x, model) => ofNumbers("atan2", [y, x], model);
export const tan = (x, model) => ofNumbers("tan", [x], model);
export const sin = (x, model) => ofNumbers("sin", [x], model);
export const cos = (x, model) => ofNumbers("cos", [x], model);

const settings = (model, rounding) => [choice(MODELS, model, "model"), choice(ROUNDINGS, rounding, "rounding")];

// The instructions, on 80-bit numbers.
export const f2xm1 = (x, model, rounding = "nearest") => of80("f2xm1", [x], settings(model, rounding))[0];
export const fyl2x = (y, x, model, rounding = "nearest") => of80("fyl2x", [y, x], settings(model, rounding))[0];
export const fyl2xp1 = (y, x, model, rounding = "nearest") => of80("fyl2xp1", [y, x], settings(model, rounding))[0];
export const fpatan = (y, x, model, rounding = "nearest") => of80("fpatan", [y, x], settings(model, rounding))[0];
export const fptan = (x, model, rounding = "nearest") => of80("fptan", [x], settings(model, rounding))[0];
export const fsin = (x, model, rounding = "nearest") => of80("fsin", [x], settings(model, rounding))[0];
export const fcos = (x, model, rounding = "nearest") => of80("fcos", [x], settings(model, rounding))[0];
export const fsincos = (x, model, rounding = "nearest") => of80("fsincos", [x], settings(model, rounding), 2);
