# Contract: User Interface

One small change; everything else uses the SPICE library device of feature 023 and text-block
`.include` lines as they are.

## Model file picker (FR-015)

`FileDialogs::pick_model_file` takes the folder to start in. The SPICE library device passes the
folder of the file it already holds, or else the model folder (research R7). When no model folder
is found, the picker starts where the system decides, as today.

The picker is native and runs outside the frame loop; no element is drawn differently, so no new
frame-time test is needed (Principle X).

## User manual (FR-018 to FR-022)

New page `docs/manual/kicad-models.md`, linked from the table of contents, from
`file-components.md` and from `model-library.md`:

1. what the bundled library is and where it comes from;
2. its categories and what the `(ltps)` file names mean;
3. using a subcircuit part (SPICE library device, whose **Browse…** opens in `models/`) and a
   `.model` part (text block `.include` naming the file inside the `models/` folder of the cloned
   RigelSpice folder, with an example path, then **External**);
4. where the report is and what its reasons mean;
5. worked example: 555 astable with `LM555`, schematic `images/kicad-555-astable.svg`, steps,
   expected waveform `images/kicad-555-waveform.svg`, frequency and duty cycle by formula and by
   simulation, tolerance.

Every image has a text alternative. The SVG files are drawn for the manual in the style of
RigelSpice's symbols; they are not screenshots. One screenshot shows the SPICE library device with
`LM555` chosen from the bundled library (`images/kicad-device-lm555.png`, a screenshot scene).
