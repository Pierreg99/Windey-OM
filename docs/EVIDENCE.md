# Wave 01 evidence / Nachweise

Local Python run: python3 -m unittest -v; 10 test methods passed including 518 truncated prefixes, unsigned immediate, bad machine, non-executable entry, bad directory count, DLL rejection, unsupported opcode, missing entry and normal return. Synthetic fixture only; evaluator recognizes MOV EAX, imm32; RET and returns the immediate. It is not a general CPU emulator, full PE validator or sandbox. PE alignment, imports, relocations, overlapping sections outside the entry region and PE32+ are unimplemented.

Rust compiler unavailable in execution host: NOT_RUN. Native GUI, GPU, actual Windows software and games, hardware FPS, platform installation, CI: NOT_RUN. GitHub CI is manual dispatch only; no paid runners configured. No claim of completed formal phases. Independent provenance has not been externally audited.
