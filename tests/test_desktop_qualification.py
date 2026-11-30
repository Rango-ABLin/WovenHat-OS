"""Host-only contract tests for the real-QEMU desktop qualification gate."""

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "test-desktop-qualification.py"
SPEC = importlib.util.spec_from_file_location("desktop_qualification", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(MODULE)


class DesktopQualificationTests(unittest.TestCase):
    def test_g0_frame_trace_preserves_fields_and_caps_records(self):
        with tempfile.TemporaryDirectory() as directory:
            serial = Path(directory) / "serial.log"
            serial.write_text("".join(
                f"woven-shell: g0 frame seq={seq} start_tick=20 dirty_rects=2 "
                "dirty_area_sum=70 present_pixels=120\n"
                for seq in range(1, 131)
            ), encoding="utf-8")
            trace = MODULE.phase7_metrics(serial)["g0_frame_trace"]
            self.assertEqual(len(trace), 128)
            self.assertEqual(trace[-1]["sequence"], 128)
            self.assertEqual(trace[0], {
                "sequence": 1,
                "start_tick": 20,
                "dirty_rectangles": 2,
                "dirty_area_sum_pixels": 70,
                "present_returned_pixels": 120,
            })

    def test_frame_timing_summary_has_samples_and_nearest_rank_tails(self):
        summary = MODULE.frame_timing_summary([10, 20, 30, 40, 50, 60, 70, 80, 90, 100])
        self.assertEqual(summary["samples"], 10)
        self.assertEqual(summary["min"], 100.0)
        self.assertEqual(summary["median"], 550.0)
        self.assertEqual(summary["p95"], 1000.0)
        self.assertEqual(summary["p99"], 1000.0)
        self.assertEqual(summary["max"], 1000.0)

    def test_phase7_metrics_labels_three_render_stages_honestly(self):
        with tempfile.TemporaryDirectory() as directory:
            serial = Path(directory) / "serial.log"
            serial.write_text(
                "woven-shell: repaint ticks=10\n"
                "woven-shell: present ticks=3\n"
                "woven-shell: frame telemetry abi=1 last_present=123 skipped=4\n"
                "woven-shell: frame telemetry missed=2 swap_interval=1 "
                "physical_present=unavailable\n",
                encoding="utf-8",
            )
            metrics = MODULE.phase7_metrics(serial)
        stages = metrics["render_stages"]
        self.assertIn("software", stages["software_submission"])
        self.assertIn("virtual", stages["virtual_completion"])
        self.assertIn("unavailable", stages["physical_presentation"])
        self.assertEqual(metrics["frame_telemetry_samples"][0]["skipped"], 4)
        self.assertEqual(metrics["pacing_summary"]["missed_vblanks_max"], 2)
        self.assertEqual(metrics["repaint_summary_ms"]["samples"], 1)

    def ppm(self, pixels: bytes, header: bytes = b"P6\n4 2\n255\n") -> bytes:
        return header + pixels

    def test_ppm_requires_real_nonuniform_frame(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "frame.ppm"
            path.write_bytes(self.ppm(b"\x00\x00\x00" * 7 + b"\xff\x00\x00"))
            self.assertEqual(MODULE.parse_ppm(path)[:2], (4, 2))

    def test_ppm_rejects_uniform_and_truncated_frames(self):
        with tempfile.TemporaryDirectory() as directory:
            uniform = Path(directory) / "uniform.ppm"
            uniform.write_bytes(self.ppm(b"\x00\x00\x00" * 8))
            with self.assertRaisesRegex(ValueError, "uniform"):
                MODULE.parse_ppm(uniform)
            truncated = Path(directory) / "truncated.ppm"
            truncated.write_bytes(self.ppm(b"\x00\x00\x00" * 7))
            with self.assertRaisesRegex(ValueError, "payload length"):
                MODULE.parse_ppm(truncated)

    def test_changed_pixels_counts_rgb_pixels(self):
        left = b"\x00\x00\x00\xff\xff\xff"
        right = b"\x00\x00\x00\xff\x00\xff"
        self.assertEqual(MODULE.changed_pixels(left, right), 1)

    def test_key_events_send_ordered_down_up_pairs(self):
        events = MODULE.key_events(("1", "ret"))
        self.assertEqual([event["type"] for event in events], ["key"] * 4)
        self.assertEqual(
            [event["data"]["down"] for event in events],
            [True, False, True, False],
        )
        self.assertEqual(
            [event["data"]["key"]["data"] for event in events],
            ["1", "1", "ret", "ret"],
        )

    def test_refresh_oracle_rejects_stale_blank_and_incomplete_frames(self):
        one = (4, 12, 4, 4, 4, 4, 14)
        ink, paper = b"\x64\xdc\xb4", b"\x2d\x41\x5a"
        blank = paper * (10 * 14)
        self.assertFalse(MODULE.bitmap_matches(10, 14, blank, 0, 0, one, ink, paper))
        self.assertFalse(MODULE.bitmap_matches(10, 14, blank[:-1], 0, 0, one, ink, paper))
        self.assertFalse(MODULE.bitmap_matches(10, 14, blank, 1, 0, one, ink, paper))

    def test_missing_qemu_and_firmware_are_unsupported(self):
        blockers = MODULE.preflight(Path("Z:/missing-qemu.exe"), Path("Z:/missing-ovmf.fd"))
        self.assertEqual(len(blockers), 2)
        self.assertTrue(all("unavailable" in blocker for blocker in blockers))

    def test_unsupported_result_never_claims_pass(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            result = {
                "status": "UNSUPPORTED",
                "pass": False,
                "unsupported_blockers": ["QEMU unavailable"],
            }
            MODULE.write_result(output, result)
            decoded = json.loads((output / "result.json").read_text(encoding="utf-8"))
            self.assertEqual(decoded["status"], "UNSUPPORTED")
            self.assertFalse(decoded["pass"])

    def test_fatal_serial_evidence_overrides_any_guest_marker(self):
        self.assertFalse(MODULE.serial_has_fatal_evidence("woven-shell: desktop ready\n"))
        self.assertTrue(MODULE.serial_has_fatal_evidence(
            "woven-shell: desktop ready\nKERNEL PANIC: page fault\n"
        ))

    def test_default_firmware_is_adjacent_to_qemu(self):
        qemu = Path("C:/qemu/qemu-system-x86_64.exe")
        self.assertEqual(
            MODULE.resolve_firmware(qemu, None),
            Path("C:/qemu/share/edk2-x86_64-code.fd"),
        )

    def test_qemu_exit_failure_preserves_exit_code_and_timings(self):
        class ExitedProcess:
            returncode = -9

            def poll(self):
                return self.returncode

        timings = {"desktop_ready_ms": 123.5}
        with tempfile.TemporaryDirectory() as directory:
            serial = Path(directory) / "serial.log"
            serial.write_text("", encoding="utf-8")
            with self.assertRaises(MODULE.GateFailure) as caught:
                MODULE.wait_marker(
                    serial, "never", float("inf"), ExitedProcess(), "phase", timings, 0.0
                )
        failure = caught.exception
        self.assertEqual(failure.qemu_exit_code, -9)
        self.assertEqual(failure.timings, timings)
        self.assertIn("exit code -9", str(failure))


if __name__ == "__main__":
    unittest.main()
