# Mockups: Oscilloscope Log Grid, Signal Axis Choice, Stable Cursors

Text sketches for review; they show layout, not exact styling.

## 1. Logarithmic grid (Qucs-S style)

Decade lines strong (`‖`), minor lines at 2–9 light (`¦`), getting closer toward the next decade.

```
 0 ┤‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖
-3 ┤‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖
-6 ┤‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖  ¦ ¦¦¦¦¦‖
   └1──────────10─────────100───────1k
```

Before: minor lines evenly spaced. After: spacing shrinks 2→3→...→9 inside each decade.

## 2. Signal list with an axis choice (proposed)

```
┌──────────────────────────────────┐
│ Filter                           │
│ Show listed   Hide all           │
│ Voltages                         │
│ ■ ☑ v(b)     [ L | R ]      Only │
│ ■ ☑ v(uin)   [ L | R ]      Only │
│   ☐ v(vout)                 Only │
│ Currents                         │
│ ■ ☑ i(am1)   [ L | R ]      Only │
└──────────────────────────────────┘
```

The active side of `[ L | R ]` is highlighted. Controls show only on rows that are checked.

Alternative (context menu on right-click of a row):

```
 ■ ☑ v(b)                   Only
        ┌────────────────┐
        │ ● Left axis    │
        │ ○ Right axis   │
        └────────────────┘
```

Plot result with v(uin) on Right:

```
  v(b)                                v(uin)
 5 ┤                                  ┤ 500
   │   ╭──────  (left, v(b))          │ ┈┈┈╭────  (right, v(uin))
 0 ┤──╯                               ┤ 0
   └────────────── time (s) ──────────┘
```

## 2b. Plot selector and stacked plots with two axes

```
 ■ ☑ v(b)      [Main ▾] [ L | R ]    Only
 ■ ☑ i(am1)    [Plot 2 ▾] [ L | R ]  Only      <- sent to a stacked plot
 ■ ☑ v(uin)    [Main ▾] [ L | R•]    Only      <- R disabled if amperes were on the right
          tip: "A is on this axis; stack the signal in another plot"

 Selector: ┌────────────┐
           │ ● Main     │
           │ ○ Plot 2   │
           │ ○ New plot │
           └────────────┘

 Main plot                             (v(b) left, v(uin) right)
 ┤ ╭──────        ┤ ╭──────
 Plot 2                                (i(am1) left, i(am2) right)
 ┤  ╭╮            ┤   ╭──
 └──────── time (s) ───────┘            shared X axis
```

Sending the last signal of Plot 2 to Main, or hiding it, removes Plot 2.

## 3. Cursors that leave the view alone

```
Before (view jumps while the cursor is dragged):

  drag X cursor →  ┤ view rescales Y ┤   target moves away from pointer

After (view fixed during any cursor action):

 ranges  X: 0 … 10 ms    Y: -1 … 6 V     (unchanged on press, drag, release)
 
    6 ┤        ╭╮      ┊X1
      │      ╭─╯╰╮     ┊
      │  ●───╯   ╰──── ┊   ← can rest on first sample, last sample, peak
   -1 ┤
      └─────────────────
```
