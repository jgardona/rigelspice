# Source Inventory: Qucs-S Libraries

Expected content of the library, measured with the prototype described in
[research](research.md) (Qucs-S libraries at `f2964897`, ngspice-47). The generator writes the
final list to `crates/rigelspice-core/library/EXCLUDED.md`; differences from this table must be
explained.

## Libraries with offered parts

| Library (`library/*.lib`) | Offered | Terminals | Check | ngspice error |
|---------------------------|--------:|----------:|------:|--------------:|
| BJT_Extended | 1000 | | 10 | |
| VDMOS | 768 | | | 5 |
| NMOSFETs | 444 | | 1 | |
| Transistors | 337 | | 2 | 3 |
| VDMOS_IR | 168 | | | 1 |
| Diodes | 120 | | 1 | |
| Diodes_Extended | 95 | | 1 | |
| Z-Diodes | 94 | | | |
| PMOSFETs | 66 | | 1 | |
| DiodesSchottky | 42 | | | |
| Varactor | 29 | | | |
| OpAmp_140 | 15 | 4 | | 3 |
| MOSFETs | 9 | | | |
| SpiceOpamp | 9 | 2 | | |
| Varactor_RF | 6 | 1 | 1 | |
| BJT_Darlington | 6 | | | |
| LEDs | 5 | | | |
| GeDiodes | 4 | | | |
| PIN_Diodes | 3 | 1 | | |
| OpAmp_544 | 2 | 1 | | |
| **Total** | **3222** | **9** | **17** | **12** |

"Terminals": terminal count differs from the symbol. "Check": fails the family check of research R5.

Offered with corrected values (research R7): the 120 offered parts of `Diodes` and 3 of
`VDMOS_IR`. Offered on the maintainer's approval (research R6): `TL071`, `MAX495`, `ad822`,
`OP491`, `LF356` and the 6 parts of `BJT_Darlington`.

Also not offered: later entries with a name already used in the same library (7 in `Transistors`,
4 in `BJT_Extended`, 1 in `Varactor`; Qucs-S itself reads the first), and one junction FET in
`BJT_Extended`.

## Libraries not offered

| Library | Reason |
|---------|--------|
| JFETs, Thyristor, Tubes, TubesExtended | no RigelSpice symbol |
| BF998, DualGateMOSFET, Bridges, LaserDiodes, Varistors, Thermistor, Optocoupler | terminals differ from every symbol |
| 555_timer, AudioIC, MixerIC, PWM_Controller, Regulators, VoltageRegulators, VoltageReferences, VoltageComparators, OutputDevices, PhotovoltaicRelay, Neon, Crystal, RC, Loudspeaker, Transformers, Analog, Xanalogue, Ideal | integrated circuits, macros and other parts with no matching symbol |
| Digital_AUX, Digital_CD, Digital_HC, Digital_LV, Digital_XSPICE, Cores, FerritesAmidon, FerritesEpcos, FerritesFerroxcube, SPICE_TLine | outside the scope of the specification |
| OpAmps, Substrates, XyceDigital, Xyce_Digital_TTL_Technology | hidden by Qucs-S for ngspice (`library/ngspice.blacklist`) |

The prototype did not test parts of the libraries listed here. The generator records, for each,
that no entry has a matching symbol, or the reason above.
