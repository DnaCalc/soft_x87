# soft_x87 for .NET

The x87's logarithm, exponential, tangent and other instructions in software, with the last bits of an Intel or an AMD processor. For .NET 8 and later, on 64-bit Windows, Linux and macOS.

```csharp
using SoftX87;

Console.WriteLine(X87.Ln(121.78, Model.Intel)); // 4.802216138180428
Console.WriteLine(X87.Ln(121.78, Model.Amd));   // 4.8022161381804285
```

`X87` has the functions on doubles (`Ln`, `Log2`, `Log10`, `Atan`, `Atan2`, `Tan`, `Sin`, `Cos`) and the instructions on 80-bit numbers (`F2xm1`, `Fyl2x`, `Fyl2xp1`, `Fpatan`, `Fptan`, `Fsin`, `Fcos`, `Fsincos`). `F80` is the 80-bit number, with its arithmetic.

[The project's page](https://github.com/DnaCalc/soft_x87) explains what this is for and how close the models are. MIT licence.
