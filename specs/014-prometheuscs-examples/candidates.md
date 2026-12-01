# Candidate Circuits

Result of the feasibility run of [research R1](research.md) on 2026-12-01: ngspice-47 netlists
generated from every prometheuscs circuit and compared with prometheuscs. A circuit is only
delivered after its RigelSpice drawing passes the checks of the [contract](contracts/examples.md).

| Group | Circuits |
|-------|---------:|
| Verified: simulates and agrees within 5% | 185 |
| Needs work: converts, but fails or differs | 22 |
| Not tried: allowed by the substitution rules, not yet converted | 27 |
| Left out: needs a part that is not allowed | 140 |
| **Total** | **374** |

## Verified

| Menu topic | Circuit | Title | Replaced parts |
|---|---|---|---|
| 2-D Scope | `lissa.txt` | Lissajous Figures | - |
| A/C Circuits | `capac.txt` | Capacitor | - |
| A/C Circuits | `capmultcaps.txt` | Caps of Various Capacitances | - |
| A/C Circuits | `capmultfreq.txt` | Caps w/ Various Frequencies | - |
| A/C Circuits | `impedance.txt` | Impedances of Same Magnitude | - |
| A/C Circuits | `indmultfreq.txt` | Inductors w/ Various Frequencies | - |
| A/C Circuits | `indmultind.txt` | Inductors of Various Inductances | - |
| A/C Circuits | `inductac.txt` | Inductor | - |
| A/C Circuits | `res-par.txt` | Parallel Resonance | - |
| A/C Circuits | `res-series.txt` | Series Resonance | - |
| Active Filters | `allpass1.txt` | Allpass | op amp, sweep |
| Active Filters | `allpass2.txt` | Allpass w/ Square | op amp |
| Active Filters | `filt-vcvs-hipass.txt` | VCVS High-Pass Filter | op amp, sweep |
| Active Filters | `filt-vcvs-lopass.txt` | VCVS Low-Pass Filter | op amp, sweep |
| Analog/Digital | `dac.txt` | Binary-Weighted DAC | logic input, op amp |
| Analog/Digital | `swtreedac.txt` | Switch-Tree DAC | analog switch2, logic input |
| Basics | `cap.txt` | Capacitor | switch2 |
| Basics | `induct.txt` | Inductor | switch2 |
| Basics | `lrc.txt` | LRC Circuit | switch |
| Basics | `norton.txt` | Norton's Theorem | - |
| Basics | `ohms.txt` | Ohm's Law | - |
| Basics | `pot.txt` | Potentiometer | pot |
| Basics | `potdivide.txt` | Potentiometer Divider | pot |
| Basics | `resistors.txt` | Resistors | switch |
| Basics | `thevenin.txt` | Thevenin's Theorem | - |
| Basics | `voltdivide.txt` | Voltage Divider | - |
| Diodes | `dcrestoration.txt` | DC Restoration | - |
| Diodes | `diodeclip.txt` | Waveform Clipper | - |
| Diodes | `diodecurve.txt` | Diode I/V Curve | - |
| Diodes | `diodelimit.txt` | Diode Limiter | - |
| Diodes | `diodevar.txt` | Diode | - |
| Diodes | `fullrect.txt` | Full-Wave Rectifier | - |
| Diodes | `fullrectf.txt` | Full-Wave Rectifier w/ Filter | - |
| Diodes | `inductkick-block.txt` | Blocking Inductive Kickback | switch |
| Diodes | `rectify.txt` | Half-Wave Rectifier | - |
| Diodes | `sinediode.txt` | Triangle-to-Sine Converter | - |
| Diodes | `spikegen.txt` | Spike Generator | - |
| Diodes | `voltdouble.txt` | Voltage Doubler | - |
| Diodes | `voltdouble2.txt` | Voltage Doubler 2 | - |
| Diodes | `voltquad.txt` | Voltage Quadrupler | - |
| Diodes | `volttriple.txt` | Voltage Tripler | - |
| Diodes | `zeneriv.txt` | I/V Curve | - |
| Diodes | `zenerref.txt` | Voltage Reference | - |
| Diodes | `zenerreffollow.txt` | Voltage Reference w/ Follower | - |
| Logic Families | `3-cgand.txt` | CGAND | logic input |
| Logic Families | `3-cgor.txt` | CGOR | logic input |
| Logic Families | `3-f211.txt` | F211 | logic input |
| Logic Families | `3-f220.txt` | F220 | logic input |
| Logic Families | `3-f221.txt` | F221 | logic input |
| Logic Families | `3-invert.txt` | Complement (F210) | logic input |
| Logic Families | `cmosff.txt` | CMOS Flip-Flop | logic input |
| Logic Families | `cmosnand.txt` | CMOS NAND | logic input |
| Logic Families | `cmosnor.txt` | CMOS NOR | logic input |
| Logic Families | `dtlinverter.txt` | DTL Inverter | logic input |
| Logic Families | `dtlnand.txt` | DTL NAND | logic input |
| Logic Families | `dtlnor.txt` | DTL NOR | logic input |
| Logic Families | `fanout.txt` | Fan-Out | logic input |
| Logic Families | `nmosinverter.txt` | NMOS Inverter | logic input |
| Logic Families | `nmosinverter2.txt` | Inverter with only MOSFETs | logic input |
| Logic Families | `nmosinverter3.txt` | Depletion-load NMOS Inverter | logic input |
| Logic Families | `nmosnand.txt` | NMOS NAND | logic input |
| Logic Families | `ttlinverter.txt` | TTL Inverter | logic input |
| Logic Families | `ttlnand.txt` | TTL NAND | logic input |
| Logic Families | `ttlnor.txt` | TTL NOR | logic input |
| MOSFETs | `cmosinverter.txt` | CMOS Inverter | logic input |
| MOSFETs | `cmosinverterslow.txt` | CMOS Inverter (slow transition) | logic input |
| MOSFETs | `delayrc.txt` | Delayed Buffer | logic input |
| MOSFETs | `invertamp.txt` | Inverter Amplifier | - |
| MOSFETs | `leadingedge.txt` | Leading-Edge Detector | - |
| MOSFETs | `moscurrentramp.txt` | Current Ramp | switch |
| MOSFETs | `moscurrentsrc.txt` | Current Source | switch |
| MOSFETs | `mosfetamp.txt` | Common-Source Amplifier | - |
| MOSFETs | `mosfollower.txt` | Source Follower | - |
| MOSFETs | `mosmirror.txt` | Current Mirror | switch |
| MOSFETs | `mosswitch.txt` | Switch | switch |
| MOSFETs | `nmosfet.txt` | n-MOSFET | - |
| MOSFETs | `pmosfet.txt` | p-MOSFET | - |
| Misc Devices | `jfetamp.txt` | Common-Source Amplifier | njfet |
| Misc Devices | `jfetcurrentsrc.txt` | JFET Current Source | njfet, switch |
| Misc Devices | `jfetfollower.txt` | JFET Follower | njfet |
| Misc Devices | `jfetfollower-nooff.txt` | JFET Follower w/zero offset | njfet |
| Misc Devices | `lambda-diode.txt` | Lambda Diode | njfet, pjfet |
| Misc Devices | `lambda-diode-osc.txt` | Lambda Diode Oscillator | njfet, pjfet |
| Misc Devices | `tdiode.txt` | I/V Curve | tunnel diode |
| Misc Devices | `tdosc.txt` | LC Oscillator | tunnel diode |
| Misc Devices | `tdrelax.txt` | Relaxation Oscillator | tunnel diode |
| Misc Devices | `volume.txt` | Volume Control | njfet |
| Not in menu | `analogrecip.txt` | analogrecip | op amp, pjfet |
| Op-Amps | `amp-dfdx.txt` | Differentiator (inverting) | op amp |
| Op-Amps | `amp-diff.txt` | Differential Amplifier | op amp |
| Op-Amps | `amp-follower.txt` | Follower | op amp |
| Op-Amps | `amp-fullrect.txt` | Full-Wave Rectifier | op amp |
| Op-Amps | `amp-integ.txt` | Integrator | op amp |
| Op-Amps | `amp-invert.txt` | Inverting Amplifier | op amp |
| Op-Amps | `amp-noninvert.txt` | Noninverting Amplifier | op amp |
| Op-Amps | `amp-rect.txt` | Half-Wave Rectifier (inverting) | op amp |
| Op-Amps | `amp-schmitt.txt` | Schmitt Trigger | op amp |
| Op-Amps | `amp-sum.txt` | Summing Amplifier | op amp |
| Op-Amps | `capmult.txt` | Capacitance Multiplier | op amp |
| Op-Amps | `chaos1.txt` | Chaos 1 | op amp |
| Op-Amps | `chaos2.txt` | Chaos 2 | op amp |
| Op-Amps | `chua.txt` | Chua | op amp, pot |
| Op-Amps | `classd.txt` | Class-D Amplifier | op amp |
| Op-Amps | `gyrator.txt` | Gyrator | op amp |
| Op-Amps | `howland.txt` | Howland Current Source | op amp, switch |
| Op-Amps | `itov.txt` | I-to-V Converter | op amp |
| Op-Amps | `jerk.txt` | Jerk | op amp |
| Op-Amps | `nic-r.txt` | Negative Impedance Converter | op amp |
| Op-Amps | `opamp.txt` | Op-Amp | op amp |
| Op-Amps | `opampfeedback.txt` | Op-Amp Feedback | op amp |
| Op-Amps | `opint.txt` | 741 Internals | - |
| Op-Amps | `opint-current.txt` | 741 Current Limits | - |
| Op-Amps | `opint-invert-amp.txt` | 741 (inverting amplifier) | - |
| Op-Amps | `opint-slew.txt` | 741 Slew Rate | - |
| Op-Amps | `phaseshiftosc.txt` | Phase-Shift Oscillator | op amp |
| Op-Amps | `relaxosc.txt` | Relaxation Oscillator | op amp |
| Op-Amps | `rossler.txt` | Rossler | op amp |
| Op-Amps | `sine.txt` | Sine Wave Generator | op amp |
| Op-Amps | `triangle.txt` | Triangle Wave Generator | op amp |
| Op-Amps | `vilnius.txt` | Vilnius | op amp, pot |
| Other Passive Circuits | `3phasewye.txt` | 3-Phase Wye-Wye Balanced Load | switch |
| Other Passive Circuits | `3way.txt` | 3-Way Light Switches | switch2 |
| Other Passive Circuits | `4way.txt` | 3- and 4-Way Light Switches | switch2 |
| Other Passive Circuits | `cappar.txt` | Caps in Parallel | switch2 |
| Other Passive Circuits | `capseries.txt` | Caps in Series | switch2 |
| Other Passive Circuits | `coupled1.txt` | LC Modes (2) | - |
| Other Passive Circuits | `coupled2.txt` | Weak Coupling | - |
| Other Passive Circuits | `coupled3.txt` | LC Modes (3) | - |
| Other Passive Circuits | `cube.txt` | Resistor Cube | - |
| Other Passive Circuits | `currentsrcelm.txt` | Current Source | switch |
| Other Passive Circuits | `diff.txt` | Differentiator | - |
| Other Passive Circuits | `grid.txt` | Resistor Grid | - |
| Other Passive Circuits | `grid2.txt` | Resistor Grid 2 | - |
| Other Passive Circuits | `indpar.txt` | Inductors in Parallel | switch2 |
| Other Passive Circuits | `indseries.txt` | Inductors in Series | switch2 |
| Other Passive Circuits | `inductkick.txt` | Inductive Kickback | switch |
| Other Passive Circuits | `inductkick-snub.txt` | Blocking Inductive Kickback | switch |
| Other Passive Circuits | `ladder.txt` | LC Ladder | - |
| Other Passive Circuits | `longdist.txt` | Long-Distance Power Transmission | transformer |
| Other Passive Circuits | `lrc-critical.txt` | Critically Damped LRC | switch |
| Other Passive Circuits | `phaseseq.txt` | Phase-Sequence Network | - |
| Other Passive Circuits | `powerfactor1.txt` | Power Factor | - |
| Other Passive Circuits | `powerfactor2.txt` | Power Factor Correction | - |
| Other Passive Circuits | `transformer.txt` | Transformer | transformer |
| Other Passive Circuits | `transformerdc.txt` | Transformer w/ DC | transformer |
| Other Passive Circuits | `transformerdown.txt` | Step-Down Transformer | transformer |
| Other Passive Circuits | `transformerup.txt` | Step-Up Transformer | transformer |
| Other Passive Circuits | `wheatstone.txt` | Wheatstone Bridge | ammeter |
| Passive Filters | `bandpass.txt` | Band-pass Filter | sweep |
| Passive Filters | `besselbutter.txt` | Bessel vs Butterworth | - |
| Passive Filters | `butter10hi.txt` | Butterworth High-Pass (10 pole) | sweep |
| Passive Filters | `butter10lo.txt` | Butterworth Low-Pass (10 pole) | sweep |
| Passive Filters | `butterbandstop.txt` | Butterworth Band-Stop | sweep |
| Passive Filters | `filt-hipass.txt` | High-Pass Filter (RC) | sweep |
| Passive Filters | `filt-hipass-l.txt` | High-Pass Filter (RL) | sweep |
| Passive Filters | `filt-lopass.txt` | Low-Pass Filter (RC) | sweep |
| Passive Filters | `filt-lopass-l.txt` | Low-Pass Filter (RL) | sweep |
| Passive Filters | `notch.txt` | Notch Filter | sweep |
| Passive Filters | `ringing.txt` | Band-pass with Ringing | - |
| Passive Filters | `twint.txt` | Twin-T Filter | sweep |
| Power Converters | `conv-boost.txt` | Boost Converter | - |
| Power Converters | `conv-buckboost.txt` | Buck-Boost Converter | - |
| Power Converters | `conv-cuk.txt` | Ćuk Converter | - |
| Power Converters | `conv-sepic.txt` | SEPIC Converter | - |
| Transistors | `ceamp.txt` | Common-Emitter Amplifier | - |
| Transistors | `colpitts.txt` | Colpitts Oscillator | - |
| Transistors | `currentsrc.txt` | Current Source | switch |
| Transistors | `currentsrcramp.txt` | Current Source Ramp | switch |
| Transistors | `darlington.txt` | Darlington Pair | switch |
| Transistors | `eclosc.txt` | Emitter-Coupled LC Oscillator | - |
| Transistors | `follower.txt` | Emitter Follower | - |
| Transistors | `gilbertcell.txt` | Gilbert Cell Multiplier | op amp |
| Transistors | `hartley.txt` | Hartley Oscillator | - |
| Transistors | `mirror.txt` | Current Mirror | switch |
| Transistors | `npn.txt` | NPN Transistor | - |
| Transistors | `phasesplit.txt` | Unity-Gain Phase Splitter | - |
| Transistors | `pnp.txt` | PNP Transistor | - |
| Transistors | `pushpull.txt` | Improved | - |
| Transistors | `pushpullxover.txt` | Simple, with distortion | - |
| Transistors | `rmsconverter.txt` | True RMS Converter | op amp, pot |
| Transistors | `trans-diffamp.txt` | Differential Input | - |
| Transistors | `trans-diffamp-common.txt` | Common-Mode Input | - |
| Transistors | `trans-diffamp-cursrc.txt` | Common-Mode w/Current Source | - |
| Transistors | `transrectifier.txt` | Full-Wave Rectifier | - |
| Transistors | `transswitch.txt` | Switch | switch |

## Needs work

| Menu topic | Circuit | Title | Observation |
|---|---|---|---|
| Analog/Digital | `r2rladder.txt` | R-2R Ladder DAC | results differ by more than 5% (ResistorElm) |
| Logic Families | `eclnor.txt` | ECL NOR/OR | results differ by more than 5% (ResistorElm) |
| Logic Families | `rtlinverter.txt` | RTL Inverter | results differ by more than 5% (ResistorElm) |
| Logic Families | `rtlnand.txt` | RTL NAND | results differ by more than 5% (ResistorElm) |
| Logic Families | `rtlnor.txt` | RTL NOR | results differ by more than 5% (ResistorElm) |
| Misc Devices | `cc2imp.txt` | CCII+ Implementation | results differ by more than 5% (ResistorElm) |
| Misc Devices | `cc2impn.txt` | CCII- Implementation | results differ by more than 5% (ResistorElm) |
| Not in menu | `blank.txt` | blank | no reference within 5 s of wall time |
| Op-Amps | `logconvert.txt` | Log Amplifier | results differ by more than 5% (ResistorElm) |
| Op-Amps | `opamp-regulator.txt` | Voltage Regulator | results differ by more than 5% (ResistorElm) |
| Op-Amps | `peak-detect.txt` | Peak Detector | ngspice: Timestep too small |
| Op-Amps | `sawtooth.txt` | Sawtooth Wave Generator | results differ by more than 5% (CapacitorElm) |
| Op-Amps | `trianglevco.txt` | Triangle VCO | ngspice: Timestep too small |
| Op-Amps | `vco.txt` | Voltage-Controlled Oscillator | ngspice: Timestep too small |
| Passive Filters | `crossover.txt` | Crossover | results differ by more than 5% (ResistorElm) |
| Power Converters | `conv-buck.txt` | Buck Converter | results differ by more than 5% (DiodeElm) |
| Transistors | `crystalosc2.txt` | Crystal Oscillator | results differ by more than 5% (ResistorElm) |
| Transistors | `joule-thief.txt` | Joule Thief | results differ by more than 5% (DiodeElm) |
| Transistors | `multivib-a.txt` | Astable Multivib | results differ by more than 5% (ResistorElm) |
| Transistors | `multivib-bi.txt` | Bistable Multivib (Flip-Flop) | results differ by more than 5% (ResistorElm) |
| Transistors | `multivib-mono.txt` | Monostable Multivib (One-Shot) | results differ by more than 5% (ResistorElm) |
| Transistors | `schmitt.txt` | Schmitt Trigger | results differ by more than 5% (ResistorElm) |

## Not tried

| Menu topic | Circuit | Title | What is missing from the converter |
|---|---|---|---|
| Controlled Sources | `cs-currentadder.txt` | CCS Current Adder | controlled current |
| Controlled Sources | `cs-diff.txt` | CVS Differentiator | controlled voltage |
| Controlled Sources | `cs-fullrectifier.txt` | CVS Full Rectifier | controlled voltage |
| Controlled Sources | `cs-integrator.txt` | CVS Integrator | vcvs |
| Controlled Sources | `cs-multiplier.txt` | VCVS Multiplier | vcvs |
| Controlled Sources | `cs-opamp.txt` | CVS Op-Amp | controlled voltage |
| Controlled Sources | `cs-opamprail.txt` | VCVS Op-Amp With Rails | vcvs |
| Controlled Sources | `cs-ramp.txt` | CVS Voltage Ramp | controlled voltage |
| Controlled Sources | `cs-resistor.txt` | CCS Resistor | controlled current |
| Controlled Sources | `cs-varicap.txt` | CCS Variable Capacitor | source option |
| Controlled Sources | `cs-varinduct.txt` | CCS Variable Inductor | controlled voltage |
| Controlled Sources | `cs-varyresistor.txt` | CCS Varying Resistor | controlled current |
| Diodes | `amdetect.txt` | AM Detector | antenna |
| Diodes | `ringmod.txt` | Ring Modulator | tapped transformer |
| MOSFETs | `cmosinvertercap.txt` | CMOS Inverter (w/capacitance) | source option |
| Misc Devices | `cc2.txt` | CCII+ | cc2 |
| Misc Devices | `cc2n.txt` | CCII- | cc2 |
| Misc Devices | `ccdiff.txt` | Current Differentiator | cc2 |
| Misc Devices | `cciamp.txt` | Current Amplifier | cc2 |
| Misc Devices | `ccinductor.txt` | Inductor Simulator | cc2 |
| Misc Devices | `ccint.txt` | Current Integrator | cc2 |
| Misc Devices | `ccitov.txt` | Current-Controlled Voltage Source | cc2 |
| Misc Devices | `ccvccs.txt` | VCCS | cc2 |
| Misc Devices | `gyratorelm.txt` | Gyrator | gyrator |
| Misc Devices | `varactor.txt` | Varactor | varactor |
| Misc Devices | `varactorvco.txt` | VCO | varactor |
| Transistors | `early.txt` | Early Effect | custom transistor model |

## Left out

Parts that keep the most circuits out: inverter (26), and gate (17), nand gate (14), dflip flop (14), xor gate (11), timer (10), trans line (10), relay (9), custom composite (8), decimal display (8).

| Menu topic | Circuit | Title | Reason |
|---|---|---|---|
| 2-D Scope | `plot2d-checker.txt` | Checkerboard | Missing part: adc, and gate, nand gate, xor gate |
| 2-D Scope | `plot2d-color.txt` | Color Checkerboard | Missing part: adc, inverter, nand gate, xor gate |
| 2-D Scope | `plot2d-smile.txt` | Smiley | Missing part: adc, nand gate, rom |
| 555 Timer Chip | `555dutycycle.txt` | Adjustable Duty Cycle Oscillator | Missing part: timer |
| 555 Timer Chip | `555int.txt` | Internals | Missing part: inverter, nor gate |
| 555 Timer Chip | `555lowduty.txt` | Low-duty-cycle Oscillator | Missing part: timer |
| 555 Timer Chip | `555missing.txt` | Missing Pulse Detector | Missing part: or gate, timer |
| 555 Timer Chip | `555monostable.txt` | Monostable Multivibrator | Missing part: timer |
| 555 Timer Chip | `555pulsemod.txt` | Pulse Width Modulator | Missing part: timer |
| 555 Timer Chip | `555saw.txt` | Sawtooth Oscillator | Missing part: timer |
| 555 Timer Chip | `555schmitt.txt` | Schmitt Trigger (inverting) | Missing part: timer |
| 555 Timer Chip | `555sequencer.txt` | Pulse Sequencer | Missing part: timer |
| 555 Timer Chip | `555square.txt` | Square Wave Generator | Missing part: timer |
| Active Filters | `actbutterband.txt` | Butterworth Band-Pass | Missing part: noise source |
| Active Filters | `actbutterhi.txt` | Butterworth High-Pass | Missing part: noise source |
| Active Filters | `actbutterlo.txt` | Butterworth Low-Pass | Missing part: noise source |
| Active Filters | `switchedcap.txt` | Switched-Capacitor Filter | Missing part: inverter |
| Analog/Digital | `deltasigma.txt` | Delta-Sigma ADC | Missing part: counter, dflip flop, latch, nor gate |
| Analog/Digital | `digsine.txt` | Digital Sine Wave | Missing part: dflip flop |
| Analog/Digital | `flashadc.txt` | Flash ADC | Missing part: decimal display, xor gate |
| Analog/Digital | `hfadc.txt` | Half-Flash (Subranging) ADC | Missing part: adc, dac, decimal display |
| Analog/Digital | `qam-256.txt` | QAM-256 Modulator/Demodulator | Missing part: adc, counter, dac, latch, schmitt, tflip flop |
| Combinational Logic | `7segdecoder.txt` | 7-Segment LED Decoder | Missing part: and gate, inverter, nand gate, seven seg |
| Combinational Logic | `alu74181.txt` | 74181 ALU | Missing part: and gate, bus splitter, instruction display, inverter, nand gate, nor gate, xor gate |
| Combinational Logic | `brentkung.txt` | Brent-Kung Adder | Missing part: and gate, custom composite, decimal display, or gate, xor gate |
| Combinational Logic | `decoder.txt` | 1-of-4 Decoder | Missing part: and gate, inverter |
| Combinational Logic | `digcompare.txt` | 2-Bit Comparator | Missing part: inverter, nand gate, nor gate, or gate, xor gate |
| Combinational Logic | `fulladd.txt` | Full Adder | Missing part: and gate, or gate, xor gate |
| Combinational Logic | `halfadd.txt` | Half Adder | Missing part: and gate, xor gate |
| Combinational Logic | `majority.txt` | Majority Logic | Missing part: nand gate |
| Combinational Logic | `mux3state.txt` | 2-to-1 Mux | Missing part: and gate, inverter, nand gate |
| Combinational Logic | `priencoder.txt` | Priority Encoder | Missing part: and gate, inverter, or gate |
| Combinational Logic | `xor.txt` | Exclusive OR | Missing part: nand gate |
| Logic Families | `cmosmsff.txt` | CMOS Master-Slave Flip-Flop | Missing part: inverter |
| Logic Families | `cmosxor.txt` | CMOS XOR | Missing part: inverter |
| MOSFETs | `cmostransgate.txt` | CMOS Transmission Gate | Missing part: inverter |
| MOSFETs | `crystalosc.txt` | CMOS Crystal Oscillator | Missing part: inverter |
| MOSFETs | `inv-osc.txt` | Inverter Oscillator | Missing part: inverter |
| MOSFETs | `mux.txt` | CMOS Multiplexer | Missing part: inverter |
| MOSFETs | `samplenhold.txt` | Sample-and-Hold | Missing part: inverter |
| MOSFETs | `switchfilter.txt` | Switchable Filter | Missing part: inverter |
| MOSFETs | `voltinvert.txt` | Voltage Inverter | Missing part: inverter |
| Misc Devices | `3motor.txt` | 3-Phase Motor | Missing part: three phase motor |
| Misc Devices | `latchingrelay.txt` | Latching Relay | Missing part: relay coil, relay contact |
| Misc Devices | `ledarray.txt` | LED Array | Missing part: counter, custom logic, de multiplexer, ledarray |
| Misc Devices | `lightbulb.txt` | Light Bulb | Missing part: lamp |
| Misc Devices | `mr.txt` | Memristor | Missing part: memristor |
| Misc Devices | `mr-crossbar.txt` | Crossbar Memory | Missing part: memristor |
| Misc Devices | `mr-sine.txt` | Sine Wave | Missing part: memristor |
| Misc Devices | `mr-sine2.txt` | Hard-Switching 1 | Missing part: memristor |
| Misc Devices | `mr-sine3.txt` | Hard-Switching 2 | Missing part: memristor |
| Misc Devices | `mr-square.txt` | Square Wave | Missing part: memristor |
| Misc Devices | `mr-triangle.txt` | Triangle Wave | Missing part: memristor |
| Misc Devices | `neon-relaxosc.txt` | Neon Relaxation Oscillator | Missing part: neon lamp (left out at the maintainer's request) |
| Misc Devices | `norton-invert.txt` | Norton Inverting Amplifier | Missing part: norton amp |
| Misc Devices | `norton-noninvert.txt` | Norton Noninverting Amplifier | Missing part: norton amp |
| Misc Devices | `norton-saw.txt` | Norton Sawtooth Oscillator | Missing part: norton amp |
| Misc Devices | `ota-gain.txt` | LM137000 Gain Oddity | Missing part: ota |
| Misc Devices | `ota-ringmod.txt` | OTA Ring Modulator | Missing part: ota |
| Misc Devices | `ota-vca.txt` | OTA Voltage Controlled Amplifier (VCA) | Missing part: ota |
| Misc Devices | `ota-vcf-single.txt` | OTA Single Stage VCF (low pass) | Missing part: ota |
| Misc Devices | `scr.txt` | SCR | Missing part: scr |
| Misc Devices | `scractrig.txt` | AC Trigger | Missing part: scr |
| Misc Devices | `spark-marx.txt` | Marx Generator | Missing part: spark gap |
| Misc Devices | `spark-sawtooth.txt` | Sawtooth Generator | Missing part: spark gap |
| Misc Devices | `tesla.txt` | Tesla Coil | Missing part: spark gap |
| Misc Devices | `triacdimmer.txt` | DIAC/TRIAC Dimmer | Missing part: diac, lamp, triac |
| Misc Devices | `triode.txt` | Triode | Missing part: triode |
| Misc Devices | `triodeamp.txt` | Amplifier | Missing part: triode |
| Misc Devices | `ujtosc.txt` | Unijunction Oscillator | Missing part: unijunction |
| Misc Devices | `wienbridge.txt` | Wien Bridge Oscillator | Missing part: lamp |
| Not in menu | `avr8js-analog.txt` | avr8js-analog | Missing part: ext voltage |
| Not in menu | `avr8js-logic.txt` | avr8js-logic | Missing part: ext voltage |
| Not in menu | `avr8js-strobe.txt` | avr8js-strobe | Missing part: ext voltage |
| Not in menu | `jsinterface.txt` | jsinterface | Missing part: ext voltage, jkflip flop |
| Not in menu | `motorprotect.txt` | motorprotect | Missing part: motor protection switch, relay contact |
| Not in menu | `relays.txt` | relays | Missing part: relay coil, relay contact |
| Op-Amps | `delta-pwm.txt` | Delta PWM Encoder | Missing part: inverting schmitt |
| Other Passive Circuits | `relay.txt` | Relay | Missing part: relay |
| Other Passive Circuits | `relayand.txt` | Relay AND | Missing part: relay |
| Other Passive Circuits | `relayctr.txt` | Relay Counter | Missing part: relay |
| Other Passive Circuits | `relayff.txt` | Relay Flip-Flop | Missing part: relay |
| Other Passive Circuits | `relaymux.txt` | Relay Mux | Missing part: relay |
| Other Passive Circuits | `relayor.txt` | Relay OR | Missing part: relay |
| Other Passive Circuits | `relayosc.txt` | Relay Oscillator | Missing part: relay |
| Other Passive Circuits | `relaytff.txt` | Relay Toggle Flip-Flop | Missing part: relay |
| Other Passive Circuits | `relayxor.txt` | Relay XOR | Missing part: relay |
| Other Passive Circuits | `satcore-comparison.txt` | Low vs High Drive (AC Saturation) | Missing part: saturable inductor |
| Other Passive Circuits | `satcore-inductor.txt` | Saturable vs Linear Inductor (DC) | Missing part: saturable inductor |
| Other Passive Circuits | `satcore-transformer.txt` | Transformer with Saturable Core | Missing part: saturable transformer |
| Passive Filters | `bandnoise.txt` | Band-pass w/ Noise | Missing part: noise source |
| Passive Filters | `butter10hiaud.txt` | Butterworth High-Pass w/ Noise | Missing part: noise source |
| Passive Filters | `butter10loaud.txt` | Butterworth Low-Pass w/ Noise | Missing part: noise source |
| Passive Filters | `comb.txt` | Comb Filter | Missing part: noise source |
| Phase-Locked Loops | `freqdouble.txt` | Frequency Doubler | Missing part: dflip flop, phase comp, vco |
| Phase-Locked Loops | `phasecomp.txt` | Phase Comparator (Type II) | Missing part: phase comp |
| Phase-Locked Loops | `phasecompint.txt` | Phase Comparator Internals | Missing part: and gate, dflip flop |
| Phase-Locked Loops | `pll.txt` | Type I PLL | Missing part: vco, xor gate |
| Phase-Locked Loops | `pll2.txt` | Type II PLL | Missing part: phase comp, vco |
| Phase-Locked Loops | `pll2a.txt` | Type II PLL (fast) | Missing part: phase comp, vco |
| Phase-Locked Loops | `xorphasedet.txt` | XOR Phase Detector | Missing part: xor gate |
| Sequential Logic | `clockedsrff.txt` | Clocked SR Flip-Flop | Missing part: nand gate |
| Sequential Logic | `counter.txt` | 4-Bit Ripple Counter | Missing part: decimal display, jkflip flop |
| Sequential Logic | `counter8.txt` | 8-Bit Ripple Counter | Missing part: decimal display, jkflip flop |
| Sequential Logic | `deccounter.txt` | Decimal Counter | Missing part: and gate, decimal display, jkflip flop |
| Sequential Logic | `divideby2.txt` | Divide-by-2 | Missing part: dflip flop |
| Sequential Logic | `divideby3.txt` | Divide-by-3 | Missing part: dflip flop, nor gate |
| Sequential Logic | `dram.txt` | Dynamic RAM | Missing part: and gate, inverter |
| Sequential Logic | `edgedff.txt` | Edge-Triggered D Flip-Flop | Missing part: nand gate |
| Sequential Logic | `graycode.txt` | Gray Code Counter | Missing part: counter, xor gate |
| Sequential Logic | `jkff.txt` | JK Flip-Flop | Missing part: inverter, nand gate |
| Sequential Logic | `johnsonctr.txt` | Johnson Counter | Missing part: and gate, dflip flop |
| Sequential Logic | `ledflasher.txt` | LED Flasher | Missing part: ring counter |
| Sequential Logic | `masterslaveff.txt` | Master-Slave Flip-Flop | Missing part: inverter, nand gate |
| Sequential Logic | `nandff.txt` | SR Flip-Flop | Missing part: nand gate |
| Sequential Logic | `piso-sr.txt` | Parallel-In Serial-Out | Missing part: dflip flop, inverter, multiplexer |
| Sequential Logic | `ringcascade.txt` | Cascading Ring Counters | Missing part: and gate, inverter, ring counter |
| Sequential Logic | `sipo-sr.txt` | Serial-In Parallel-Out | Missing part: dflip flop |
| Sequential Logic | `sram.txt` | Static RAM | Missing part: inverter |
| Sequential Logic | `synccounter.txt` | Synchronous Counter | Missing part: and gate, decimal display, jkflip flop |
| Sequential Logic | `td4.txt` | TD4 LED Strobe | Missing part: bus logic input, bus splitter, counter2, custom composite, dflip flop, full adder, instruction display, multiplexer, rom |
| Sequential Logic | `td4-add2.txt` | TD4 Add 2 | Missing part: bus logic input, bus splitter, counter2, custom composite, dflip flop, full adder, instruction display, multiplexer, rom |
| Sequential Logic | `td4-ctr.txt` | TD4 Counter | Missing part: bus logic input, bus splitter, counter2, custom composite, dflip flop, full adder, instruction display, multiplexer, rom |
| Sequential Logic | `td4-ctr-dn.txt` | TD4 Down Counter | Missing part: bus logic input, bus splitter, counter2, custom composite, dflip flop, full adder, instruction display, multiplexer, rom |
| Sequential Logic | `td4-ctr-up-dn.txt` | TD4 Up-Down Counter | Missing part: bus logic input, bus splitter, counter2, custom composite, dflip flop, full adder, instruction display, multiplexer, rom |
| Sequential Logic | `traffic.txt` | Traffic Light | Missing part: or gate, ring counter, timer |
| Sequential Logic | `unishiftreg.txt` | Universal | Missing part: and gate, inverter, jkflip flop, nor gate |
| Sequential Logic | `updownctr.txt` | Up/Down Counter | Missing part: and gate, decimal display, inverter, jkflip flop, or gate |
| Subcircuits | `adder4-sc.txt` | Full Adder (nested) | Missing part: custom composite, seven seg, seven seg decoder |
| Subcircuits | `fullrect-sc.txt` | Full Rectifier | Missing part: custom composite |
| Transmission Lines | `tl.txt` | Simple TL | Missing part: trans line |
| Transmission Lines | `tlfreq.txt` | Stub Frequency Response | Missing part: trans line |
| Transmission Lines | `tllight.txt` | Light Switch | Missing part: trans line |
| Transmission Lines | `tllopass.txt` | Low-Pass Filter | Missing part: trans line |
| Transmission Lines | `tlmatch1.txt` | Impedance Matching (L-Section) | Missing part: trans line |
| Transmission Lines | `tlmatch2.txt` | Impedance Matching (Shunt Stub) | Missing part: trans line |
| Transmission Lines | `tlmis1.txt` | Mismatched lines (Standing Wave) | Missing part: trans line |
| Transmission Lines | `tlmismatch.txt` | Mismatched lines (Pulse) | Missing part: trans line |
| Transmission Lines | `tlstand.txt` | Standing Wave | Missing part: trans line |
| Transmission Lines | `tlterm.txt` | Termination | Missing part: trans line |
