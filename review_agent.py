with open('docs/agent-coordination.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Find and show the current G1 section
idx = content.find('G1 increment for dynamic')
if idx >= 0:
    print('Current G1 section:')
    print(content[idx:idx+1500])
else:
    print('G1 section not found')
