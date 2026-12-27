// Which amounts from 0.01 to 1000.00 have a natural logarithm that depends on the PC?
//
//   npm install https://github.com/DnaCalc/soft_x87/releases/download/v0.1.0/soft_x87-0.1.0.tgz
//   node amounts.mjs
import { ln } from "soft_x87";

let found = 0;
for (let cents = 1; cents <= 100_000; cents++) {
  const amount = cents / 100;
  const intel = ln(amount, "intel");
  const amd = ln(amount, "amd");
  if (intel !== amd) {
    found++;
    console.log(`ln ${amount}: ${intel} on Intel, ${amd} on AMD`);
  }
}
console.log(`${found} of 100000 amounts`);
