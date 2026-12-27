using System;
using System.Globalization;
using System.Runtime.InteropServices;

namespace SoftX87
{
    /// <summary>Whose answer to give.</summary>
    public enum Model
    {
        /// <summary>As Intel's processors answer. All eight instructions.</summary>
        Intel,
        /// <summary>As AMD's processors answer. F2XM1, FYL2X, FPATAN and FPTAN only.</summary>
        Amd,
        /// <summary>The mathematical value rounded once, which no processor promises.</summary>
        Rounded,
    }

    /// <summary>The x87's rounding control.</summary>
    public enum Rounding
    {
        /// <summary>To the nearest number, and to the even one from halfway.</summary>
        Nearest,
        /// <summary>Toward minus infinity.</summary>
        Down,
        /// <summary>Toward plus infinity.</summary>
        Up,
        /// <summary>Toward zero.</summary>
        TowardZero,
    }

    /// <summary>No answer is known for this instruction, model and operand.</summary>
    public sealed class NotModelledException : ArithmeticException
    {
        internal NotModelledException() : base("No answer is known for this instruction, model and operand.") { }
    }

    /// <summary>An 80-bit number. <c>==</c> compares the bits, so a NaN equals itself and 0 differs from -0.</summary>
    [StructLayout(LayoutKind.Sequential, Pack = 1, Size = 10)]
    public readonly struct F80 : IEquatable<F80>
    {
        /// <summary>The 64 bits of the significand, with the leading one written out.</summary>
        public readonly ulong Significand;
        /// <summary>The sign (top bit) and the exponent.</summary>
        public readonly ushort SignExponent;

        /// <summary>From its two parts.</summary>
        public F80(ushort signExponent, ulong significand)
        {
            SignExponent = signExponent;
            Significand = significand;
        }

        /// <summary>1, as FLD1 loads it.</summary>
        public static readonly F80 One = new F80(0x3fff, 0x8000_0000_0000_0000);
        /// <summary>pi, as FLDPI loads it when rounding to nearest. The same holds for the next four.</summary>
        public static readonly F80 Pi = new F80(0x4000, 0xc90f_daa2_2168_c235);
        /// <summary>ln 2, as FLDLN2 loads it.</summary>
        public static readonly F80 Ln2 = new F80(0x3ffe, 0xb172_17f7_d1cf_79ac);
        /// <summary>log10 of 2, as FLDLG2 loads it.</summary>
        public static readonly F80 Log10Of2 = new F80(0x3ffd, 0x9a20_9a84_fbcf_f799);
        /// <summary>log2 of e, as FLDL2E loads it.</summary>
        public static readonly F80 Log2OfE = new F80(0x3fff, 0xb8aa_3b29_5c17_f0bc);
        /// <summary>log2 of 10, as FLDL2T loads it.</summary>
        public static readonly F80 Log2Of10 = new F80(0x4000, 0xd49a_784b_cd1b_8afe);

        /// <summary>The same number: every double fits.</summary>
        public static implicit operator F80(double x)
        {
            Native.Check(Native.soft_x87_from_double(x, out var result));
            return result;
        }

        /// <summary>The nearest double.</summary>
        public static explicit operator double(F80 x) => x.ToDouble();

        /// <summary>The double that FSTP stores under this rounding.</summary>
        public double ToDouble(Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_to_double(in this, rounding, out var result));
            return result;
        }

        /// <summary>This number plus another, rounded once to 80 bits.</summary>
        public F80 Add(F80 other, Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_add(in this, in other, rounding, out var result));
            return result;
        }

        /// <summary>This number minus another.</summary>
        public F80 Subtract(F80 other, Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_sub(in this, in other, rounding, out var result));
            return result;
        }

        /// <summary>This number times another.</summary>
        public F80 Multiply(F80 other, Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_mul(in this, in other, rounding, out var result));
            return result;
        }

        /// <summary>This number divided by another.</summary>
        public F80 Divide(F80 other, Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_div(in this, in other, rounding, out var result));
            return result;
        }

        /// <summary>The square root.</summary>
        public F80 Sqrt(Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_sqrt(in this, rounding, out var result));
            return result;
        }

        /// <summary>The nearest integer in the direction of the rounding.</summary>
        public F80 RoundToInteger(Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_round_to_integer(in this, rounding, out var result));
            return result;
        }

        /// <summary>This number times 2 to the power <paramref name="n"/>.</summary>
        public F80 Scale(int n, Rounding rounding = Rounding.Nearest)
        {
            Native.Check(Native.soft_x87_scale(in this, n, rounding, out var result));
            return result;
        }

        /// <summary>Rounds to nearest, as the next three do.</summary>
        public static F80 operator +(F80 a, F80 b) => a.Add(b);
        /// <summary>Rounds to nearest.</summary>
        public static F80 operator -(F80 a, F80 b) => a.Subtract(b);
        /// <summary>Rounds to nearest.</summary>
        public static F80 operator *(F80 a, F80 b) => a.Multiply(b);
        /// <summary>Rounds to nearest.</summary>
        public static F80 operator /(F80 a, F80 b) => a.Divide(b);
        /// <summary>The same bits.</summary>
        public static bool operator ==(F80 a, F80 b) => a.Equals(b);
        /// <summary>Other bits.</summary>
        public static bool operator !=(F80 a, F80 b) => !a.Equals(b);

        /// <inheritdoc/>
        public bool Equals(F80 other) => SignExponent == other.SignExponent && Significand == other.Significand;
        /// <inheritdoc/>
        public override bool Equals(object? other) => other is F80 number && Equals(number);
        /// <inheritdoc/>
        public override int GetHashCode() => Significand.GetHashCode() * 31 + SignExponent;

        /// <summary>Sign and exponent, a colon, and the significand, in hexadecimal: 3fff:8000000000000000 is 1.</summary>
        public override string ToString() => $"{SignExponent:x4}:{Significand:x16}";

        /// <summary>Reads what <see cref="ToString"/> writes.</summary>
        public static F80 Parse(string text)
        {
            var at = text.IndexOf(':');
            if (at < 0) throw new FormatException("Not an 80-bit number: " + text);
            return new F80(
                ushort.Parse(text.Substring(0, at), NumberStyles.AllowHexSpecifier, CultureInfo.InvariantCulture),
                ulong.Parse(text.Substring(at + 1), NumberStyles.AllowHexSpecifier, CultureInfo.InvariantCulture));
        }
    }

    /// <summary>The x87 in software, with the last bits of an Intel or an AMD processor.</summary>
    public static class X87
    {
        /// <summary>The natural logarithm: FLDLN2, FYL2X, the result stored as a double.</summary>
        public static double Ln(double x, Model model) => Native.Check(Native.soft_x87_ln(x, model, out var result), result);
        /// <summary>The logarithm to base 2: FLD1, FYL2X.</summary>
        public static double Log2(double x, Model model) => Native.Check(Native.soft_x87_log2(x, model, out var result), result);
        /// <summary>The logarithm to base 10: FLDLG2, FYL2X.</summary>
        public static double Log10(double x, Model model) => Native.Check(Native.soft_x87_log10(x, model, out var result), result);
        /// <summary>The arctangent: FLD1, FPATAN.</summary>
        public static double Atan(double x, Model model) => Native.Check(Native.soft_x87_atan(x, model, out var result), result);
        /// <summary>The angle of the point (x, y): FPATAN.</summary>
        public static double Atan2(double y, double x, Model model) => Native.Check(Native.soft_x87_atan2(y, x, model, out var result), result);
        /// <summary>The tangent of x radians: FPTAN, for x below 2^63 in size.</summary>
        public static double Tan(double x, Model model) => Native.Check(Native.soft_x87_tan(x, model, out var result), result);
        /// <summary>The sine of x radians: FSIN. Not modelled for AMD.</summary>
        public static double Sin(double x, Model model) => Native.Check(Native.soft_x87_sin(x, model, out var result), result);
        /// <summary>The cosine of x radians: FCOS. Not modelled for AMD.</summary>
        public static double Cos(double x, Model model) => Native.Check(Native.soft_x87_cos(x, model, out var result), result);

        /// <summary>2^x - 1, for x from -1 to 1.</summary>
        public static F80 F2xm1(F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_f2xm1(in x, model, rounding, out var result), result);
        /// <summary>y * log2(x).</summary>
        public static F80 Fyl2x(F80 y, F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fyl2x(in y, in x, model, rounding, out var result), result);
        /// <summary>y * log2(x + 1), for x near 0. Not modelled for AMD.</summary>
        public static F80 Fyl2xp1(F80 y, F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fyl2xp1(in y, in x, model, rounding, out var result), result);
        /// <summary>The angle of the point (x, y) in radians.</summary>
        public static F80 Fpatan(F80 y, F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fpatan(in y, in x, model, rounding, out var result), result);
        /// <summary>The tangent of x radians, for x below 2^63 in size.</summary>
        public static F80 Fptan(F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fptan(in x, model, rounding, out var result), result);
        /// <summary>The sine of x radians. Not modelled for AMD.</summary>
        public static F80 Fsin(F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fsin(in x, model, rounding, out var result), result);
        /// <summary>The cosine of x radians. Not modelled for AMD.</summary>
        public static F80 Fcos(F80 x, Model model, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fcos(in x, model, rounding, out var result), result);
        /// <summary>The sine and the cosine of x radians. Not modelled for AMD.</summary>
        public static void Fsincos(F80 x, Model model, out F80 sine, out F80 cosine, Rounding rounding = Rounding.Nearest) =>
            Native.Check(Native.soft_x87_fsincos(in x, model, rounding, out sine, out cosine));
    }

    internal static class Native
    {
        private const string Library = "soft_x87";
        private const CallingConvention C = CallingConvention.Cdecl;

        internal static void Check(int code)
        {
            if (code == 1) throw new NotModelledException();
            if (code != 0) throw new ArgumentOutOfRangeException(null, "soft_x87: the model or the rounding is not one of the listed values.");
        }

        internal static T Check<T>(int code, T result)
        {
            Check(code);
            return result;
        }

        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_from_double(double x, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_to_double(in F80 x, Rounding rounding, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_add(in F80 a, in F80 b, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_sub(in F80 a, in F80 b, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_mul(in F80 a, in F80 b, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_div(in F80 a, in F80 b, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_sqrt(in F80 x, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_round_to_integer(in F80 x, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_scale(in F80 x, int n, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_ln(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_log2(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_log10(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_atan(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_atan2(double y, double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_tan(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_sin(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_cos(double x, Model model, out double result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_f2xm1(in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fyl2x(in F80 y, in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fyl2xp1(in F80 y, in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fpatan(in F80 y, in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fptan(in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fsin(in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fcos(in F80 x, Model model, Rounding rounding, out F80 result);
        [DllImport(Library, CallingConvention = C)] internal static extern int soft_x87_fsincos(in F80 x, Model model, Rounding rounding, out F80 sine, out F80 cosine);
    }
}
