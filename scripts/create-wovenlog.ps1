# Create a WOVENLOG partition on a USB drive for WovenHat OS diagnostic logging.
# This script creates a FAT32 partition labelled WOVENLOG on the specified disk.
# Run as Administrator.

param(
    [int]$DiskNumber = 4,
    [string]$Label = "WOVENLOG"
)

$ErrorActionPreference = "Stop"

# Verify disk exists and is USB
$disk = Get-Disk -Number $DiskNumber
if ($disk.BusType -ne 'USB') {
    Write-Error "Disk $DiskNumber is not a USB drive. Aborting for safety."
    exit 1
}
Write-Host "Target: Disk $DiskNumber - $($disk.FriendlyName) ($([math]::Round($disk.Size/1MB,0)) MB)"

# Clear the disk
Clear-Disk -Number $DiskNumber -RemoveData -Confirm:$false

# Create a single FAT32 partition
$partition = New-Partition -DiskNumber $DiskNumber -UseMaximumSize
Format-Volume -Partition $partition -FileSystem FAT32 -NewFileSystemLabel $Label -Confirm:$false

Write-Host "Created WOVENLOG partition on Disk $DiskNumber"
Write-Host "Drive letter: $($partition.DriveLetter)"
