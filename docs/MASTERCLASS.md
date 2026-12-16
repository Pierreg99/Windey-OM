# Windey Engineering Masterclass / DE & EN

## 1. PE structure / PE-Aufbau
EN: Trace MZ, e_lfanew, COFF, optional header and the section table in the synthetic fixture. Distinguish RVA from raw file offset. Reject unsupported directories before interpreting bytes.
DE: Verfolge MZ, e_lfanew, COFF, optionalen Header und Sektionstabelle. Unterscheide RVA und Dateioffset. Weise nicht unterstützte Verzeichnisse vor der Auswertung zurück.

## 2. Execution boundary / Ausführungsgrenze
EN: The reference evaluator recognizes two instructions only. Add a negative fixture for each newly proposed opcode. Do not enable native execution until a real guest boundary exists.
DE: Die Referenz wertet nur zwei Instruktionen aus. Ergänze für jeden vorgeschlagenen Opcode einen Negativtest. Keine native Gast-Ausführung ohne nachgewiesene Isolierung.

## 3. Native implementation / Native Umsetzung
EN: Port parser to Rust with checked arithmetic; compare outputs and failures against reference. Expand PE32+ and ABI contracts independently.
DE: Portiere den Parser mit geprüfter Arithmetik nach Rust und vergleiche Ergebnisse und Fehler mit der Referenz. Erweitere PE32+ und ABI separat.

## 4. Gaming / Spiele
EN: Start with deterministic graphics and input fixtures. Compare against documented behavior, never claim performance without matched measurements.
DE: Beginne mit deterministischen Grafik- und Eingabetests. Vergleiche dokumentiertes Verhalten und behaupte keine Leistung ohne vergleichbare Messungen.

## 5. Rust contracts / Rust-Verträge
EN: Run cargo test --locked --offline; inspect raw and virtual ranges, create aligned PE32 and PE32+ fixtures, and compare the aligned x86 case against Python. Then validate integer calling convention locations against an independent Windows reference. The current model does not marshal calls.
DE: Rust-Tests lokal ausführen; ausgerichtete PE32- und PE32+-Fixtures prüfen; x86 gegen Python vergleichen. ABI-Argumentpositionen unabhängig unter Windows validieren. Keine tatsächliche native Aufrufvermittlung vorhanden.
