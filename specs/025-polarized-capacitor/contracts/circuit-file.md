# Contract: Circuit File

A polarized capacitor is written as the ordinary capacitor element line preceded by its
placement line:

```text
*@rigel {"at":[20,24],"c":"C1","k":"polcap","mir":false,"rot":0}
C1 n001 n002 1u ic=0
```

- `k` is `polcap`. A plain capacitor has no `k`, as today.
- The header is `{"format":"rigelspice","version":8}` only when the file has at least one
  polarized capacitor; any other file is written with the version it has today.
- Reading: `polcap` on a `C` element gives a polarized capacitor, any other `k` for a `C` is
  dropped with a warning (existing rule), a file with no `k` gives a plain capacitor.
- A build that supports version 7 at most refuses a version 8 file with the existing
  "file format version 8 is newer…" message (FR-011).
- ngspice ignores the `*@rigel` line, so `ngspice -b` runs the file (FR-010).
