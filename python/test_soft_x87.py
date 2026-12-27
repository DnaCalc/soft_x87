import doctest
import math
import unittest

import soft_x87 as x87
from soft_x87 import F80


class Test(unittest.TestCase):
    def test_the_makers_differ(self):
        half = F80.LOG2_E.scale(-1)
        self.assertEqual(str(x87.f2xm1(half, "intel")), "3ffe:a61298e1e069bc98")
        self.assertEqual(str(x87.f2xm1(half, "amd")), "3ffe:a61298e1e069bc97")

    def test_floats(self):
        self.assertEqual(x87.log10(1000, "amd"), 3)
        self.assertEqual(x87.atan2(0.0, -1.0, "intel"), math.pi)
        self.assertTrue(math.isnan(x87.ln(-1, "intel")))

    def test_what_is_declined(self):
        for ask in (lambda: x87.sin(0.5, "amd"), lambda: x87.tan(1e19, "intel"), lambda: x87.fsincos(1, "amd")):
            self.assertRaises(x87.NotModelled, ask)
        self.assertRaises(ValueError, x87.ln, 1, "cyrix")
        self.assertRaises(ValueError, x87.fptan, 1, "amd", "sideways")
        self.assertRaises(ValueError, F80, 2**63 + 1)

    def test_80_bits(self):
        third = F80(1) / 3
        self.assertEqual(str(third), "3ffd:aaaaaaaaaaaaaaab")
        self.assertEqual(float(third), 1 / 3)
        self.assertEqual(F80(bytes(third)), third)
        self.assertEqual(third.to_float("up"), math.nextafter(1 / 3, 1))
        self.assertEqual(float(2 - F80(0.5) * 3 + 1), 1.5)
        self.assertEqual(float(F80(2).sqrt().round_to_integer("up")), 2)
        sine, cosine = x87.fsincos(1, "intel")
        self.assertAlmostEqual(float(sine * sine + cosine * cosine), 1, 15)


def load_tests(loader, tests, ignore):
    tests.addTests(doctest.DocTestSuite(x87))
    return tests


if __name__ == "__main__":
    unittest.main()
