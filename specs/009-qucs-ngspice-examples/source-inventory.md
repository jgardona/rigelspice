# Source Inventory

The 109 Qucs-S ngspice schematics, classified on 2026-11-29 as described in
[research R1](research.md). Paths are relative to `examples/ngspice/` in `../qucs_s`. Classification
is by component type; the porting tasks confirm it.

## Candidates (47)

| Source | Analyses | Netlist run |
|--------|----------|-------------|
| `B-Sources/B-source_Tunnel_Diode.sch` | DC, SW | runs |
| `B-Sources/B-sources.sch` | TR | runs |
| `B-Sources/B-sources_updated.sch` | TR | runs |
| `Devices/BJT_TEMPER_swp.sch` | DC, SW | runs |
| `Devices/BJT_T_swp.sch` | DC, SW | runs |
| `Devices/BJT_dc.sch` | DC, SW | runs |
| `Devices/CV_curve.sch` | CUSTOMSIM | runs |
| `Devices/charac.sch` | DC, SW | runs |
| `Devices/diode.sch` | DC, SW | runs |
| `Devices/diode_dblswp_qucs.sch` | DC, SW | runs |
| `Devices/gyrator.sch` | AC, DC, TR | runs |
| `General Electronics/2N3904_follower.sch` | AC, DC, TR | runs |
| `General Electronics/Active Filters/active_bp.sch` | AC, DC | runs |
| `General Electronics/Active Filters/notch.sch` | AC, DC | runs |
| `General Electronics/Audio Amplifiers/audio_amp.sch` | AC, DC, TR | runs |
| `General Electronics/Audio Amplifiers/audio_amp_thd.sch` | FOURIER, TR | runs |
| `General Electronics/DAC_out.sch` | AC, DC | runs |
| `General Electronics/RC_filter_FFT.sch` | FFT, TR | runs |
| `General Electronics/Waveform Generation/Current_Source_Generator.sch` | TR | runs |
| `General Electronics/Waveform Generation/Triangle_Wave_Generator.sch` | TR | runs |
| `General Electronics/Waveform Generation/sawtooth-2.sch` | TR | fails: time step too small |
| `General Electronics/Waveform Generation/sawtooth-3.sch` | TR | runs |
| `General Electronics/chargepump.sch` | TR | runs |
| `General Electronics/schmitt.sch` | TR | runs |
| `NGspice features/nutmeg_script.sch` | CUSTOMSIM | runs |
| `NGspice features/par_sweep_test.sch` | AC, SW, TR | runs |
| `NGspice features/sensitivityACandDC.sch` | SENS, SENS_AC | runs |
| `Power Electronics/preregulator.sch` | DC, SW | runs |
| `RF/Amplifiers/Distortion simulations/Distortion.sch` | AC, DC, DISTO | fails: script reads plots that do not exist |
| `RF/Amplifiers/Q2N2222A/BJT-four.sch` | AC, DC, FOURIER, TR | runs |
| `RF/Amplifiers/Q2N2222A/BJT-noise.sch` | NOISE, SW | runs |
| `RF/Amplifiers/Q2N2222A/BJT-swp.sch` | AC, DC, SW, TR | runs |
| `RF/Amplifiers/Q2N2222A/BJT.sch` | AC, DC, TR | runs |
| `RF/Amplifiers/Signetics_NE520.sch` | AC, DC | runs |
| `RF/Amplifiers/selective_amp.sch` | AC, DC | runs |
| `RF/Frequency Multipliers/X2_100_Bipolar.sch` | DC, FFT, TR | runs |
| `RF/Miscellaneous/Group Delay Simulations/groupdelay_ac.sch` | AC, DC | runs |
| `RF/Miscellaneous/RCL_resonance.sch` | AC, TR | runs |
| `RF/Mixers/single_balanced_CMOS_FFT.sch` | FFT | runs |
| `RF/Mixers/single_balanced_CMOS_TRAN.sch` | TR | runs |
| `RF/Oscillators/BJT_Phase_Shift_Osc.sch` | FFT, TR | runs |
| `RF/Oscillators/XTAL_colpitts.sch` | TR | runs |
| `RF/Oscillators/colpitts_base.sch` | TR | runs |
| `RF/Oscillators/lc_osc.sch` | FFT, TR | runs |
| `RF/Oscillators/rf_osci.sch` | FFT, TR | runs |
| `RF/Power Detector/VoltageDoubler.sch` | TR | runs |
| `RF/Power Detector/multiplier.sch` | TR | runs |

## Missing a part (50)

| Source | Reason for the index |
|--------|----------------------|
| `Devices/BSIM4/BSIM4_Ring_Osc.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/BSIM4/BSIM4_x1_TRAN.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/EDD-Q-test.sch` | Missing part: equation-defined device (`EDD`) |
| `Devices/FET noise/fet_noise.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`), subcircuit (`Sub`) |
| `Devices/MESFETs/NE3509_sub_Id_Vg.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/MESFETs/Statz_sub_Id_Vg.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/MESFETs/testACMESFETCL1.sch` | Missing part: library component (`Lib`) |
| `Devices/MESFETs/testDCIdsVgs.sch` | Missing part: library component (`Lib`) |
| `Devices/MESFETs/testDCMESFETCL1.sch` | Missing part: library component (`Lib`) |
| `Devices/Tunnel_Diode_EDD.sch` | Missing part: equation-defined device (`EDD`) |
| `Devices/XTAL/quarz_test.sch` | Missing part: subcircuit (`Sub`) |
| `Devices/fhr01fh.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `Digital/flip_flops_truth_tables.sch` | Missing part: digital flip-flop (`DFF`), digital flip-flop (`dff_SR`), digital flip-flop (`jkff_SR`), digital flip-flop (`tff_SR`) |
| `General Electronics/555timer_osc.sch` | Missing part: library component (`Lib`) |
| `General Electronics/Test_tran_coup.sch` | Missing part: library component (`Lib`) |
| `General Electronics/Waveform Generation/Sawtooth-discreet.sch` | Missing part: library component (`Lib`) |
| `General Electronics/gain_phase_AC.sch` | Missing part: subcircuit (`Sub`) |
| `General Electronics/opamp_gyrator.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `MagneticCores/core_test.sch` | Missing part: magnetic core (`CORE`), winding (`WINDING`) |
| `MagneticCores/core_test_BH.sch` | Missing part: magnetic core (`CORE`) |
| `OpenVAF/Tunnel_Ngspice_prj/tunn.sch` | Missing part: user-compiled Verilog-A model (`tunnel`) |
| `Power Electronics/Full_Wave_Bridge_Rectifier_PS.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/Full_wave.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/IRFZ44_switch.sch` | Missing part: library component (`Lib`) |
| `Power Electronics/LM317_test.sch` | Missing part: library component (`Lib`) |
| `RF/Amplifiers/Distortion simulations/Amp_Two_Tone.sch` | Missing part: library component (`Lib`), S-parameter port (`Pac`) |
| `RF/Amplifiers/JFET_Cascode.sch` | Missing part: junction FET (`JFET`) |
| `RF/Amplifiers/Tube Amplifiers/JCM-800.sch` | Missing part: library component (`Lib`) |
| `RF/Amplifiers/Tube Amplifiers/Tube_amp6V6.sch` | Missing part: library component (`Lib`) |
| `RF/Amplifiers/s_param_wideband_amp.sch` | Missing part: S-parameter analysis (`.SP`), coupled inductors (`K_SPICE`), S-parameter port (`Pac`) |
| `RF/Amplifiers/s_param_wideband_amp_noise.sch` | Missing part: S-parameter analysis (`.SP`), coupled inductors (`K_SPICE`), S-parameter port (`Pac`) |
| `RF/Frequency Multipliers/X5_500.sch` | Missing part: S-parameter port (`Pac`) |
| `RF/Miscellaneous/Comb_Gen.sch` | Missing part: library component (`Lib`) |
| `RF/Miscellaneous/Group Delay Simulations/groupdelay_sp.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/LCR-1.sch` | Missing part: relay (`Relais`) |
| `RF/Miscellaneous/Relay.sch` | Missing part: relay (`Relais`) |
| `RF/Miscellaneous/SmithChartTest.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/giacoletto.sch` | Missing part: S-parameter analysis (`.SP`), S-parameter port (`Pac`) |
| `RF/Miscellaneous/stab.sch` | Missing part: S-parameter port (`Pac`) |
| `RF/Mixers/DBM_Mixer.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/Mixer_FFT.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/active_mixer.sch` | Missing part: library component (`Lib`) |
| `RF/Mixers/gilbert.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/NE555_disc_Oscillator.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/classic_osci_2.sch` | Missing part: library component (`Lib`) |
| `RF/Oscillators/colpitts.sch` | Missing part: junction FET (`JFET`) |
| `RF/Oscillators/sym_osci.sch` | Missing part: library component (`Lib`) |
| `RF/RFLumpComp/Test_RATF_EquivCircD.sch` | Missing part: library component (`Lib`) |
| `RF/RFLumpComp/Test_chip_res_basic.sch` | Missing part: library component (`Lib`) |
| `XSPICE_CM/testRFind.sch` | Missing part: subcircuit (`Sub`) |

## No simulation of its own (12)

| Source | Reason for the index |
|--------|----------------------|
| `Devices/BSIM4/BSIM4_inv.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/FET noise/fet.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/MESFETs/NE3509_sub.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/MESFETs/Statz_sub.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/XTAL/XTAL.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/XTAL/quarz.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Devices/single_phase_transformer.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `General Electronics/singleOPV.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/example_sub_subcircuit.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/example_subcircuit.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/schematic_symbols.sch` | No simulation: defines a part or symbol, or has no active analysis |
| `Miscellaneous/time_resistor.sch` | No simulation: defines a part or symbol, or has no active analysis |
