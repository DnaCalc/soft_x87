/* cc -Iinclude tests/c_api.c -Ltarget/release -lsoft_x87 -o c_api */
#include "soft_x87.h"
#include <stdio.h>

#define EXPECT(condition) do { if (!(condition)) { printf("line %d: %s\n", __LINE__, #condition); failed = 1; } } while (0)

int main(void) {
    int failed = 0;
    double r = 0;
    soft_x87_f80 x, y, z, s, c;

    EXPECT(soft_x87_ln(121.78, SOFT_X87_INTEL, &r) == SOFT_X87_OK && r == 4.802216138180428);
    EXPECT(soft_x87_ln(121.78, SOFT_X87_AMD, &r) == SOFT_X87_OK && r == 4.8022161381804285);
    EXPECT(soft_x87_sin(0.5, SOFT_X87_AMD, &r) == SOFT_X87_NOT_MODELLED);
    EXPECT(soft_x87_tan(1e19, SOFT_X87_INTEL, &r) == SOFT_X87_NOT_MODELLED);
    EXPECT(soft_x87_ln(1, 7, &r) == SOFT_X87_BAD_ARGUMENT);
    EXPECT(soft_x87_ln(1, SOFT_X87_AMD, 0) == SOFT_X87_BAD_ARGUMENT);

    soft_x87_from_double(1, &x);
    soft_x87_from_double(3, &y);
    EXPECT(soft_x87_div(&x, &y, SOFT_X87_NEAREST, &z) == SOFT_X87_OK && z.bytes[0] == 0xab && z.bytes[9] == 0x3f);
    EXPECT(soft_x87_to_double(&z, SOFT_X87_NEAREST, &r) == SOFT_X87_OK && r == 1.0 / 3);
    EXPECT(soft_x87_scale(&x, 4, SOFT_X87_NEAREST, &z) == SOFT_X87_OK);
    EXPECT(soft_x87_to_double(&z, SOFT_X87_NEAREST, &r) == SOFT_X87_OK && r == 16);
    EXPECT(soft_x87_fyl2x(&y, &z, SOFT_X87_AMD, SOFT_X87_NEAREST, &z) == SOFT_X87_OK); /* 3 * log2(16) */
    EXPECT(soft_x87_to_double(&z, SOFT_X87_NEAREST, &r) == SOFT_X87_OK && r == 12);
    EXPECT(soft_x87_fsincos(&x, SOFT_X87_INTEL, SOFT_X87_NEAREST, &s, &c) == SOFT_X87_OK);
    soft_x87_to_double(&s, SOFT_X87_NEAREST, &r);
    EXPECT(r > 0.84 && r < 0.85);
    EXPECT(soft_x87_add(0, &x, SOFT_X87_NEAREST, &z) == SOFT_X87_BAD_ARGUMENT);
    puts(failed ? "FAILED" : "C: ok");
    return failed;
}
