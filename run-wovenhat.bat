@echo off
REM WovenHat OS - Full Launch Script
REM Includes: NVMe SSD, USB flash drive, USB keyboard, USB mouse
REM Run as Administrator for best compatibility

set QEMU=C:\Program Files\qemu\qemu-system-x86_64.exe
set FW=C:\Program Files\qemu\share\edk2-x86_64-code.fd
set IMG=D:\WovenHat-OS-output\wovenhat-os-latest.img
set NVME=D:\WovenHat-OS-output\test-nvme.img
set USB=D:\WovenHat-OS-output\test-usb.img
set SERIAL=D:\WovenHat-OS-output\audit-artifacts\qemu-full.log

if not exist "%NVME%" (
    echo Creating NVMe disk image...
    python -c "import struct; size=256*1024*1024; data=bytearray(size); data[0:3]=b'\xEB\x58\x90'; data[3:11]=b'MSWIN4.1'; data[11]=0; data[12]=2; data[13]=8; data[14]=0x20; data[16]=2; data[21]=0xF8; struct.pack_into('<I',data,32,524288); struct.pack_into('<I',data,36,1024); struct.pack_into('<I',data,44,2); struct.pack_into('<H',data,48,1); struct.pack_into('<H',data,50,6); data[64]=0x80; data[66]=0x29; struct.pack_into('<I',data,67,0x12345678); data[71:82]=b'WOVENHAT   '; data[82:90]=b'FAT32   '; data[510]=0x55; data[511]=0xAA; fo=32*512; struct.pack_into('<I',data,fo,0x0FFFFFF8); struct.pack_into('<I',data,fo+4,0xFFFFFFFF); struct.pack_into('<I',data,fo+8,0xFFFFFFFF); open('%NVME%','wb').write(data); print('Created NVMe disk')"
)

if not exist "%USB%" (
    echo Creating USB disk image...
    python -c "import struct; size=32*1024*1024; data=bytearray(size); data[0:3]=b'\xEB\x58\x90'; data[3:11]=b'MSWIN4.1'; data[11]=0; data[12]=2; data[13]=8; data[14]=0x20; data[16]=2; data[21]=0xF8; struct.pack_into('<I',data,32,65536); struct.pack_into('<I',data,36,64); struct.pack_into('<I',data,44,2); struct.pack_into('<H',data,48,1); struct.pack_into('<H',data,50,6); data[64]=0x80; data[66]=0x29; struct.pack_into('<I',data,67,0x12345678); data[71:82]=b'WOVENHAT   '; data[82:90]=b'FAT32   '; data[510]=0x55; data[511]=0xAA; fo=32*512; struct.pack_into('<I',data,fo,0x0FFFFFF8); struct.pack_into('<I',data,fo+4,0xFFFFFFFF); struct.pack_into('<I',data,fo+8,0xFFFFFFFF); open('%USB%','wb').write(data); print('Created USB disk')"
)

echo Starting WovenHat OS with all devices...
"%QEMU%" -accel whpx -machine q35 -m 256M -smp 1 -display gtk -serial file:"%SERIAL%" -device isa-debug-exit,iobase=0xf4,iosize=0x04 -drive if=pflash,format=raw,readonly=on,file="%FW%" -drive if=none,id=boot,format=raw,readonly=on,file="%IMG%" -device virtio-blk-pci,drive=boot,bootindex=1 -drive if=none,id=nvme0,format=raw,file="%NVME%" -device nvme,drive=nvme0,serial=nvme-1 -device qemu-xhci,id=xhci -drive if=none,id=stick,format=raw,file="%USB%" -device usb-storage,drive=stick,bus=xhci.0 -device usb-kbd,bus=xhci.0 -device usb-mouse,bus=xhci.0
