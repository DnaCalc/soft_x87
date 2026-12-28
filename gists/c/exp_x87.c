/* e^x with the x87's instructions, in software: the same bits on a PC, a Mac or a phone.

   Many programs form e^x on the x87 like this: x log2(e), split into a whole number n and a rest r
   from -1/2 to 1/2, then (2^r - 1) + 1, then times 2^n. Only F2XM1, the step for 2^r - 1, depends
   on the maker.

   Get the C package for your system from https://github.com/DnaCalc/soft_x87/releases, unpack it, name its folder soft_x87, then:
     cc exp_x87.c -Isoft_x87/include soft_x87/lib/libsoft_x87.a -lm -o exp_x87 && ./exp_x87 */
#include "soft_x87.h"
#include <stdio.h>

static double exp_x87(double x, int model) {
    const int near = SOFT_X87_NEAREST;
    const soft_x87_f80 log2_e = {{0xbc, 0xf0, 0x17, 0x5c, 0x29, 0x3b, 0xaa, 0xb8, 0xff, 0x3f}}; /* FLDL2E */
    soft_x87_f80 a, n, r, one;
    double whole, result;

    soft_x87_from_double(1, &one);
    soft_x87_from_double(x, &a);
    soft_x87_mul(&a, &log2_e, near, &a);
    soft_x87_round_to_integer(&a, near, &n);
    soft_x87_sub(&a, &n, near, &r);
    soft_x87_f2xm1(&r, model, near, &r);
    soft_x87_add(&r, &one, near, &r);
    soft_x87_to_double(&n, near, &whole);
    soft_x87_scale(&r, (int32_t)whole, near, &r);
    soft_x87_to_double(&r, near, &result);
    return result;
}

int main(void) {
    const double numbers[] = {1, 2.5, 4.7795};
    printf("%8s  %-22s%-22s\n", "x", "as Intel", "as AMD");
    for (int i = 0; i < 3; i++) {
        double x = numbers[i];
        printf("%8g  %-22.17g%-22.17g\n", x, exp_x87(x, SOFT_X87_INTEL), exp_x87(x, SOFT_X87_AMD));
    }
    return 0;
}
