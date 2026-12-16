# Wave 02 / Nachweise

Base: 065bc36e175529d22aa043da53779aff51c6f158 (PR #1 merged before this wave). A new draft branch is required. Manual workflow dispatch for Wave 01 returned no runs. No workflow dispatch requested in this wave.

## Actual local verification
Python 3.13.5: 10/10 unittest methods passed (including 518 truncated prefixes), 0.003s. Both local source copies match Git object hashes from the base:
- windey.py: 3dce80f7420c85e8e15003fb4c94d88ebe175ca8
- test_windey.py: be13d5b5f1f8149007c3a1e6a590b2c42129d3ca

## New Rust source
14 test functions authored, NOT_RUN. Compiler and Cargo absent from PATH; searched typical tool directories; local network cannot resolve github.com. No Rust build, no CI result, no GPU test and no real Windows compatibility claimed. Lockfile is manually authored for a dependency-free crate and needs cargo verification. No third-party source used.

Strict PE subset: x86/x64 machine/magic, bounded file and image, aligned headers/sections, raw and virtual overlap rejection, RX entry, directory rejection. No imports, relocations, DLLs, TLS, SEH, guest mapping or general instruction execution. Old Python fixture remains unchanged; it does not satisfy the stricter alignment checks. Differential aligned fixtures still required. Models: integer x86/x64 argument positions, bounded non-reusing handle table, six named edition capabilities; no implemented Windows API or OS sandbox.

Next: compile and run all Rust tests, then compare aligned fixtures, mutation cases and actual Windows ABI reference; implement bounded memory and relocation/import support before guest execution. Win32, graphics, Vulkan, games and native integrations remain open.

DE: Python-Regressionsnachweis erbracht. Rust-Code vorhanden, jedoch nicht kompiliert. Keine automatische CI-Auslösung durch uns, keine unbewiesenen Phasenabnahmen.
