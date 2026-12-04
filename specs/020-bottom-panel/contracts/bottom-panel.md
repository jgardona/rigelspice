# Contract: bottom panel

Layout, above the status bar and left of the component bar, which keeps the full height:

```text
[gear Simulate] [square Stop]
(mark) status text · progress
log rows (scrollable)
[Simulation] [Compiler]                                   [chevron]
```

Retracted: only the last row.

| Action | Effect |
|--------|--------|
| Simulate | `Command::Run`; enabled when no run is in progress |
| Stop | `Command::Stop`; enabled while a run is in progress |
| Tab click | select the tab; open if retracted; retract if it was already selected and open |
| Chevron | toggle open |
| Drag upper edge | resize |
| Log context menu → Copy log | whole log to the clipboard |
| Run started or failed to start | open on Simulation |
| Simulation → Show Output Log | open on Simulation |

| State | Status text | Mark |
|-------|-------------|------|
| Idle | No simulation has run yet | none |
| Running | Simulation running… | busy |
| Succeeded | Simulation succeeded | check |
| Failed | Simulation failed: reason | cross |
| Stopped | Simulation stopped | square |

Error lines are red and bold, other stderr lines use the warning color, as in the removed window.
The Compiler tab shows "The compiler is not available yet."
