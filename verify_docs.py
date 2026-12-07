with open('docs/graphics/G1-architecture-and-abi.md', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

checks = [
    ('Negative test coverage', 'Negative test coverage for dynamic driver registration' in content),
    ('Known Limits sidebar', 'Known Limits (sidebar)' in content),
    ('G2 prerequisites', 'G2 prerequisites note' in content),
]

for name, result in checks:
    status = 'PASS' if result else 'FAIL'
    print(status + ': ' + name)

all_pass = all(r for _, r in checks)
overall = 'ALL PASS' if all_pass else 'SOME FAILURES'
print('\nOverall: ' + overall)
