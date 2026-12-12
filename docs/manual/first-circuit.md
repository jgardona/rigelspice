# Your First Circuit

[← Table of contents](README.md)

You will build an RC low-pass filter, which lets low frequencies through and weakens high ones,
and measure the frequency where it starts to weaken them: the **cutoff frequency**. For a
resistor *R* and a capacitor *C* it is 1 / (2π·*R*·*C*). With 1 kΩ and 159 nF that is about
1 kHz.

The finished circuit is in [rc-lowpass.cir](examples/rc-lowpass.cir).

## 1. Place the components

Click an icon in the panel on the right, then click the canvas to place it. Hover over an icon to
see its name. After each part, press `Esc` to return to the **Select** tool.

Place, from left to right:

1. an **AC Voltage Source** (`V1`)
2. a **Resistor** (`R1`)
3. a **Capacitor** (`C1`). Press `Ctrl+R` before you click, to stand it upright
4. a **Ground** under the source and another under the capacitor, each touching the lower end

![A voltage source, a resistor and an upright capacitor placed on the canvas, with grounds below the source and the capacitor](images/walkthrough-place.png)

Every circuit needs a ground: it is the node ngspice calls `0`, from which all voltages are
measured.

## 2. Wire them and name the nodes

Drag from the open circle at the end of one component to the end of another to draw a wire.
Connect the top of `V1` to the left of `R1`, and the right of `R1` to the top of `C1`.

A **node** is a set of connected points. Give two of them names so that you can find them in the
results: choose **Node Label** (key `N`), click the first wire, type `in` and press `Enter`. Do
the same on the second wire with the name `out`.

![The filter wired up, with the node labels in and out](images/walkthrough-wired.png)

## 3. Set the value of the capacitor

Double-click `C1`. Change **Capacitance** to `159n` and press **OK**. The suffix `n` means nano,
a billionth; see [values](components.md#values).

![The parameter popup of the capacitor with the capacitance 159n](images/walkthrough-values.png)

The resistor already has 1 kΩ, and the source already produces a 1 V sine of 1 kHz with an AC
magnitude of 1.

## 4. Say what to simulate

Choose **Text Block** in the panel and click below the circuit. Select the text it starts with
(`Ctrl+A`) and type instead:

```spice
.tran 10u 5m
.ac dec 50 10 100k
```

Click elsewhere to finish.

- `.tran 10u 5m` is a **transient analysis**: the voltages over 5 ms, in steps of about 10 µs.
- `.ac dec 50 10 100k` is an **AC analysis**: the response at each frequency from 10 Hz to
  100 kHz, with 50 points per decade (a factor of ten).

## 5. Run it

Press `F5`, or choose **Simulation → Run**. The plot pane opens with the results. In the
**Results** tab of the bottom panel, click **Transient Analysis**. Then open **Signals** and make sure that
`v(in)` and `v(out)` are ticked.

![The transient results: the output sine is smaller than the input sine and lags behind it](images/walkthrough-plot.png)

The output, `v(out)`, is smaller than the input and comes later: at 1 kHz the filter is already
at work.

## 6. Measure the cutoff frequency

1. In the **Results** tab of the bottom panel, click **AC Analysis**.
2. Open **Signals**, press **Hide all** and tick `v(out)`.
3. Open **Measure** and tick **Measure v(out) dB**.
4. Open **Measure** again, then **Choose measurements**, and tick **Upper cutoff**.

![The AC response of the filter with the measurement Upper cutoff reading about 1.001 kHz](images/walkthrough-measure.png)

**Upper cutoff** reads about **1.001 kHz**, the frequency at which the output is 3.01 dB below its
highest level. That is what the formula predicts.

Save your work with `Ctrl+S`.

Next: learn [the window](interface.md), or all about the [plot pane](plot-pane.md).
