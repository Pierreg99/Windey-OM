<div align="center">

<img src="assets/windey.svg" width="640" alt="Windey OM Ultra"/>

# WINDEY OM ULTRA

**Independent Windows compatibility and gaming runtime**

[Architecture / Architektur](docs/ARCHITECTURE.md) · [100-phase roadmap](docs/ROADMAP.md) · [Evidence / Nachweise](docs/EVIDENCE.md) · [Masterclass DE/EN](docs/MASTERCLASS.md)

</div>

## Status / Stand
Experimental Wave 02 (Rust source added; compilation not yet verified). Independently authored bounded PE32 reference parser and two-instruction evaluator. No Wine, Proton, DXVK, or VKD3D source included. No ordinary Windows applications or games supported yet. Rust implements a strict PE32/PE32+ subset, a demo instruction evaluator and integer argument/handle models; no native guest machine-code execution.

Experimenteller PE32-Referenzkern. Keine allgemeine Windows-Kompatibilität, keine nativen Builds, keine GPU- oder FPS-Nachweise. Kein offizieller Wine-, Valve- oder Microsoft-Nachfolger.

## Quickstart
Requires Python 3 (standard library only).

```sh
python3 -m unittest -v
python3 -c "from test_windey import fixture; from pathlib import Path; Path('demo.exe').write_bytes(fixture())"
python3 windey.py inspect demo.exe
python3 windey.py run-demo demo.exe
```

The generated synthetic fixture returns 42. The evaluator does not map or execute native machine code and has no guest syscall implementation.

## Target platforms
Linux first; macOS, Android, BSD experimental after native platform gates. Windows is the differential reference platform. x86-64 demo instruction decoding is authored but unverified; ARM64 execution is future work.

## Governance
Do not copy proprietary implementations or remove third-party notices. Review licenses before distribution, do not bypass DRM or anti-cheat, and never run untrusted guest code natively before isolation is demonstrated. No automatic merge. Licensing decision for this new project remains with the owner.

## Wave 02 Rust (unverified)

```sh
cargo test --locked --offline
cargo build --locked --offline
```
The stricter Rust parser intentionally rejects the old unaligned Python fixture. See [Wave 02 evidence](docs/WAVE-02.md) and [phase ledger](docs/PHASES.md).
