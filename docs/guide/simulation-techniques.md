# Simulation Techniques with RigelSpice and ngspice

> **Adapted work.** This guide is adapted from *Qspice - General Reference Guide* by Kelvin Leung
> (KSKelvin), <https://github.com/KSKelvin-Github/Qspice>, distributed under the GNU General Public
> License version 3. It is a **modified version**: on 2026-11-30 its simulation techniques were
> rewritten for RigelSpice and ngspice, with new text, netlists and pictures. No figure of the
> original is included. The changes were made for the RigelSpice project and are not endorsed by
> the original author.
>
> This guide and its example netlists are distributed under the **GNU General Public License
> version 3 only**, without any warranty. See [LICENSE](../../LICENSE) or
> <https://www.gnu.org/licenses/gpl-3.0.html>.

Checked with ngspice 47 and RigelSpice 0.4.1.

## Contents

1. [Maximum time step](#1-maximum-time-step)
2. [Sources for several analyses](#2-sources-for-several-analyses)
3. [Frequency and duty cycle](#3-frequency-and-duty-cycle)
4. [Probing currents](#4-probing-currents)
5. [Impedance and admittance](#5-impedance-and-admittance)
6. [Capacitance against DC bias](#6-capacitance-against-dc-bias)
7. [Laplace transfer functions](#7-laplace-transfer-functions)
8. [Closed loop and loop gain](#8-closed-loop-and-loop-gain)
9. [Comparator, time and logic diagrams](#9-comparator-time-and-logic-diagrams)
10. [Delays and sharp edges](#10-delays-and-sharp-edges)
11. [Phasors](#11-phasors)
12. [Parameter sweeps](#12-parameter-sweeps)
13. [Monte Carlo](#13-monte-carlo)
14. [Commands of other simulators](#14-commands-of-other-simulators)

## Using the examples

Each section shows its circuit and has a file in the [examples](examples/) folder.

- **In RigelSpice**: choose **File → Open**, pick the `.cir` file and press `F5`. The drawing is the
  one shown here, and the other lines are in a text block below it.
- **With ngspice alone**: the same file is a netlist; run `ngspice -b file.cir`.

A **box** in a drawing stands for an element that RigelSpice has no symbol for; its netlist line is
in the text block. A **dashed arrow** or a note says which nodes an expression reads. In the
examples of sections 7 to 10, RigelSpice warns that some terminals are not connected, because the
other connection is in the text block or in an expression. Choose **Run anyway**.

The simulation commands stand between `.control` and `.endc`. What this means for the results:

- The values that `print` and `meas` report are in the output log
  (**Simulation → Show Output Log**).
- A `meas` result also appears in the signal list. It is a single number, so do not plot it.
- A script copy of a voltage is listed as `v(name)`, and of a current as `i(name)`. For example,
  `let id_device = @m1[id]` appears as `i(id_device)`.
- Each analysis, and each plot that a script creates, is a result of its own. Choose it in the
  first list of the plot header, then open **Signals**.

## 1. Maximum time step

*Example: [01-max-time-step.cir](examples/01-max-time-step.cir)*

![Circuit: a 1 MHz sine source V1 across the resistor R1, at the node sig](images/circuit-01-max-time-step.png)

ngspice chooses its time steps itself. The fourth value of `tran` limits them.

```spice
  tran 200n 3u
  tran 200n 3u 0 2n
```

The first analysis of the 1 MHz sine has 59 points; the second, limited to 2 ns, has 1505.

![A sine drawn through few samples: straight segments and flattened peaks](images/step-coarse.png)

![The same sine with the step limited to 2 ns: a smooth curve](images/step-fine.png)

The syntax is `tran step stop [start [maximum step]]`. The option `maxstep`, known from other
simulators, had no effect in ngspice 47. A smaller step gives more accurate waveforms and takes longer.

## 2. Sources for several analyses

*Example: [02-source-ac-and-transient.cir](examples/02-source-ac-and-transient.cir)*

![Circuit: source V1, the series resistance Rser, inductor L1, resistor R1 and capacitor C1 to ground](images/circuit-02-source-ac-and-transient.png)

One source can carry a DC value, an AC magnitude and a transient waveform. Each analysis uses its
own part.

```spice
V1 in 0 DC 0 AC 1 0 SIN(0 1 1k 0 0 0)
```

These are the DC value, the AC magnitude and phase, and the sine: offset, amplitude, frequency,
delay, damping and phase. In RigelSpice they are the parameters of the source symbol.

```spice
  tran 10u 3m 0 1u
  ac dec 50 10 100k
  meas ac f3db when vdb(out)=-3.0103
```

The −3 dB frequency of the filter is 1591 Hz.

![The magnitude in decibels of a low-pass filter output against frequency](images/source-ac.png)

**Parasitic values.** ngspice 47 rejects `rser=` on an inductor. Add a series resistor instead:

```spice
Rser in l 0.2
L1 l lp 1u
```

## 3. Frequency and duty cycle

*Example: [03-frequency-and-duty-cycle.cir](examples/03-frequency-and-duty-cycle.cir)*

![Circuit: the pulse source V1 with its load R1, and the sine source V2 with its load R2](images/circuit-03-frequency-and-duty-cycle.png)

Set the frequency and the duty cycle in one place with `.param`, and let the sources calculate
their times from it. A value in braces is an expression.

```spice
.param fsw=100k duty=0.25 tedge=10n fsig=10k
V1 sq 0 DC 0 PULSE(0 1 0 {tedge} {tedge} {duty/fsw-tedge} {1/fsw})
V2 sig 0 DC 0.5 AC 0 0 SIN(0.5 0.3 {fsig} 0 0 0)
```

**Pulse.** The seven values are the low level, the high level, the delay, the rise time, the fall
time, the width and the period. In RigelSpice they are the parameters of the pulse source symbol.

| Wanted | Value to enter |
|---|---|
| period for the frequency `fsw` | `{1/fsw}` |
| width for the duty cycle `duty` | `{duty/fsw-tedge}` |

The width counts only the time at the high level. Subtracting one edge time makes the time above
half height equal to `duty/fsw`, because the rise and fall times are equal. Keep `duty` between
`tedge*fsw` and `1 - tedge*fsw`, so that the width and the low time stay positive.

**Sine.** The first three values are the offset, the amplitude and the frequency. A sine has no
duty cycle.

To use other values in RigelSpice, change the `.param` line in the text block and press `F5`. A
script can change them between two analyses with `alterparam`, followed by `reset`, which loads
the circuit again:

```spice
  tran 50n 200u 0 50n
  meas tran hightime trig v(sq) val=0.5 rise=2 targ v(sq) val=0.5 fall=2
  meas tran period trig v(sq) val=0.5 rise=2 targ v(sq) val=0.5 rise=3
  meas tran sineperiod trig v(sig) val=0.5 fall=1 targ v(sig) val=0.5 fall=2
  alterparam duty=0.7
  reset
  tran 50n 200u 0 50n
  meas tran hightime70 trig v(sq) val=0.5 rise=2 targ v(sq) val=0.5 fall=2
```

The pulse period is 10 µs and the sine period 100 µs. The high time is 2.5 µs with a duty cycle of
0.25, and 7 µs with 0.7. The plot header lists two results named
**Transient Analysis**: the first has the duty cycle of 0.25, the second 0.7.

![A 100 kHz pulse that is high for a quarter of each period, and a 10 kHz sine](images/duty-25.png)

![The same pulse after the change: it is high for 70 percent of each period](images/duty-70.png)

## 4. Probing currents

*Example: [04-current-probing.cir](examples/04-current-probing.cir)*

![Circuit: a MOSFET M1 with the 0 V source Vd in its drain, and the current source I1 with its load RL](images/circuit-04-current-probing.png)

ngspice records the current of every voltage source. For other currents there are two ways.

**A 0 V voltage source** in series works as an ammeter. A positive value flows into its first node
and through it to the second.

```spice
Vd vdd drain DC 0
```

**Ask for a value inside a device** with `save`, before the analysis. `@m1[id]` is the drain
current of `M1`, and `@i1[current]` the current of the current source `I1`.

```spice
  save all @m1[id] @i1[current]
  dc Vg 0 5 0.05
  let id_ammeter = i(vd)
  let id_device = @m1[id]
  let i1_current = @i1[current]
```

`all` keeps the usual signals. Without the `save` line, ngspice does not record these values.

![The drain current read by the ammeter and from the device: the two curves coincide](images/current-probe.png)

Both ways give 0.2 A at a gate voltage of 4 V. The example sets `.options reltol=1e-6`; with the
default tolerance the ammeter showed 0.199875 A.

**Very small sense resistors** give less precise currents, because the current of a resistor is
calculated from the small voltage across it. In a test with 1 nΩ in series with 100 kΩ, the two
resistor currents differed by up to 0.6 %. Prefer the 0 V source.

**Inside a subcircuit**, RigelSpice does not list currents or voltages. To see one, write
`save all` before the analysis and copy it afterwards, for example `let supply = i(v.x1.v2)`.

## 5. Impedance and admittance

*Example: [05-impedance-and-admittance.cir](examples/05-impedance-and-admittance.cir)*

![Circuit: a series R and C and a parallel R and C, each behind a source and a 0 V sense source](images/circuit-05-impedance-and-admittance.png)

Drive the network with an AC source, measure its current with a 0 V source, and divide.

| Model | From | Resistance | Capacitance or inductance |
|-------|------|------------|---------------------------|
| series | Z = V / I | Rs = Re(Z) | Cs = −1 / (2πf · Im(Z)), Ls = Im(Z) / (2πf) |
| parallel | Y = I / V | Rp = 1 / Re(Y) | Cp = Im(Y) / (2πf), Lp = −1 / (2πf · Im(Y)) |

RigelSpice shows every signal of an AC result in decibels, as a magnitude or as a phase. Real
quantities such as Rs are easier to read in a plot of their own:

```spice
  ac lin 100 1k 100k
  set acplot = $curplot
  let zs = v(sp)/i(vsense1)
  let yp = i(vsense2)/v(pp)
  setplot new
  set curplotname = impedance
  let freq = real({$acplot}.frequency)
  let rs = real({$acplot}.zs)
  let cs = -1/(2*pi*freq*imag({$acplot}.zs))
  let rp = 1/real({$acplot}.yp)
  let cp = imag({$acplot}.yp)/(2*pi*freq)
  setscale freq
```

Choose the result **impedance**. The example returns 1 Ω and 1 µF for both models.

## 6. Capacitance against DC bias

*Example: [06-capacitance-against-bias.cir](examples/06-capacitance-against-bias.cir)*

![Circuit: source V1, the sense source Vsense and the reverse-biased diode D1](images/circuit-06-capacitance-against-bias.png)

Analyze a single frequency, change the DC voltage in a loop, and collect one number from each run.
The destroyed plot keeps the result list short.

```spice
  while n < 21
    alter V1 dc = $&n
    ac lin 1 1meg 1meg
    * In picofarads, which are easier to read on an axis.
    let value = 1e12*imag(i(vsense)/v(a))/(2*pi*1meg)
    set sample = $&value
    destroy $curplot
    setplot $result
    let cap_pf[n] = $sample
    let n = n + 1
  end
```

![The capacitance of a diode falling from 10 pF as the reverse voltage rises to 20 V](images/capacitance.png)

The values follow the junction formula C = C₀ / √(1 + V / Vj): 10 pF at 0 V, 2.558 pF at 10 V and
1.839 pF at 20 V.

## 7. Laplace transfer functions

*Example: [07-laplace-second-order.cir](examples/07-laplace-second-order.cir)*

![Circuit: a pulse source followed by two transfer-function blocks A1 and A2 in series](images/circuit-07-laplace-second-order.png)

ngspice 47 rejects the `Laplace=` form of other simulators. Use the XSPICE model `s_xfer`. Its
coefficients run from the highest power of s to the constant.

```spice
.param w=1 z=0.7
A1 input out2 second
A2 out2 out4 second
.model second s_xfer(num_coeff=[{w*w}] den_coeff=[1 {2*z*w} {w*w}] int_ic=[0 0]
+ denormalized_freq=1.0)
```

`int_ic` needs one initial value for each power of s in the denominator. The same model works in
the time and the frequency domain.

![The step responses of a second-order low-pass and of two of them in series](images/laplace.png)

The first output peaks at 1.045 after 4.39 s, as expected for a damping of 0.7.

## 8. Closed loop and loop gain

*Example: [08-closed-loop.cir](examples/08-closed-loop.cir)*

![Circuit: the error source Berror, the plant A1, and V2 in the feedback path from out to fb](images/circuit-08-closed-loop.png)

ngspice has no `.bode` analysis. Put an AC voltage source into the
feedback path: its DC voltage and its sine amplitude are zero, so the operating point and the
transient do not change.

```spice
Vref ref 0 DC 1
Berror err 0 V=v(ref)-v(fb)
A1 err out plant
V2 fb out DC 0 AC 1 0 SIN(0 0 1k 0 0 0)
```

The loop gain is −V(out) / V(fb):

```spice
  let loopgain = -v(out)/v(fb)
```

Display `loopgain` in the AC result and choose **dB + Phase** in the **AC view** list to see
magnitude and phase.

![The loop gain of the plant 1/(s+1) in decibels, and its phase on the right axis](images/loop-gain.png)

At 1 rad/s the gain is 0.707 and the phase −45°. The closed loop settles at 0.5, because a gain of
one in the loop leaves half of the step as error.

## 9. Comparator, time and logic diagrams

*Example: [09-comparator-and-logic.cir](examples/09-comparator-and-logic.cir)*

![Circuit: the sources vdd, pos and neg, the comparator Bcmp, and the time and step sources](images/circuit-09-comparator-and-logic.png)

A behavioral source compares two voltages with `condition ? a : b`. `time` is the simulation time,
and `u(x)` is 1 for positive `x` and 0 otherwise.

```spice
Bcmp out 0 V=v(pos) > v(neg) ? v(vdd) : 0
Btime etime 0 V=time
Bstep late 0 V=u(time - 50u)
```

To stack logic signals, scale them and add an offset to each:

```spice
  let logic_out = v(out)/5 + 2.4
  let logic_late = v(late) + 1.2
```

![Two logic signals drawn above each other: the comparator output and a step at 50 microseconds](images/logic.png)

This comparator is ideal. A real one has a finite speed and often an open-drain output.

## 10. Delays and sharp edges

*Example: [10-delay-line.cir](examples/10-delay-line.cir)*

![Circuit: a pulse source, the transmission line T1 and the 50 ohm load R1](images/circuit-10-delay-line.png)

ngspice 47 has no `delay()` function in behavioral sources. A transmission line that ends in its
characteristic impedance delays a signal by `TD`.

```spice
T1 sig 0 delayed 0 Z0=50 TD=250n
R1 delayed 0 50
```

![A pulse and its copy 250 ns later](images/delay.png)

The measured delay is 250 ns. The example limits the time step to 5 ns.

**Sharp edges.** The original guide uses devices with a `TTOL` parameter to add time steps
around switching instants. These have no equivalent here. An edge can only be as precise as the
time steps around it, so limit the maximum step ([section 1](#1-maximum-time-step)).

## 11. Phasors

*Example: [11-phasors.cir](examples/11-phasors.cir)*

![Circuit: a source with a phase of 45 degrees, and a source driving an inductive and a capacitive branch](images/circuit-11-phasors.png)

The two values after `AC` are the magnitude and the phase in degrees.

```spice
V1 vn 0 DC 0 AC 1 45 SIN(0 0 1k 0 0 0)
```

At a single frequency f, a reactance +jX is an inductor L = X / (2πf), and −jX is a capacitor
C = 1 / (2πfX).

```spice
.param x=2 f0=1
Vl z l DC 0
Rsmall l l2 1u
L1 l2 0 {x/(6.283185307*f0)}
Vc z c DC 0
C1 c 0 {1/(6.283185307*f0*x)}
```

The impedances are +2j and −2j. `Rsmall` is needed: an inductor straight across a voltage source
has no solution at DC, and ngspice reports a singular matrix.

RigelSpice shows a result with a single point as a table, which gives the magnitude of a complex
value. Read the real and imaginary parts in the output log.

## 12. Parameter sweeps

*Example: [12-parameter-sweep.cir](examples/12-parameter-sweep.cir)*

![Circuit: a low-pass filter whose resistor R1 is swept](images/circuit-12-parameter-sweep.png)

ngspice has no `.step` directive. Loop over the values with `foreach`, change the part with
`alter`, and copy each result into the plot of the first run.

**AC.** Every run has the same frequencies, so the copy is direct:

```spice
  foreach r 1k 2k 5k
    alter R1 = $r
    ac dec 50 10 100k
    if $?acfirst
      let {$acfirst}.v_$r = v(out)
      destroy $curplot
      setplot $acfirst
    else
      set acfirst = $curplot
      let v_$r = v(out)
    end
  end
```

![The frequency responses of a low-pass filter for three resistor values](images/sweep-ac.png)

**Transient.** The time points differ from run to run. `linearize` first puts a result on evenly
spaced points:

```spice
    tran 5u 2m
    set raw = $curplot
    linearize v(out)
```

![The step responses of a low-pass filter for three resistor values](images/sweep-transient.png)

The steps appear as `v(v_1k)`, `v(v_2k)` and `v(v_5k)`.

## 13. Monte Carlo

*Example: [13-monte-carlo.cir](examples/13-monte-carlo.cir)*

![Circuit: a voltage divider of two resistors with 1 percent tolerance](images/circuit-13-monte-carlo.png)

Draw random values in a loop. `sunif(0)` is uniform between −1 and 1, so
`1000*(1 + 0.01*sunif(0))` is a 1 kΩ resistor with 1 % tolerance. `sgauss(0)` draws from a normal
distribution with mean 0 and standard deviation 1.

```spice
  set rndseed = 5
  while n < 200
    * sunif(0) is uniform between -1 and 1.
    alter R1 = 1000*(1 + 0.01*sunif(0))
    alter R2 = 1000*(1 + 0.01*sunif(0))
    op
    set sample = $&v(mid)
    destroy $curplot
    setplot $result
    let vmid[n] = $sample
    let n = n + 1
  end
  unlet n
  print vecmin(vmid) vecmax(vmid) mean(vmid)
```

![The middle voltage of a divider for 200 random pairs of resistors](images/monte-carlo.png)

With this seed the voltage lies between 0.4955 V and 0.5045 V, inside the limits of 0.495 V and
0.505 V, with a mean of 0.5000 V. Random draws show typical spread; they do not guarantee that the
worst case was drawn.

## 14. Commands of other simulators

| Elsewhere | RigelSpice and ngspice |
|--------|------------------------|
| `.step` | `foreach` or `while` with `alter` ([12](#12-parameter-sweeps)) |
| `mc()`, `random()` | `sunif()`, `sgauss()` in a loop ([13](#13-monte-carlo)) |
| `.options maxstep` | the fourth value of `tran` ([1](#1-maximum-time-step)) |
| `Laplace=` | the `s_xfer` model ([7](#7-laplace-transfer-functions)) |
| `.bode` | an AC source in the loop ([8](#8-closed-loop-and-loop-gain)) |
| `delay()` | a matched transmission line ([10](#10-delays-and-sharp-edges)) |
| `TTOL` devices | no equivalent; limit the time step |
| `.plot` | choose signals in **Signals** |
| `.func` in the waveform viewer | calculate in a script with `let`; **Math…** offers `+ - * /` and `abs()` |
| bus and array notation | this guide has no equivalent; write one line for each element |

The original guide also covers the schematic, waveform and symbol editors of its simulator, and its
audio files. For RigelSpice's own editor and plot pane, read the [user manual](../manual/README.md).
