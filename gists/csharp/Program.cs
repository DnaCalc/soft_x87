// A test with a recorded result, which passes on every machine.
//
// The result was recorded from a program that takes ln from the x87, on a PC with an Intel processor.
// The same program gives another last bit on an AMD PC, so a test of it fails there.
// Here the two logarithms differ by one unit in the last place, and after the subtraction the rates
// differ by 32 of them, because the leading digits have cancelled.
// Say whose answer you want, and it no longer matters where the test runs.
//
//   dotnet new console -o Recorded && cd Recorded
//   (download soft_x87.0.1.0.nupkg from https://github.com/DnaCalc/soft_x87/releases into this folder)
//   dotnet add package soft_x87 --source .
//   (put this file in place of Program.cs) && dotnet run
using SoftX87;

double GrowthRate(double from, double to, double years, Model processor) =>
    (X87.Ln(to, processor) - X87.Ln(from, processor)) / years;

const double recorded = 0.19704595219233578;

foreach (var processor in new[] { Model.Intel, Model.Amd })
{
    var rate = GrowthRate(100, 121.78, 1, processor);
    Console.WriteLine($"as {processor,-5}: {rate:R}  {(rate == recorded ? "as recorded" : "not as recorded")}");
}
