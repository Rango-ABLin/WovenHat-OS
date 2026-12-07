with open('docs/graphics/G1-architecture-and-abi.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Find the "## Limits, teardown and G2 prerequisites" section heading
# and add a Known Limits sidebar before it
target = "## Limits, teardown and G2 prerequisites"
idx = content.find(target)

if idx >= 0:
    # Insert the Known Limits sidebar before the target section
    sidebar = '''\n## Known Limits (sidebar)\n\n| Limit | Value | Description |\n|---|---|---|\n| MAX_DRIVERS | 16 | Maximum number of dynamically registerable drivers |\n| MAX_DEVICES | 16 | Maximum number of dynamically registerable devices |\n| MAX_NAME | 32 | Maximum length of driver/device names (printable ASCII) |\n| DisplayIo required | mutating ops | All registration/unregistration/binding operations require DisplayIo capability |\n| Registry capacity | fixed | No runtime allocation in registration/query paths; fixed-capacity in-kernel registry |\n| Surface dimensions | 2560×1200 | Maximum per-surface width × height |\n| per-owner surfaces | 4 | Maximum surfaces owned by a single process |\n| system surface budget | 4× per-owner | System-wide surface pixel budget is 4× per-owner allowance |\n| Module handle validation | dynamic | Validated via dynamic_module_live_current() per process |\n| Generation wrap | 8-bit | 8-bit generation field in surface tokens; review for wrap behavior |\n| Owner PID range | 0–max | 0 = kernel builtin; otherwise userspace PID |\n| Kind values (driver) | 1,2,3,100 | Framebuffer, VirtioGpu2d, SoftwareRenderer, Userspace |\n| Kind values (device) | 1,2,3,100 | Framebuffer, VirtioGpuPci, SoftwareHeadless, Userspace |\n\n*All limits are enforced at the kernel level. Read-only snapshot queries are capability-free.*\n\n'''

    # Insert before the target heading
    new_content = content[:idx] + sidebar + content[idx:]
    with open('docs/graphics/G1-architecture-and-abi.md', 'w', encoding='utf-8') as f:
        f.write(new_content)
    print('Known Limits sidebar added successfully at position', idx)
else:
    print('Target section', target, 'not found')
