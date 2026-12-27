import assert from "node:assert/strict";
import { test } from "node:test";
import * as x87 from "./soft_x87.js";
const { F80 } = x87;

test("the makers differ", () => {
  assert.equal(x87.ln(121.78, "intel"), 4.802216138180428);
  assert.equal(x87.ln(121.78, "amd"), 4.8022161381804285);
  const half = F80.LOG2_E.scale(-1);
  assert.equal(String(x87.f2xm1(half, "intel")), "3ffe:a61298e1e069bc98");
  assert.equal(String(x87.f2xm1(half, "amd")), "3ffe:a61298e1e069bc97");
});

test("what is declined", () => {
  assert.throws(() => x87.sin(0.5, "amd"), x87.NotModelled);
  assert.throws(() => x87.tan(1e19, "intel"), x87.NotModelled);
  assert.throws(() => x87.ln(1, "cyrix"), TypeError);
  assert.throws(() => x87.ln("1", "amd"), TypeError);
});

test("80 bits", () => {
  const third = F80.ONE.div(3);
  assert.equal(String(third), "3ffd:aaaaaaaaaaaaaaab");
  assert.equal(third.toNumber(), 1 / 3);
  assert.ok(F80.parse(String(third)).equals(third));
  assert.equal(third.toNumber("up"), 0.33333333333333337);
  assert.equal(F80.from(2).sqrt().roundToInteger("up").toNumber(), 2);
  const [sine, cosine] = x87.fsincos(1, "intel");
  assert.ok(Math.abs(sine.mul(sine).add(cosine.mul(cosine)).toNumber() - 1) < 1e-15);
});
