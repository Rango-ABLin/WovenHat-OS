import contextlib
import io
from pathlib import Path
import runpy
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
HARNESS = runpy.run_path(str(ROOT / "scripts" / "test-woven-shell-qemu.py"))
CONFIG = ROOT / "kernel" / "src" / "config.rs"


class WovenShellPreflightTests(unittest.TestCase):
    def test_embedded_shell_can_exceed_the_ordinary_vfs_limit(self):
        validate = HARNESS["validate_shell_image"]
        capacity = HARNESS["vfs_node_capacity"](CONFIG)
        with tempfile.TemporaryDirectory() as temp:
            image = Path(temp) / "woven-shell"
            image.write_bytes(bytes(capacity + 1))
            with contextlib.redirect_stderr(io.StringIO()):
                self.assertTrue(validate(image, CONFIG, "20.4"))
                self.assertTrue(validate(image, CONFIG, "20.12"))
                self.assertFalse(validate(image, CONFIG, "20.1"))
                image.write_bytes(b"")
                self.assertFalse(validate(image, CONFIG, "20.4"))
                self.assertFalse(validate(image, CONFIG, "20.12"))
                self.assertFalse(validate(image.with_suffix(".missing"), CONFIG, "20.12"))
