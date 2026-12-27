# soft_x87 for JavaScript

The x87's logarithm, exponential, tangent and other instructions in software, with the last bits of an Intel or an AMD processor. For Node and browsers, with types for TypeScript.

```js
import { ln } from "soft_x87";

ln(121.78, "intel"); // 4.802216138180428
ln(121.78, "amd");   // 4.8022161381804285
```

There are functions on numbers (`ln`, `log2`, `log10`, `atan`, `atan2`, `tan`, `sin`, `cos`) and the instructions on 80-bit numbers (`f2xm1`, `fyl2x`, `fyl2xp1`, `fpatan`, `fptan`, `fsin`, `fcos`, `fsincos`). `F80` is the 80-bit number, with its arithmetic. `soft_x87.wasm` must lie beside `soft_x87.js`.

[The project's page](https://github.com/DnaCalc/soft_x87) explains what this is for and how close the models are. MIT licence.
