/* The x87 in software, with the last bits of an Intel or an AMD processor.
   https://github.com/DnaCalc/soft_x87 describes it and says how close the models are. MIT licence.

   Each function returns SOFT_X87_OK and writes the result, or returns another value and writes nothing.

   An 80-bit number is ten bytes, lowest first: what FSTP tbyte stores, and the first ten bytes of a
   `long double` with GCC or Clang on an x86 processor. Elsewhere `long double` is something else, so
   use soft_x87_from_double and soft_x87_to_double. */
#ifndef SOFT_X87_H
#define SOFT_X87_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct { uint8_t bytes[10]; } soft_x87_f80;

enum { SOFT_X87_OK = 0, SOFT_X87_NOT_MODELLED = 1, SOFT_X87_BAD_ARGUMENT = 2 };

/* model */
enum { SOFT_X87_INTEL = 0, SOFT_X87_AMD = 1, SOFT_X87_ROUNDED = 2 };

/* rounding */
enum { SOFT_X87_NEAREST = 0, SOFT_X87_DOWN = 1, SOFT_X87_UP = 2, SOFT_X87_TOWARD_ZERO = 3 };

/* Ordinary numbers: one instruction, its result stored as a double. */
int32_t soft_x87_ln(double x, int32_t model, double *result);
int32_t soft_x87_log2(double x, int32_t model, double *result);
int32_t soft_x87_log10(double x, int32_t model, double *result);
int32_t soft_x87_atan(double x, int32_t model, double *result);
int32_t soft_x87_atan2(double y, double x, int32_t model, double *result);
int32_t soft_x87_tan(double x, int32_t model, double *result);
int32_t soft_x87_sin(double x, int32_t model, double *result); /* not modelled for AMD */
int32_t soft_x87_cos(double x, int32_t model, double *result); /* not modelled for AMD */

/* The instructions. */
/* 2^x - 1, for x from -1 to 1 */
int32_t soft_x87_f2xm1(const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
/* y * log2(x) */
int32_t soft_x87_fyl2x(const soft_x87_f80 *y, const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
/* y * log2(x + 1), for x near 0; not modelled for AMD */
int32_t soft_x87_fyl2xp1(const soft_x87_f80 *y, const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
/* the angle of the point (x, y) in radians */
int32_t soft_x87_fpatan(const soft_x87_f80 *y, const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
/* tangent, sine and cosine of x radians, for x below 2^63 in size; the last three not modelled for AMD */
int32_t soft_x87_fptan(const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_fsin(const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_fcos(const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_fsincos(const soft_x87_f80 *x, int32_t model, int32_t rounding, soft_x87_f80 *sine, soft_x87_f80 *cosine);

/* The 80-bit arithmetic, on which the makers agree. */
int32_t soft_x87_add(const soft_x87_f80 *a, const soft_x87_f80 *b, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_sub(const soft_x87_f80 *a, const soft_x87_f80 *b, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_mul(const soft_x87_f80 *a, const soft_x87_f80 *b, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_div(const soft_x87_f80 *a, const soft_x87_f80 *b, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_sqrt(const soft_x87_f80 *x, int32_t rounding, soft_x87_f80 *result);
int32_t soft_x87_round_to_integer(const soft_x87_f80 *x, int32_t rounding, soft_x87_f80 *result);
/* x * 2^n */
int32_t soft_x87_scale(const soft_x87_f80 *x, int32_t n, int32_t rounding, soft_x87_f80 *result);

int32_t soft_x87_from_double(double x, soft_x87_f80 *result);
int32_t soft_x87_to_double(const soft_x87_f80 *x, int32_t rounding, double *result);

#ifdef __cplusplus
}
#endif
#endif
