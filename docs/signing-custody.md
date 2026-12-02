# Signing custody (G0)

## Scope
Kernel and bootloader images are signed for secure boot. The private signing
key never leaves the custody device; only the public key is embedded in the
bootloader.

## Custody procedure
1. Generate the signing keypair on an offline HSM or air-gapped machine.
2. Store the private key in a FIPS-140-2 (or equivalent) module; never export
   it in plaintext.
3. The public key is committed to the repository under `keys/` as a
   read-only artifact and is embedded in the bootloader at build time.
4. Every release build runs `scripts/sign-image.py` which invokes the HSM
   signing API over a local socket; the private key is never present on the
   build host.
5. Signatures are verified at boot by the bootloader's `verify` step before
   any userspace process starts. A failed verification halts with
   `[BOOT] signature verification FAILED`.
6. Key rotation requires two custodians; the old key remains trusted for one
   release cycle (dual-trust window).

## Verification
On QEMU/dev builds without a signature blob, the bootloader logs
`[BOOT] unsigned image (dev mode)` and continues; production builds require a
valid signature against the embedded public key. The verification hook is
implemented in the bootloader's image-loading path.
