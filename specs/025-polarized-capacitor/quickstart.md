# Quickstart: Validating the Polarized Capacitor

Prerequisites: ngspice installed; a debug build is enough for 1–5.

1. **Panel**: run the app, find *Polarized Capacitor* in the Passives group of the component
   panel; hover shows its name and `C`. Place it: straight plate, curved plate, `+` at the left
   pin (SC-005: rotate through 4 angles, mirror, `+` stays at pin 1).
2. **Key**: click the canvas to focus it, press `C`, `C`, `C`: plain, polarized, plain (User
   Story 2). Press `Esc`. Press `Ctrl+C` with a part selected: copies, attaches nothing.
3. **Same result**: draw a 1 V AC source, 1k resistor and a polarized 1 µF capacitor to ground;
   run AC 10 to 100k; repeat with a plain capacitor; compare traces (SC-002).
4. **Save and reopen**: save as `/tmp/polcap.cir` in the app (any folder), check that the file has
   `"k":"polcap"` and `"version":8`, run `ngspice -b` on it, then reopen it in the app (SC-003).
   A file with only plain capacitors keeps its older version number.
5. **Import**: open a plain netlist with a `C` line; the capacitor is plain (SC-004).
6. **Automated**: cap the build, as the user's memory advises, then

   ```sh
   cargo test -j 2 -p rigelspice-core --test polarized_capacitor
   cargo test -j 2 --test part_keys --test component_panel
   ```

7. **Manual**: open `docs/manual/components.md` and `shortcuts.md` and find the new rows.
