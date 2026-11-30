"""Compare same-day 1280x800 desktop captures with only live time digits ignored."""

import argparse
import json
from pathlib import Path
import runpy


PARSE_PPM = runpy.run_path(
    str(Path(__file__).with_name("test-desktop-qualification.py"))
)["parse_ppm"]
SCENES = ("settings-window-open.ppm", "settings-keyboard-refresh.ppm")
# The Settings client is at (64, 64); its clock is at client (22, 124).
# Digit rows are 7 logical pixels high and advance 6 pixels per character.
# The desktop captures are at scale 2.
RECTS = {
    "taskbar_clock": (1184, 770, 1280, 784),
    "settings_hour": (232, 376, 256, 390),
    "settings_minute": (420, 376, 444, 390),
    "settings_second": (640, 376, 664, 390),
}


def compare(before: Path, after: Path) -> dict[str, int]:
    w, h, a = PARSE_PPM(before)
    aw, ah, b = PARSE_PPM(after)
    if (w, h) != (1280, 800) or (aw, ah) != (w, h):
        raise ValueError("comparison requires two 1280×800 captures")
    counts = dict.fromkeys((*RECTS, "outside"), 0)
    for offset in range(0, len(a), 3):
        if a[offset:offset + 3] == b[offset:offset + 3]:
            continue
        y, x = divmod(offset // 3, w)
        region = next(
            (name for name, (x0, y0, x1, y1) in RECTS.items()
             if x0 <= x < x1 and y0 <= y < y1),
            "outside",
        )
        counts[region] += 1
    return counts


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    args = parser.parse_args()
    results = {
        scene: compare(args.before / scene, args.after / scene)
        for scene in SCENES
    }
    print(json.dumps(results, indent=2))
    return int(any(row["outside"] for row in results.values()))


if __name__ == "__main__":
    raise SystemExit(main())
