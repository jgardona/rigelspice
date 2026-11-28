# Raw file fixtures

Generated with ngspice-47 (`ngspice --version`: "ngspice-47 : Circuit level simulation program")
from the netlists in this folder:

```sh
ngspice -b -r tran_binary.raw rc_tran.cir
ngspice -b -r ac_complex.raw rc_ac.cir
SPICE_ASCIIRAWFILE=1 ngspice -b -r dc_ascii.raw r_dc.cir
ngspice -b -r two_plots.raw rc_tran_ac.cir
```

They are test data for `tests/rawfile.rs`; regenerate them only together with the expectations
in that file.
