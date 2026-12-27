"""The wheel holds a compiled library for one system, and works with every Python 3."""
import platform

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel


class PlatformWheel(bdist_wheel):
    def finalize_options(self):
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self):
        # A Python for both kinds of Mac says "universal2", but the library is for one of them.
        return "py3", "none", super().get_tag()[2].replace("universal2", platform.machine())


setup(cmdclass={"bdist_wheel": PlatformWheel})
