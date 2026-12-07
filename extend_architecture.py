with open('docs/graphics/G1-architecture-and-abi.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# The architecture doc has key sections. Let me check what currently exists
# and expand the syscall inventory and Known Limits for full G1.0-G1.18

# First, let's find the current Known Limits sidebar position and content
import re

# Check for Known Limits sidebar
if 'Known Limits (sidebar)' in content:
    print('Known Limits sidebar EXISTS')
    # Print it
    idx = content.find('Known Limits (sidebar)')
    sidebar_end = content.find('##', idx+1)
    if sidebar_end < 0:
        sidebar_end = idx + 500
    print(content[idx:sbier_end])
else:
    print('Known Limits sidebar NOT found at expected position')

# Check for Negative test coverage
if 'Negative test coverage for dynamic driver registration' in content:
    print('\nNegative test coverage section EXISTS')
    idx = content.find('Negative test coverage for dynamic driver registration')
    print(content[idx:idx+800])
else:
    print('\nNegative test coverage section NOT found')

# Check for G2 prerequisites
if 'G2 prerequisites note' in content:
    print('\nG2 prerequisites section EXISTS')
    idx = content.find('G2 prerequisites note')
    print(content[idx:idx+800])
else:
    print('\nG2 prerequisites section NOT found')

# Check the syscall inventory table header
print('\n\nLooking for syscall inventory table...')
if '| Number | Call |' in content:
    print('Syscall inventory table header EXISTS')
    # Find it
    idx = content.find('| Number | Call |')
    print(content[idx:idx+300])
else:
    print('Syscall inventory table header NOT found')

# Check the "Full G1.0-G1.18 Closure" header
if 'Full G1.0-G1.18 Closure' in content:
    print('\n\nFull G1.0-G1.18 Closure header EXISTS')
else:
    print('\n\nFull G1.0-G1.18 Closure header NOT found')
