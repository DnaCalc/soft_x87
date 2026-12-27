#!/usr/bin/env python3
"""Builds the downloads into dist/ and tests them.

  python tools/pack.py native   the C package and the Python wheel for this system
  python tools/pack.py portable the JavaScript package, and the NuGet package from every C package in dist/
"""
import os
import pathlib
import platform
import shutil
import subprocess
import sys
import tarfile
import tomllib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
WASM = "wasm32-unknown-unknown"
CPU = {"x86_64": "x64", "amd64": "x64", "arm64": "arm64", "aarch64": "arm64"}[platform.machine().lower()]
SYSTEM = {"win32": "win", "darwin": "osx"}.get(sys.platform, "linux")
SHARED = {"win": "soft_x87.dll", "osx": "libsoft_x87.dylib", "linux": "libsoft_x87.so"}
STATIC = {"win": ["soft_x87.lib", "soft_x87.dll.lib"], "osx": ["libsoft_x87.a"], "linux": ["libsoft_x87.a"]}


def run(*command, cwd=ROOT, **variables):
    print("+", *command, flush=True)
    subprocess.run([str(part) for part in command], cwd=cwd, check=True, env={**os.environ, **variables})


def check_versions():
    for file in ["python/pyproject.toml", "js/package.json", "csharp/SoftX87/SoftX87.csproj", "csharp/Test/Test.csproj"]:
        if VERSION not in (ROOT / file).read_text():
            sys.exit(f"{file} does not have version {VERSION}")


def native():
    run("cargo", "build", "--release", "--locked", "--lib")
    built = ROOT / "target/release"
    package = DIST / f"soft_x87-{VERSION}-{SYSTEM}-{CPU}"
    shutil.rmtree(package, ignore_errors=True)
    (package / "lib").mkdir(parents=True)
    (package / "include").mkdir()
    for name in [SHARED[SYSTEM], *STATIC[SYSTEM]]:
        shutil.copy(built / name, package / "lib")
    shutil.copy(ROOT / "include/soft_x87.h", package / "include")
    for name in ["README.md", "LICENSE"]:
        shutil.copy(ROOT / name, package)
    shutil.make_archive(str(package), "zip" if SYSTEM == "win" else "gztar", DIST, package.name)
    if SYSTEM != "win":
        program = DIST / "c_api_test"
        run("cc", "-Wall", "-Iinclude", "tests/c_api.c", f"-L{package}/lib", "-lsoft_x87", "-o", program)
        run(program, LD_LIBRARY_PATH=str(package / "lib"), DYLD_LIBRARY_PATH=str(package / "lib"))
        program.unlink()
    shutil.rmtree(package)

    shutil.copy(built / SHARED[SYSTEM], ROOT / "python/soft_x87")
    run(sys.executable, "-m", "pip", "wheel", "--no-deps", "-w", DIST, "./python")
    shutil.rmtree(ROOT / "python/build", ignore_errors=True)
    place = DIST / "wheel-test"
    shutil.rmtree(place, ignore_errors=True)
    wheel = next(DIST.glob(f"soft_x87-{VERSION}-py3-none-*.whl"))
    run(sys.executable, "-m", "pip", "install", "-q", "--no-deps", "--target", place, wheel)
    shutil.copy(ROOT / "python/test_soft_x87.py", place)
    run(sys.executable, "test_soft_x87.py", cwd=place)
    shutil.rmtree(place)


def portable():
    run("cargo", "build", "--release", "--locked", "--lib", "--target", WASM)
    shutil.copy(ROOT / f"target/{WASM}/release/soft_x87.wasm", ROOT / "js")
    npm = "npm.cmd" if SYSTEM == "win" else "npm"
    run(npm, "test", cwd=ROOT / "js")
    shutil.copy(ROOT / "LICENSE", ROOT / "js")
    run(npm, "pack", "--pack-destination", DIST, cwd=ROOT / "js")
    (ROOT / "js/LICENSE").unlink()

    natives = ROOT / "csharp/SoftX87/native"
    shutil.rmtree(natives, ignore_errors=True)
    for archive in [*DIST.glob(f"soft_x87-{VERSION}-*.tar.gz"), *DIST.glob(f"soft_x87-{VERSION}-*.zip")]:
        system = archive.name.removeprefix(f"soft_x87-{VERSION}-").split(".")[0]
        shared = SHARED[system.split("-")[0]]
        folder = natives / system / "native"
        folder.mkdir(parents=True)
        inside = f"soft_x87-{VERSION}-{system}/lib/{shared}"
        if archive.suffix == ".zip":
            (folder / shared).write_bytes(zipfile.ZipFile(archive).read(inside))
        else:
            with tarfile.open(archive) as tar:
                (folder / shared).write_bytes(tar.extractfile(inside).read())
    run("dotnet", "pack", "csharp/SoftX87", "-c", "Release", "-o", DIST, "--nologo", "-v", "q")
    # The packages folder of its own keeps an earlier build of the same version out.
    run("dotnet", "run", "--project", "csharp/Test", NUGET_PACKAGES=str(ROOT / "target/nuget"))
    shutil.rmtree(natives)


if __name__ == "__main__":
    check_versions()
    DIST.mkdir(exist_ok=True)
    {"native": native, "portable": portable}[sys.argv[1]]()
    print(*sorted(path.name for path in DIST.iterdir()), sep="\n")
