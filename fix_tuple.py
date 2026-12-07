with open('kernel/src/hal/pci.rs', 'r', encoding='utf-8', errors='replace') as f:
    content = f.read()

# Fix: use proper tuple access
content = content.replace('if .1 == 0 {', 'let (_devices, dev_count) = devices; if dev_count == 0 {')

with open('kernel/src/hal/pci.rs', 'w', encoding='utf-8') as f:
    f.write(content)
print('Fixed tuple access')