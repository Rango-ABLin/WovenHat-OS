import os
import sys

sys.path.insert(0, '.')

# Collect all graphics-related .rs files
graphics_files = []
for root, dirs, files in os.walk('kernel/src'):
    for f in files:
        if f.endswith('.rs'):
            graphics_files.append(os.path.join(root, f))

print(f"Total graphics .rs files: {len(graphics_files)}")
for f in sorted(graphics_files):
    print(f)

# Also check for graphics in other directories
for root, dirs, files in os.walk('.'):
    for f in files:
        if f.endswith('.rs') and 'graphics' in f.lower():
            path = os.path.join(root, f)
            if path not in graphics_files:
                graphics_files.append(path)

print(f"\nTotal all graphics .rs files: {len(graphics_files)}")
for f in sorted(graphics_files):
    print(f)
