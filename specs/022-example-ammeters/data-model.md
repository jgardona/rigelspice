# Data Model

No new types. Per replaced source in a file:

| Item | Before | After |
|------|--------|-------|
| Header | version 3 or 4 | version 5 |
| Placement | `"c":"VPr1","rot":r` | `"c":"AM1","k":"ammeter","rot":r+90` |
| Element line | `VPr1 a b DC 0` | `VAM1 a b DC 0` |
| Script name | `i(vpr1)` | `i(vam1)` |
| Name in texts and signal list | `i(vpr1)` | `i(am1)` |
