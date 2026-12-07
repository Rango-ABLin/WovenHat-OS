with open('docs/graphics/G1-architecture-and-abi.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()
for term in ['Known Limits', 'sidebar', 'limits:', 'Limit']:
    idx = content.find(term)
    if idx >= 0:
        print('Found "' + term + '" at position ' + str(idx))
        start = max(0, idx-50)
        end = min(len(content), idx+100)
        print(content[start:end])
        print('---')
