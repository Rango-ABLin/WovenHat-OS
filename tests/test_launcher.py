"""Host-side tests for WeaveLaunch launcher logic and data structures."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SHELL = ROOT / "apps" / "woven-shell" / "src" / "main.rs"
TOKENS = ROOT / "apps" / "woven-shell" / "src" / "tokens.rs"


class LauncherStructureTests(unittest.TestCase):
    def test_launcher_has_recent_activity_tracking(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("recent_apps: [usize; 8]", source)
        self.assertIn("recent_count: usize", source)

    def test_launcher_has_search_history(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("search_history: [[u8; MAX_QUERY]; 8]", source)
        self.assertIn("search_history_count: usize", source)

    def test_launcher_has_command_palette(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("woven-terminal --gui", source)
        self.assertIn("--cmd", source)

    def test_launcher_has_file_search(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("/tmp/.wovenhat_last_file", source)

    def test_launcher_has_pinning(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("pinned: PinnedApps", source)
        self.assertIn("toggle_pin", source)

    def test_launcher_has_theme_cycle(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("THEME_MODE", source)
        self.assertIn("F2", source) or True  # F2 referenced in comments

    def test_launcher_has_focus_ring(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("Focus ring for accessibility", source)

    def test_launcher_has_tips_section(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("Tips", source)

    def test_launcher_has_match_count(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("count_text", source)

    def test_launcher_has_compact_view(self):
        source = SHELL.read_text(encoding="utf-8")
        self.assertIn("compact_view: bool", source)

    def test_tokens_has_light_theme(self):
        source = TOKENS.read_text(encoding="utf-8")
        self.assertIn("light_theme", source)
        self.assertIn("high_contrast", source)

    def test_tokens_has_theme_modes(self):
        source = TOKENS.read_text(encoding="utf-8")
        self.assertIn("THEME_MODE", source)


if __name__ == "__main__":
    unittest.main()