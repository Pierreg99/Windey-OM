# Architecture decision 001 / Architekturentscheidung

Goal: independent Windows compatibility, not renaming upstream code. Public documented interfaces, legally obtained black-box behavior and independently authored tests are permitted inputs. Do not copy proprietary code or make claims of formally audited clean-room provenance.

| Criterion | Weight | Independent Rust + bounded reference | C monolith | Upstream fork |
|---|---:|---:|---:|---:|
| Independence | 40 | 5 | 5 | 1 |
| Memory safety | 25 | 5 | 2 | 2 |
| Delivery feasibility | 20 | 2 | 2 | 5 |
| Portability | 15 | 4 | 4 | 4 |
| Weighted / 100 | | 85 | 70 | 49 |

Scores are design judgments, not benchmarks. Select independent Rust native core, Python reference only until differential tests pass. Rust toolchain unavailable in Wave 01 host.

Dependency DAG: PE/COFF -> guest memory + CPU/ABI -> imports/relocations -> NT objects/processes -> Win32 DLL contracts -> graphics/audio/input -> gaming runtime -> installers and UI. Native execution and JIT require an explicit isolation/security gate; no implicit host syscall passthrough. Linux first; macOS/Android/BSD separately validated. Windows is reference host.

GPU plan: implement D3D contracts and DXGI, then translation to Vulkan, optional Metal backend. No upstream graphics code assumed. Shader validation, cache keys, deterministic fixtures and per-device measurements are mandatory. No DRM/anti-cheat bypass.

Benchmark contract: matched fixture, host OS/CPU/GPU/driver, build hash, warmup, sample count, p50/p95 latency, correctness checksum; no comparison without equal workloads. Measure native Rust parser against Python reference before replacing it. No performance results available.

DE: Eigenständige Rust-Runtime als Ziel. Python dient als ausführbare Referenz. Sicherheitsgrenzen, versionierte ABI und reproduzierbare Kompatibilitätsnachweise haben Vorrang. Keine allgemeine Programmausführung in Wave 01.

## Wave 02 update
Rust source now exists with no unsafe code or external dependencies, strict PE inspection and bounded evaluator. It is not a native guest runtime. The six edition labels are parsed, not distributable packages. Win32/NT and D3D-to-Vulkan implementation require tested guest interfaces before graphics. Keep Rust tests and Python reference independent, compare aligned PE32 cases only.
