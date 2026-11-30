# RigelSpice Examples

Ready-to-run circuits ported from the ngspice examples of
[Qucs-S](https://github.com/ra3xdh/qucs_s). Open one in RigelSpice with **File → Open** and run it
with **Simulation → Run**; the drawing says what the circuit shows and which signals to look at.
Each file is also a plain netlist that runs with `ngspice -b <file>`. A transistor or diode uses
a part of the built-in library where the library has the same model; other models are written in a
text block on the drawing. If you save changes over an example and want the original back, run
`git restore examples/`.

## License

These circuits are ported from the Qucs example schematics distributed with Qucs-S, which are free
software under the GNU General Public License, version 2 or (at your option) any later version.
They are distributed here under GPL-3.0-or-later, the license of RigelSpice (see
[LICENSE](../LICENSE)), without any warranty. Every file names the schematic it comes from.

Qucs and Qucs-S authors: Michael Margraf and Stefan Jahn (original developers); Guilherme Brondani
Torri, Mike Brinson, Richard Crozier, Bastien Roucaries, Frans Schreuder, Vadim Kuznetsov, Claudio
Girardi, Felix Salfelder and Andres Martinez Mera (current developers); Jens Flucke, Raimund
Jacob, Vincent Habchi, Toyoyuki Ishikawa, Gopala Krishna A, Helene Parruitte, Gunther Kraut,
Andrea Zonca, Clemens Novak, You-Tang Lee and the other contributors listed in the `AUTHORS` file
of Qucs-S (former developers and contributors).

## Ported

- [B Sources](b-sources/): 3 examples
- [Devices](devices/): 8 examples
- [General Electronics](general-electronics/): 12 examples
- [NGspice features](ngspice-features/): 3 examples
- [Power Electronics](power-electronics/): 1 example
- [RF](rf/): 19 examples

| Category | File | Description | Analysis | Source | Differences |
|----------|------|-------------|----------|--------|-------------|
| B Sources | [tunnel-diode-b-source.cir](b-sources/tunnel-diode-b-source.cir) | Tunnel diode current as an equation of a behavioral source | DC sweep, operating point | `B-Sources/B-source_Tunnel_Diode.sch` | The current probe is a 0 V source |
| B Sources | [analog-multiplier.cir](b-sources/analog-multiplier.cir) | Multiplier built from a behavioral voltage source | Transient | `B-Sources/B-sources.sch` | A 1 Gohm resistor loads each of the outputs in1, in2 and mul, which RigelSpice requires to be connected; it changes no voltage |
| B Sources | [analog-multiplier-voltage-and-current.cir](b-sources/analog-multiplier-voltage-and-current.cir) | Multiplier built from behavioral voltage and current sources | Transient | `B-Sources/B-sources_updated.sch` | A 1 Gohm resistor loads each of the outputs in1, in2 and vmul, which RigelSpice requires to be connected; it changes no voltage |
| Devices | [bjt-dc-curves.cir](devices/bjt-dc-curves.cir) | Current-voltage curves of a bipolar transistor, base current sweep | DC sweep, operating point | `Devices/BJT_dc.sch` | The sweep steps are signals of one plot; the current probe is a 0 V source |
| Devices | [bjt-temperature-sweep.cir](devices/bjt-temperature-sweep.cir) | Bias point of a bipolar transistor over temperature | DC temperature sweep, operating point | `Devices/BJT_T_swp.sch` | The current probe is a 0 V source |
| Devices | [bjt-temper-sweep.cir](devices/bjt-temper-sweep.cir) | Bias point of a bipolar transistor over temperature | DC temperature sweep, operating point | `Devices/BJT_TEMPER_swp.sch` | The current probe is a 0 V source; TEMP=TEMPER, the default of ngspice, is not written on the transistor |
| Devices | [bjt-characteristics.cir](devices/bjt-characteristics.cir) | Output characteristics of a bipolar transistor, base current sweep | DC sweep, operating point | `Devices/charac.sch` | The sweep steps are signals of one plot; the current probe is a 0 V source |
| Devices | [diode-cv-curve.cir](devices/diode-cv-curve.cir) | Capacitance-voltage curve of a p-n junction, computed by a script | AC at 1 MHz per bias voltage | `Devices/CV_curve.sch` | The curve is a plot of its own with the bias voltage as its scale |
| Devices | [diode-sweep.cir](devices/diode-sweep.cir) | Current-voltage curve of a rectifier diode | DC sweep, operating point | `Devices/diode.sch` | The current probe is a 0 V source |
| Devices | [diode-double-sweep.cir](devices/diode-double-sweep.cir) | Rectifier diode curves, sweep of a series resistance | DC sweep, operating point | `Devices/diode_dblswp_qucs.sch` | The sweep steps are signals of one plot; the current probe is a 0 V source |
| Devices | [bjt-gyrator.cir](devices/bjt-gyrator.cir) | Gyrator: a transistor and a capacitor act as an inductor | Transient, AC, operating point | `Devices/gyrator.sch` | None |
| General Electronics | [2n3904-follower.cir](general-electronics/2n3904-follower.cir) | Emitter follower amplifier with a 2N3904 transistor | AC, transient, operating point | `General Electronics/2N3904_follower.sch` | The current probes are 0 V sources |
| General Electronics | [active-bandpass.cir](general-electronics/active-filters/active-bandpass.cir) | Active band-pass filter with one op-amp | AC, operating point | `General Electronics/Active Filters/active_bp.sch` | The op-amp is the ideal op-amp (1 Tohm input, 1 mohm output); the output stays within the 15 V limit of the original |
| General Electronics | [notch-filter.cir](general-electronics/active-filters/notch-filter.cir) | Notch filter with a two op-amp gyrator | AC, operating point | `General Electronics/Active Filters/notch.sch` | The op-amps are ideal op-amps (1 Tohm input, 1 mohm output); their outputs stay within the 15 V limit of the original |
| General Electronics | [audio-amplifier.cir](general-electronics/audio-amplifiers/audio-amplifier.cir) | Hi-Fi push-pull audio power amplifier with discrete transistors | Transient, AC, operating point | `General Electronics/Audio Amplifiers/audio_amp.sch` | None |
| General Electronics | [audio-amplifier-thd.cir](general-electronics/audio-amplifiers/audio-amplifier-thd.cir) | Harmonic distortion of the audio amplifier by Fourier analysis | Transient, Fourier | `General Electronics/Audio Amplifiers/audio_amp_thd.sch` | The Fourier table is printed to the output log |
| General Electronics | [dac-output-filter.cir](general-electronics/dac-output-filter.cir) | Output filter of a digital-to-analog converter around one op-amp | AC, operating point | `General Electronics/DAC_out.sch` | The voltage probes are the node names out and amp; the op-amp is the ideal op-amp (1 Tohm input, 1 mohm output); the current probes are 0 V sources |
| General Electronics | [rc-filter-fft.cir](general-electronics/rc-filter-fft.cir) | RC low-pass filter: square wave response and FFT spectrum | Transient, FFT | `General Electronics/RC_filter_FFT.sch` | The transient used only for the FFT is not shown |
| General Electronics | [schmitt-trigger.cir](general-electronics/schmitt-trigger.cir) | Two-transistor Schmitt trigger switching on a ramp | Transient | `General Electronics/schmitt.sch` | None |
| General Electronics | [current-source-generator.cir](general-electronics/waveform-generation/current-source-generator.cir) | Triangle wave generator from pulsed and constant current sources | Transient | `General Electronics/Waveform Generation/Current_Source_Generator.sch` | None |
| General Electronics | [sawtooth-opamp.cir](general-electronics/waveform-generation/sawtooth-opamp.cir) | Sawtooth oscillator and comparator with three op-amps | Transient | `General Electronics/Waveform Generation/sawtooth-2.sch` | The op-amps are behavioral sources with the 15 V limit of the original, since the RigelSpice op-amp does not clip; the script selects Gear integration, set in the original schematic but missing from the exported netlist, without which the run fails; a 1 Tohm resistor connects each node that only a formula reads |
| General Electronics | [sawtooth-transistor.cir](general-electronics/waveform-generation/sawtooth-transistor.cir) | Sawtooth oscillator from two cross-coupled transistors | Transient | `General Electronics/Waveform Generation/sawtooth-3.sch` | None |
| General Electronics | [triangle-wave-generator.cir](general-electronics/waveform-generation/triangle-wave-generator.cir) | Triangle wave generator with current sources and a reference pulse | Transient | `General Electronics/Waveform Generation/Triangle_Wave_Generator.sch` | None |
| NGspice features | [nutmeg-script.cir](ngspice-features/nutmeg-script.cir) | Scripted amplifier measurements: AC, transient, FFT spectrum, noise, distortion and THD sweep | Operating point, AC, transient, FFT, noise, distortion, Fourier | `NGspice features/nutmeg_script.sch` | The script writes no files, so every plot reaches the plot list; the parameters Vin and Fin are written as values on V1 and changed with alter; distortion results are the two plots of each distortion analysis; the harmonic distortion sweep uses reltol=1e-6, because at the default tolerance its values vary by about 3 percent with the order of the elements |
| NGspice features | [parameter-sweep.cir](ngspice-features/parameter-sweep.cir) | Parameter sweep: resonance of an RLC circuit for five resistances | AC sweep, transient | `NGspice features/par_sweep_test.sch` | The sweep steps are signals of one plot; the current probe is a 0 V source |
| NGspice features | [sensitivity-ac-and-dc.cir](ngspice-features/sensitivity-ac-and-dc.cir) | Sensitivity of a voltage divider: against frequency, and at DC for ten resistances | AC sensitivity, DC sensitivity | `NGspice features/sensitivityACandDC.sch` | The DC sensitivities of R1 and R2 are gathered in one plot instead of a text file |
| Power Electronics | [preregulator.cir](power-electronics/preregulator.cir) | Series regulator with a Zener reference and a pass transistor | DC sweep, operating point | `Power Electronics/preregulator.sch` | None |
| RF | [distortion.cir](rf/amplifiers/distortion-simulations/distortion.cir) | Harmonic and intermodulation distortion of a transistor amplifier | Distortion, AC, operating point | `RF/Amplifiers/Distortion simulations/Distortion.sch` | The exported Qucs-S script fails with ngspice because it reads plots that do not exist; here each distortion result is kept as its own plot; the distortion amplitudes of V2 and V3 are set by the script; the current probe is a 0 V source |
| RF | [bjt-fourier.cir](rf/amplifiers/q2n2222a/bjt-fourier.cir) | Harmonics of an overdriven transistor amplifier by Fourier analysis | Transient, Fourier, AC, operating point | `RF/Amplifiers/Q2N2222A/BJT-four.sch` | The Fourier tables are printed to the output log; the current probe is a 0 V source |
| RF | [bjt-noise.cir](rf/amplifiers/q2n2222a/bjt-noise.cir) | Noise of a transistor amplifier for twenty collector resistances | Noise, resistor sweep | `RF/Amplifiers/Q2N2222A/BJT-noise.sch` | The spectra of the sweep are signals of one plot and the integrated noise is gathered in another instead of a text file; the current probe is a 0 V source |
| RF | [bjt-load-sweep.cir](rf/amplifiers/q2n2222a/bjt-load-sweep.cir) | Transistor amplifier, sweep of the collector resistor: waveforms, gain and load power | AC sweep, transient sweep, operating point | `RF/Amplifiers/Q2N2222A/BJT-swp.sch` | The sweep steps are signals of one plot per analysis; the current probe is a 0 V source |
| RF | [bjt-amplifier.cir](rf/amplifiers/q2n2222a/bjt-amplifier.cir) | Common-emitter amplifier: gain, waveforms and load power | AC, transient, operating point | `RF/Amplifiers/Q2N2222A/BJT.sch` | The current probe is a 0 V source; the load resistance in the power formula is written as 47k |
| RF | [selective-amplifier.cir](rf/amplifiers/selective-amplifier.cir) | Tuned common-emitter amplifier: gain and phase around resonance | AC, operating point | `RF/Amplifiers/selective_amp.sch` | None |
| RF | [ne520-amplifier.cir](rf/amplifiers/ne520-amplifier.cir) | Broadband transistor amplifier modeled after the NE520 | AC, operating point | `RF/Amplifiers/Signetics_NE520.sch` | None |
| RF | [x2-100mhz-bipolar.cir](rf/frequency-multipliers/x2-100mhz-bipolar.cir) | Frequency doubler with bipolar transistors: waveforms and FFT spectrum | Transient, FFT, operating point | `RF/Frequency Multipliers/X2_100_Bipolar.sch` | The transient used only for the FFT is not shown; it runs with reltol=1e-5, because at the default tolerance of the original the spectrum is about 25 percent from its converged value |
| RF | [group-delay-ac.cir](rf/miscellaneous/group-delay-simulations/group-delay-ac.cir) | Butterworth low-pass filter: gain, phase and group delay | AC, operating point | `RF/Miscellaneous/Group Delay Simulations/groupdelay_ac.sch` | None |
| RF | [rcl-resonance.cir](rf/miscellaneous/rcl-resonance.cir) | Resonance of a series RCL circuit: gain, phase and step into resonance | AC, transient | `RF/Miscellaneous/RCL_resonance.sch` | The current probe is a 0 V source |
| RF | [single-balanced-cmos-fft.cir](rf/mixers/single-balanced-cmos-fft.cir) | Active CMOS mixer: output spectrum with the mixing products | Transient, FFT | `RF/Mixers/single_balanced_CMOS_FFT.sch` | The transient used only for the FFT is not shown; the equation S=db(v(out)) of the original is computed from the differential output |
| RF | [single-balanced-cmos-transient.cir](rf/mixers/single-balanced-cmos-transient.cir) | Active CMOS mixer: waveforms of the mixed signal | Transient | `RF/Mixers/single_balanced_CMOS_TRAN.sch` | None |
| RF | [bjt-phase-shift-oscillator.cir](rf/oscillators/bjt-phase-shift-oscillator.cir) | RC phase shift oscillator: waveforms and spectrum | Transient, FFT | `RF/Oscillators/BJT_Phase_Shift_Osc.sch` | The transient used only for the FFT is not shown |
| RF | [colpitts-common-base.cir](rf/oscillators/colpitts-common-base.cir) | Common-base Colpitts oscillator | Transient | `RF/Oscillators/colpitts_base.sch` | None |
| RF | [lc-oscillator.cir](rf/oscillators/lc-oscillator.cir) | Cross-coupled LC oscillator: waveforms and spectrum | Transient, FFT | `RF/Oscillators/lc_osc.sch` | The transient used only for the FFT is not shown |
| RF | [rf-oscillator.cir](rf/oscillators/rf-oscillator.cir) | Two-transistor Peltz oscillator: waveform and spectrum | Transient, FFT | `RF/Oscillators/rf_osci.sch` | The transient used only for the FFT is not shown |
| RF | [crystal-colpitts-oscillator.cir](rf/oscillators/crystal-colpitts-oscillator.cir) | Crystal oscillator with a parametrized crystal model | Transient | `RF/Oscillators/XTAL_colpitts.sch` | None |
| RF | [voltage-multiplier.cir](rf/power-detector/voltage-multiplier.cir) | Two-stage Villard voltage multiplier, a rectifier cascade | Transient | `RF/Power Detector/multiplier.sch` | None |
| RF | [voltage-doubler.cir](rf/power-detector/voltage-doubler.cir) | Diode voltage doubler as a power detector: a rectifier at 500 MHz | Transient | `RF/Power Detector/VoltageDoubler.sch` | None |

## Not ported

| Source | Reason |
|--------|--------|
| `Devices/BSIM4/BSIM4_inv.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/BSIM4/BSIM4_Ring_Osc.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/BSIM4/BSIM4_x1_TRAN.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/EDD-Q-test.sch` | Missing part: equation-defined device (`EDD`) |
| `Devices/FET noise/fet.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/FET noise/fet_noise.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`), subcircuit (`Sub`) |
| `Devices/fhr01fh.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `Devices/MESFETs/NE3509_sub.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/MESFETs/NE3509_sub_Id_Vg.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/MESFETs/Statz_sub.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/MESFETs/Statz_sub_Id_Vg.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/MESFETs/testACMESFETCL1.sch` | Missing part: library component (`Lib`) |
| `Devices/MESFETs/testDCIdsVgs.sch` | Missing part: library component (`Lib`) |
| `Devices/MESFETs/testDCMESFETCL1.sch` | Missing part: library component (`Lib`) |
| `Devices/single_phase_transformer.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/Tunnel_Diode_EDD.sch` | Missing part: equation-defined device (`EDD`) |
| `Devices/XTAL/quarz.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/XTAL/quarz_test.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/XTAL/XTAL.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Digital/flip_flops_truth_tables.sch` | Missing part: digital flip-flop (`DFF`), digital flip-flop (`dff_SR`), digital flip-flop (`jkff_SR`), digital flip-flop (`tff_SR`) |
| `General Electronics/555timer_osc.sch` | Missing part: library component (`Lib`) |
| `General Electronics/chargepump.sch` | Missing part: MOS transistor drain and source area and perimeter (`Ad`, `As`, `Pd`, `Ps`), without which the circuit does not simulate |
| `General Electronics/gain_phase_AC.sch` | Missing part: subcircuit (`Sub`) |
| `General Electronics/opamp_gyrator.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `General Electronics/singleOPV.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `General Electronics/Test_tran_coup.sch` | Missing part: library component (`Lib`) |
| `General Electronics/Waveform Generation/Sawtooth-discreet.sch` | Missing part: library component (`Lib`) |
| `MagneticCores/core_test.sch` | Missing part: magnetic core (`CORE`), winding (`WINDING`) |
| `MagneticCores/core_test_BH.sch` | Missing part: magnetic core (`CORE`) |
| `Miscellaneous/example_sub_subcircuit.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/example_subcircuit.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/schematic_symbols.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/time_resistor.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `OpenVAF/Tunnel_Ngspice_prj/tunn.sch` | Missing part: user-compiled Verilog-A model (`tunnel`) |
| `Power Electronics/Full_wave.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/Full_Wave_Bridge_Rectifier_PS.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/IRFZ44_switch.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/LM317_test.sch` | Missing part: library component (`Lib`) |
| `RF/Amplifiers/Distortion simulations/Amp_Two_Tone.sch` | Missing part: library component (`Lib`), S-parameter port (`Pac`) |
| `RF/Amplifiers/JFET_Cascode.sch` | Missing part: junction FET (`JFET`) |
| `RF/Amplifiers/s_param_wideband_amp.sch` | Missing part: S-parameter analysis (`.SP`), coupled inductors (`K_SPICE`), S-parameter port (`Pac`) |
| `RF/Amplifiers/s_param_wideband_amp_noise.sch` | Missing part: S-parameter analysis (`.SP`), coupled inductors (`K_SPICE`), S-parameter port (`Pac`) |
| `RF/Amplifiers/Tube Amplifiers/JCM-800.sch` | Missing part: library component (`Lib`) |
| `RF/Amplifiers/Tube Amplifiers/Tube_amp6V6.sch` | Missing part: library component (`Lib`) |
| `RF/Frequency Multipliers/X5_500.sch` | Missing part: S-parameter port (`Pac`) |
| `RF/Miscellaneous/Comb_Gen.sch` | Missing part: library component (`Lib`) |
| `RF/Miscellaneous/giacoletto.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/Group Delay Simulations/groupdelay_sp.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/LCR-1.sch` | Missing part: relay (`Relais`) |
| `RF/Miscellaneous/Relay.sch` | Missing part: relay (`Relais`) |
| `RF/Miscellaneous/SmithChartTest.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/stab.sch` | Missing part: S-parameter port (`Pac`) |
| `RF/Mixers/active_mixer.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/DBM_Mixer.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/gilbert.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/Mixer_FFT.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/classic_osci_2.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/colpitts.sch` | Missing part: junction FET (`JFET`) |
| `RF/Oscillators/NE555_disc_Oscillator.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/sym_osci.sch` | Missing part: library component (`Lib`) |
| `RF/RFLumpComp/Test_chip_res_basic.sch` | Missing part: library component (`Lib`) |
| `RF/RFLumpComp/Test_RATF_EquivCircD.sch` | Missing part: library component (`Lib`) |
| `XSPICE_CM/testRFind.sch` | Missing part: subcircuit (`Sub`) |

## Candidates for later features

Parts that RigelSpice cannot draw or hold yet, with the number of Qucs-S examples that need each:

| Missing part | Examples |
|--------------|----------|
| library component (`Lib`) | 23 |
| S-parameter port (`Pac`) | 11 |
| S-parameter analysis (`.SP`) | 8 |
| subcircuit (`Sub`) | 8 |
| coupled inductors (`K_SPICE`) | 2 |
| equation-defined device (`EDD`) | 2 |
| junction FET (`JFET`) | 2 |
| magnetic core (`CORE`) | 2 |
| relay (`Relais`) | 2 |
| MOS transistor area and perimeter | 1 |
| digital flip-flop | 1 |
| user-compiled Verilog-A model (`tunnel`) | 1 |
| winding (`WINDING`) | 1 |
