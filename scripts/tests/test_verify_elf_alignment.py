import os
import struct
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/verify_elf_alignment.sh"


def patch_load_alignment(source: Path, target: Path, alignment: int) -> None:
    """Patch PT_LOAD p_align fields in an ELF64 little-endian test binary."""
    data = bytearray(source.read_bytes())
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        raise unittest.SkipTest("the alignment fixture requires a little-endian ELF64 binary")

    program_offset = struct.unpack_from("<Q", data, 32)[0]
    entry_size = struct.unpack_from("<H", data, 54)[0]
    entry_count = struct.unpack_from("<H", data, 56)[0]
    patched = 0
    for index in range(entry_count):
        offset = program_offset + index * entry_size
        if struct.unpack_from("<I", data, offset)[0] != 1:  # PT_LOAD
            continue
        # Elf64_Phdr.p_align is at byte offset 48 in the program header.
        struct.pack_into("<Q", data, offset + 48, alignment)
        patched += 1
    if patched == 0:
        raise unittest.SkipTest("the test binary has no PT_LOAD segments")
    target.write_bytes(data)


class ElfAlignmentTests(unittest.TestCase):
    def test_platform_shell_entrypoints_are_executable(self):
        for relative in (
            "scripts/build_android_engine.sh",
            "scripts/status.sh",
            "scripts/verify_elf_alignment.sh",
        ):
            path = ROOT / relative
            self.assertTrue(os.access(path, os.X_OK), f"{relative} must be executable")

    def setUp(self):
        self.source = Path("/bin/ls")
        if not self.source.is_file():
            self.skipTest("requires the standard Linux /bin/ls ELF fixture")
        self.tempdir = tempfile.TemporaryDirectory(prefix="statforge-elf-test-")
        self.work = Path(self.tempdir.name)

    def tearDown(self):
        self.tempdir.cleanup()

    def make_apk(self, library: Path | None, name: str = "test.apk") -> Path:
        apk = self.work / name
        with zipfile.ZipFile(apk, "w") as archive:
            if library is None:
                archive.writestr("README.txt", "APK without native libraries")
            else:
                archive.write(library, "lib/arm64-v8a/libfake.so")
        return apk

    def run_checker(self, apk: Path) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [str(SCRIPT), str(apk)],
            cwd=ROOT,
            text=True,
            capture_output=True,
            check=False,
        )

    def test_accepts_load_segments_aligned_to_16_kb(self):
        library = self.work / "aligned.so"
        patch_load_alignment(self.source, library, 0x4000)
        result = self.run_checker(self.make_apk(library, "aligned.apk"))
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("alignment >= 0x4000", result.stdout)

    def test_rejects_load_segments_below_16_kb(self):
        result = self.run_checker(self.make_apk(self.source, "unaligned.apk"))
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("below 0x4000", result.stdout + result.stderr)

    def test_rejects_apk_without_native_libraries(self):
        result = self.run_checker(self.make_apk(None, "no-native.apk"))
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("No native .so libraries", result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
