using SoftX87;

var failed = 0;
void Same<T>(T ours, T expected, string what)
{
    if (Equals(ours, expected)) return;
    failed++;
    Console.WriteLine($"{what}: {ours}, not {expected}");
}
void Throws<E>(Action ask, string what) where E : Exception
{
    try { ask(); } catch (E) { return; }
    failed++;
    Console.WriteLine($"{what}: no {typeof(E).Name}");
}

Same(X87.Ln(121.78, Model.Intel), 4.802216138180428, "ln as Intel");
Same(X87.Ln(121.78, Model.Amd), 4.8022161381804285, "ln as AMD");
var half = F80.Log2OfE.Scale(-1);
Same(X87.F2xm1(half, Model.Intel).ToString(), "3ffe:a61298e1e069bc98", "F2XM1 as Intel");
Same(X87.F2xm1(half, Model.Amd).ToString(), "3ffe:a61298e1e069bc97", "F2XM1 as AMD");
var third = F80.One / 3;
Same(third.ToString(), "3ffd:aaaaaaaaaaaaaaab", "1/3");
Same(F80.Parse(third.ToString()), third, "parsed");
Same((double)third, 1.0 / 3, "1/3 as a double");
Same(third.ToDouble(Rounding.Up), Math.BitIncrement(1.0 / 3), "1/3 rounded up");
Same((double)((F80)2).Sqrt().RoundToInteger(Rounding.Up), 2.0, "a rounded root");
X87.Fsincos(1, Model.Intel, out var sine, out var cosine);
Same(Math.Abs((double)(sine * sine + cosine * cosine) - 1) < 1e-15, true, "a sine and a cosine");
Throws<NotModelledException>(() => X87.Sin(0.5, Model.Amd), "a sine as AMD");
Throws<NotModelledException>(() => X87.Tan(1e19, Model.Intel), "a large angle");
Throws<ArgumentOutOfRangeException>(() => X87.Ln(1, (Model)7), "no such model");
Console.WriteLine(failed == 0 ? "C#: ok" : $"C#: {failed} failed");
return failed;
