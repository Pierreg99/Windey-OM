# 100-phase delivery roadmap

Five bounded acceptance stages per domain (100 phases). Stage ordering: contract, executable slice, negative/regression suite, platform integration, evidence/review. Each stage needs an explicit result, not a completion claim based on scaffolding. Cross-domain dependencies override numbering when required.

| Phases | Domain | Domain-specific gate |
|---|---|---|
| 1–5 | Core/NT | NT object lifetime and handles |
| 6–10 | PE loader | PE32+ imports, relocations and malformed corpus |
| 11–15 | ABI | x86/x64 calling convention differential |
| 16–20 | Win32 | real API contract fixtures |
| 21–25 | WoW | 32/64-bit process interop |
| 26–30 | CPU | instruction semantics and isolation |
| 31–35 | Graphics | D3D-to-Vulkan correctness |
| 36–40 | Shaders | shader validation and cache reproducibility |
| 41–45 | Audio | PCM and latency checks |
| 46–50 | Input | controller mapping |
| 51–55 | Gaming | legally obtained game smoke tests |
| 56–60 | Synchronization | event/mutex races |
| 61–65 | Registry | persistent transactional registry |
| 66–70 | Containers | filesystem and network denial tests |
| 71–75 | Network | socket contract tests |
| 76–80 | Installer | transaction and rollback |
| 81–85 | Studio | accessible native UI |
| 86–90 | SDK | version and plugin boundary tests |
| 91–95 | Benchmark | matched workload p95 and correctness |
| 96–100 | Hub | offline catalog and consent |

Wave 01: bounded PE32 reference slice and 10 local test methods; no domain fully accepted. All 100 formal phases remain open or partial until individual gate evidence exists. Wave 02: native Rust loader + differential fixtures; PE32+ parser, section overlaps, image alignment, optional-header invariants, imports and relocations in isolated incremental steps. Stop on regression or missing permission. No auto-merge, paid infrastructure or broad release.

Wave 02: Rust source and test cases authored, Python regression reproduced. No phase accepted. Detailed 100-item state: [PHASES.md](PHASES.md). No new remote workflow triggered by this task.
