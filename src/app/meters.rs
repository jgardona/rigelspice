//! The application's side of the meters (spec 018): their values after an operating point, the
//! one meter that is selected, and the link with the signal list and the plot.

use std::collections::{HashMap, HashSet};

use eframe::egui::Color32;
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::netlist::generate;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::schematic::{Component, ComponentId, ComponentKind, Schematic};
use rigelspice_core::sim::{ResultSet, VectorData};
use rigelspice_core::units::format_engineering;

use super::{RigelApp, RunState};
use crate::ui::canvas::meter::{Glow, MeterOverlay, neutral};

/// What the application keeps about the meters of the open circuit. Nothing of it is saved.
#[derive(Debug, Default)]
pub(super) struct Meters {
    /// The selected meter.
    active: Option<ComponentId>,
    /// The netlist that gave the shown results.
    result_netlist: String,
    /// The drawing for which the fields below were found; `None` to find them again.
    seen: Option<Schematic>,
    /// Every meter of the drawing with the name of its signal.
    signals: Vec<(ComponentId, String)>,
    /// Whether the drawing still gives the netlist of the results.
    current: bool,
    /// The wire segments of the nets on the pins of each meter.
    wires: HashMap<ComponentId, Vec<(GridPoint, GridPoint)>>,
    /// The meters with a pin that nothing else joins.
    open: HashSet<ComponentId>,
}

impl Meters {
    /// The names of the signals of the meters.
    pub(super) fn signal_names(&self) -> impl Iterator<Item = &str> {
        self.signals.iter().map(|(_, s)| s.as_str())
    }

    /// Whether the drawing still gives the netlist of the results.
    pub(super) fn is_current(&self) -> bool {
        self.current
    }

    /// Makes the next synchronization find everything about the drawing again.
    pub(super) fn forget_drawing(&mut self) {
        self.seen = None;
    }
}

/// The name of the signal of a meter, as `v(vm1)` or `i(am1)`; `None` for another component.
fn signal_of(c: &Component) -> Option<String> {
    let letter = match c.kind() {
        ComponentKind::Voltmeter => 'v',
        ComponentKind::Ammeter => 'i',
        _ => return None,
    };
    let name = c.designator.as_ref()?.as_str().to_ascii_lowercase();
    Some(format!("{letter}({name})"))
}

/// The value of `signal` in the operating point shown, with its unit.
fn value_of(results: &ResultSet, plot: usize, signal: &str, unit: &str) -> Option<String> {
    let plot = results.plots.get(plot).filter(|p| p.is_operating_point())?;
    // The first signal of an operating point is stored as the scale of its plot.
    let vector = std::iter::once(&plot.scale)
        .chain(&plot.vectors)
        .find(|v| v.name.eq_ignore_ascii_case(signal))?;
    let value = match &vector.data {
        VectorData::Real(d) => *d.first()?,
        VectorData::Complex(d) => d.first()?.abs(),
    };
    Some(format_engineering(value, unit))
}

impl RigelApp {
    /// The netlist that gave the shown results.
    pub(super) fn meters_result_netlist(&self) -> String {
        self.meters.result_netlist.clone()
    }

    /// Whether the drawing still gives the netlist of the shown results.
    pub(super) fn meters_are_current(&self) -> bool {
        self.meters.is_current()
    }

    /// The selected meter.
    pub fn active_meter(&self) -> Option<ComponentId> {
        self.meters.active
    }

    /// The names of the signals of the meters of the drawing.
    pub(super) fn meter_signals(&self) -> Vec<String> {
        self.doc
            .schematic
            .components
            .iter()
            .filter_map(signal_of)
            .collect()
    }

    /// Notes which netlist gave the results that are now shown.
    pub(super) fn meters_after_run(&mut self) {
        self.release_probe();
        self.meters.result_netlist.clone_from(&self.run_netlist);
        self.meters.seen = None;
    }

    /// Forgets everything about the meters, as when another circuit is opened.
    pub(super) fn clear_meters(&mut self) {
        self.release_probe();
        for (_, signal) in std::mem::take(&mut self.meters).signals {
            self.plot.selected.hide(&signal);
        }
    }

    /// Brings what is known about the meters up to date with the drawing and the signal list.
    /// Cheap while the drawing does not change.
    pub(super) fn sync_meters(&mut self) {
        let schematic = &self.doc.schematic;
        if self.meters.seen.as_ref() != Some(schematic) {
            let signals: Vec<(ComponentId, String)> = schematic
                .components
                .iter()
                .filter_map(|c| signal_of(c).map(|s| (c.id, s)))
                .collect();
            // A renamed meter keeps its check under its new name; a deleted one loses it.
            for (id, old) in &self.meters.signals {
                match signals.iter().find(|(meter, _)| meter == id) {
                    Some((_, new)) if new != old => self.plot.selected.rename(old, new),
                    Some(_) => {}
                    None => self.plot.selected.hide(old),
                }
            }
            self.meters.wires.clear();
            self.meters.open.clear();
            let conn = Connectivity::build(schematic, &text_tokens(schematic));
            for (id, _) in &signals {
                let Some(meter) = schematic.component(*id) else {
                    continue;
                };
                let mut points = HashSet::new();
                for pin in meter.terminal_points() {
                    let Some(net) = conn.net_of_point(pin).map(|i| &conn.nets[i]) else {
                        self.meters.open.insert(*id);
                        continue;
                    };
                    if net.generated && !net.is_ground && net.terminals.len() < 2 {
                        self.meters.open.insert(*id);
                    }
                    points.extend(net.points.iter().copied());
                }
                let wires = schematic
                    .wires
                    .iter()
                    .flat_map(|w| w.segments())
                    .filter(|s| points.contains(&s.a()) && points.contains(&s.b()))
                    .map(|s| (s.a(), s.b()))
                    .collect();
                self.meters.wires.insert(*id, wires);
            }
            self.probes.refresh(schematic, &conn);
            self.meters.current =
                generate(schematic).is_ok_and(|n| n.text() == self.meters.result_netlist);
            self.meters.signals = signals;
            self.meters.seen = Some(schematic.clone());
        }
        // Unchecking the signal of the selected meter deselects it.
        if let Some(active) = self.meters.active
            && !self
                .meters
                .signals
                .iter()
                .any(|(id, s)| *id == active && self.plot.selected.contains(s))
        {
            self.meters.active = None;
        }
    }

    /// Prepares the plot and the canvas for a frame: which traces stand out, and the values and
    /// glowing wires of the meters. Returns whether the traces that stand out changed.
    pub(super) fn update_meters(&mut self, dark_mode: bool) -> bool {
        self.sync_meters();
        // The picked row of the operating-point table stands out as a signal that is pointed at.
        let pointed: Vec<String> = [
            self.plot.list_hover.take(),
            self.plot.legend_hover.take(),
            self.op_pin.clone(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let mut emphasized = pointed.clone();
        let mut overlay = MeterOverlay::default();
        for (id, signal) in &self.meters.signals {
            let active = self.meters.active == Some(*id);
            if active {
                emphasized.push(signal.clone());
            }
            if active || pointed.iter().any(|p| p.eq_ignore_ascii_case(signal)) {
                overlay.glows.push(Glow {
                    meter: *id,
                    color: self
                        .plot
                        .trace_color(signal, dark_mode)
                        .unwrap_or_else(|| neutral(dark_mode)),
                    wires: self.meters.wires.get(id).cloned().unwrap_or_default(),
                });
            }
            if self.run_state == RunState::Succeeded
                && self.meters.current
                && !self.meters.open.contains(id)
                && let Some(results) = self.shown_results()
            {
                let unit = if signal.starts_with('v') { "V" } else { "A" };
                if let Some(value) = value_of(results, self.plot.plot_index, signal, unit) {
                    overlay.values.push((*id, value));
                }
            }
        }
        self.update_hover(dark_mode, &pointed, &mut overlay);
        if let Some(signal) = self.update_probe(dark_mode, &mut overlay) {
            emphasized.push(signal);
        }
        self.canvas.meters = overlay;
        let changed = self.plot.emphasized != emphasized;
        self.plot.emphasized = emphasized;
        changed
    }

    /// Selects the meter `id` and checks its signal; nothing happens for another component.
    pub(super) fn select_meter(&mut self, id: ComponentId) {
        let is_meter = self
            .doc
            .schematic
            .component(id)
            .is_some_and(|c| c.kind().is_meter());
        if is_meter && self.meters.active != Some(id) {
            self.handle_meter_click(Some(id));
        }
    }

    /// A click on the canvas: on a meter, which it selects or deselects, or elsewhere.
    pub(super) fn handle_meter_click(&mut self, clicked: Option<ComponentId>) {
        let Some(id) = clicked else {
            self.meters.active = None;
            return;
        };
        self.sync_meters();
        let Some(signal) = self
            .meters
            .signals
            .iter()
            .find(|(meter, _)| *meter == id)
            .map(|(_, s)| s.clone())
        else {
            return;
        };
        if self.meters.active == Some(id) {
            self.meters.active = None;
            self.plot.selected.hide(&signal);
        } else {
            self.meters.active = Some(id);
            // Only a trace that comes into view is worth losing the zoom for.
            if !self.plot.selected.contains(&signal) {
                self.plot.selected.show(signal);
                self.plot.refit();
            }
        }
    }

    /// The color in which a meter stands out, when it does.
    pub fn meter_glow_color(&self, meter: ComponentId) -> Option<Color32> {
        self.canvas
            .meters
            .glows
            .iter()
            .find(|g| g.meter == meter)
            .map(|g| g.color)
    }
}
