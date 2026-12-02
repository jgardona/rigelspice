//! The application's side of the Probe tool: it resolves a click against the shown results, keeps
//! the signals that probes bring back in the plot, and hands the canvas the markers to draw
//! (spec 015).

use std::collections::HashSet;

use eframe::egui::Color32;
use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::netlist::generate;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::schematic::Schematic;
use rigelspice_core::signal::probe::{ProbeChange, ProbeError, ProbeKind, ProbeSet};
use rigelspice_core::signal::unlabeled::HiddenSignals;
use rigelspice_core::sim::ResultSet;

use super::RigelApp;
use crate::ui::canvas::probe::neutral;
use crate::ui::canvas::{
    LabelStyle, MarkerShape, ProbeClick, ProbeMarker, ProbeNote, ProbeTarget, Tool,
};
use crate::ui::plot_pane::MathSignal;

/// The shown results while probes bring back signals that the run left out: a copy of the run's
/// results with those vectors added. It is made once and changed in place, and dropped when no
/// probe needs it (research R5).
#[derive(Debug)]
pub(super) struct ProbeResults {
    /// The results with the added vectors.
    pub results: ResultSet,
    /// What was added: the plot index and the name of the vector.
    appended: Vec<(usize, String)>,
}

/// Whether the plot with index `plot` holds `name`, or the run left it out and still has it.
fn holds(results: Option<&ResultSet>, hidden: &HiddenSignals, plot: usize, name: &str) -> bool {
    let in_plot = results
        .and_then(|r| r.plots.get(plot))
        .is_some_and(|p| p.vector(name).is_some() || p.scale.name.eq_ignore_ascii_case(name));
    in_plot || hidden.withheld(plot, name).is_some()
}

impl RigelApp {
    /// The results the plot pane shows: those of the last run, with the signals that probes bring
    /// back when there are any.
    pub fn shown_results(&self) -> Option<&ResultSet> {
        self.probe_results.as_ref().map_or_else(
            || self.last_success.as_ref().and_then(|o| o.results.as_ref()),
            |p| Some(&p.results),
        )
    }

    /// The probes of the open circuit.
    pub fn probes(&self) -> &ProbeSet {
        &self.probes
    }

    /// Resolves a click of the Probe tool. A refused click says why in the status bar.
    pub(super) fn handle_probe_click(&mut self, click: ProbeClick) {
        self.canvas.probe_note = None;
        match self.resolve_probe_click(click) {
            Ok(Some(ProbeChange::Added)) => {
                if let Some(last) = self.probes.probes().last() {
                    self.plot.selected.show(last.signal.clone());
                }
            }
            Ok(Some(ProbeChange::Removed(gone))) => {
                self.plot.selected.hide(&gone.signal);
            }
            Ok(None) => {}
            Err(ProbeError::NothingThere) => {}
            Err(error) => {
                // On the canvas too: the status bar is one line, and the longest message is
                // longer than that.
                self.canvas.probe_note = Some(ProbeNote::new(error.to_string()));
                self.status_message = Some(error.to_string());
            }
        }
        self.sync_probes();
    }

    fn resolve_probe_click(
        &mut self,
        click: ProbeClick,
    ) -> Result<Option<ProbeChange>, ProbeError> {
        if let ProbeTarget::Marker(index) = click.target {
            return Ok(self.probes.remove(index).map(ProbeChange::Removed));
        }
        if self.shown_results().is_none() {
            return Err(ProbeError::NoResult);
        }
        // The names of the drawing's nets are those of the run only while the netlist is the same.
        match generate(&self.doc.schematic) {
            Ok(netlist) if netlist.text() == self.run_netlist => {}
            _ => return Err(ProbeError::CircuitChanged),
        }
        let schematic = &self.doc.schematic;
        let conn = Connectivity::build(schematic, &text_tokens(schematic));
        let plot = self.plot.plot_index;
        let results = self.probe_results.as_ref().map_or_else(
            || self.last_success.as_ref().and_then(|o| o.results.as_ref()),
            |p| Some(&p.results),
        );
        let hidden = self.plot.hidden();
        let has = |name: &str| holds(results, hidden, plot, name);
        match click.target {
            ProbeTarget::Net(at) => {
                let net = conn
                    .net_of_point(at)
                    .map(|i| &conn.nets[i])
                    .ok_or(ProbeError::NothingThere)?;
                if self.probes.pending().is_some() {
                    self.probes.finish_differential(net, at, &has).map(Some)
                } else if click.differential {
                    self.probes.start_differential(net, at, &has).map(|()| None)
                } else {
                    self.probes.toggle_voltage(net, at, &has).map(Some)
                }
            }
            ProbeTarget::Element { component, at } => {
                if click.differential || self.probes.pending().is_some() {
                    return Err(ProbeError::NothingThere);
                }
                let part = schematic
                    .component(component)
                    .ok_or(ProbeError::NothingThere)?;
                let name = part.designator.as_ref().map_or("", |d| d.as_str());
                self.probes
                    .toggle_current(component, at, name, part.kind(), &has)
                    .map(Some)
            }
            ProbeTarget::Marker(_) | ProbeTarget::Nothing => Err(ProbeError::NothingThere),
        }
    }

    /// Brings the plot in line with the probes: the removed signals that probes name are given
    /// back to the results, the differences become math signals, and the signal list knows which
    /// signals are probed. Call it after every change of the probes.
    pub(super) fn sync_probes(&mut self) {
        let mut needed: Vec<String> = Vec::new();
        let mut differences: Vec<String> = Vec::new();
        let mut probed: Vec<String> = Vec::new();
        for probe in self.probes.probes() {
            probed.push(probe.signal.clone());
            match probe.kind {
                ProbeKind::Differential { .. } => {
                    differences.push(probe.signal.clone());
                    needed.extend(probe.signal.split(" - ").map(str::to_owned));
                }
                _ => needed.push(probe.signal.clone()),
            }
        }
        self.plot.set_revealed(needed.iter().map(String::as_str));

        // The vectors the run left out and the probes need.
        let hidden = self.plot.hidden();
        let run = self.last_success.as_ref().and_then(|o| o.results.as_ref());
        let mut wanted: Vec<(usize, String)> = Vec::new();
        for (index, plot) in run.iter().flat_map(|r| r.plots.iter()).enumerate() {
            for name in &needed {
                if plot.vector(name).is_none()
                    && let Some(vector) = hidden.withheld(index, name)
                    && !wanted.contains(&(index, vector.name.clone()))
                {
                    wanted.push((index, vector.name.clone()));
                }
            }
        }
        match (run, wanted.is_empty()) {
            (Some(run), false) => {
                let held = self.probe_results.get_or_insert_with(|| ProbeResults {
                    results: run.clone(),
                    appended: Vec::new(),
                });
                let ProbeResults { results, appended } = held;
                appended.retain(|(index, name)| {
                    let keep = wanted.contains(&(*index, name.clone()));
                    if !keep {
                        results.plots[*index].vectors.retain(|v| v.name != *name);
                    }
                    keep
                });
                for (index, name) in wanted {
                    if !appended.contains(&(index, name.clone()))
                        && let Some(vector) = hidden.withheld(index, &name)
                    {
                        results.plots[index].vectors.push(vector.clone());
                        appended.push((index, name));
                    }
                }
            }
            _ => self.probe_results = None,
        }

        // A difference is a math signal that the probe owns.
        let own = &mut self.probe_math;
        self.plot
            .math
            .retain(|m| !own.contains(&m.name) || differences.contains(&m.name));
        own.retain(|name| differences.contains(name));
        for name in differences {
            if !self
                .plot
                .math
                .iter()
                .any(|m| m.name.eq_ignore_ascii_case(&name))
            {
                self.plot.math.push(MathSignal {
                    name: name.clone(),
                    expression: name.clone(),
                });
                own.push(name);
            }
        }
        self.plot.set_probed(probed);
    }

    /// After a successful run: the probes are looked up again on the drawing, the results are
    /// given the signals they need, and the probed signals that the new results had no place for
    /// are displayed again as before.
    pub(super) fn probes_after_run(&mut self, displayed: &[String]) {
        self.probe_results = None;
        if self.probes.is_empty() && self.probes.pending().is_none() {
            return;
        }
        let schematic = &self.doc.schematic;
        let conn = Connectivity::build(schematic, &text_tokens(schematic));
        let gone = self.probes.refresh(&conn, schematic);
        for probe in gone {
            self.plot.selected.hide(&probe.signal);
        }
        self.sync_probes();
        for signal in displayed {
            if self.probes.names(signal) {
                self.plot.selected.show(signal.clone());
            }
        }
        self.probe_seen.clone_from(&self.doc.schematic);
    }

    /// Drops the probes whose net or element the designer deleted (FR-014). Cheap when nothing
    /// changed: it compares the drawing with the one seen last.
    pub(super) fn watch_probes(&mut self) {
        if self.probes.is_empty() && self.probes.pending().is_none() {
            return;
        }
        if self.doc.schematic == self.probe_seen {
            return;
        }
        self.probe_seen.clone_from(&self.doc.schematic);
        let schematic = &self.doc.schematic;
        let conn = Connectivity::build(schematic, &text_tokens(schematic));
        // The run's names stay while the drawing is edited; they are looked up again by the run.
        let gone = self.probes.prune(&conn, schematic);
        if !gone.is_empty() {
            for probe in &gone {
                self.plot.selected.hide(&probe.signal);
            }
            self.sync_probes();
        }
    }

    /// Forgets every probe, as when another circuit is opened.
    pub(super) fn clear_probes(&mut self) {
        self.probes.clear();
        self.probe_seen = Schematic::default();
        self.sync_probes();
    }

    /// The markers the canvas draws, in the colors of the traces of this theme.
    pub(super) fn probe_markers(&self, dark_mode: bool) -> Vec<ProbeMarker> {
        let schematic = &self.doc.schematic;
        let hovered = self.plot.emphasized.as_deref();
        let color = |signal: &str| -> Color32 {
            self.plot
                .trace_color(signal, dark_mode)
                .unwrap_or_else(|| neutral(dark_mode))
        };
        // An operating point has no trace to read a value from: the marker tells it.
        let values: std::collections::HashMap<String, String> = self
            .shown_results()
            .and_then(|r| r.plots.get(self.plot.plot_index))
            .filter(|plot| plot.is_operating_point())
            .map(|plot| {
                crate::ui::plot_pane::probed_operating_point_rows(plot, &self.plot)
                    .into_iter()
                    .map(|(name, value)| (name.to_ascii_lowercase(), value))
                    .collect()
            })
            .unwrap_or_default();
        let label = |signal: &str| match values.get(&signal.to_ascii_lowercase()) {
            Some(value) => LabelStyle::ValueOnly(value.clone()),
            None => LabelStyle::Named(signal.to_owned()),
        };
        let mut markers = Vec::new();
        let net_segments = |signal: &str| {
            // The wires of the net of this probe's voltage, for the highlight.
            let conn = Connectivity::build(schematic, &text_tokens(schematic));
            let name = signal
                .strip_prefix("v(")
                .and_then(|s| s.strip_suffix(')'))
                .unwrap_or(signal);
            let Some(net) = conn.nets.iter().find(|n| n.name.eq_ignore_ascii_case(name)) else {
                return Vec::new();
            };
            let on: HashSet<_> = net.points.iter().copied().collect();
            schematic
                .wires
                .iter()
                .flat_map(|w| w.segments())
                .filter(|s| on.contains(&s.a()) && on.contains(&s.b()))
                .map(|s| (s.a(), s.b()))
                .collect::<Vec<_>>()
        };
        for (index, probe) in self.probes.probes().iter().enumerate() {
            let highlighted = hovered.is_some_and(|h| h.eq_ignore_ascii_case(&probe.signal));
            let shape = match probe.kind {
                ProbeKind::Voltage { at } => MarkerShape::Disc(at),
                ProbeKind::Differential { plus, minus } => MarkerShape::Pair { plus, minus },
                ProbeKind::Current { component, .. } => {
                    let Some(points) = schematic
                        .component(component)
                        .map(|c| c.terminal_points())
                        .filter(|p| p.len() >= 2)
                    else {
                        continue;
                    };
                    MarkerShape::Arrow {
                        from: points[0],
                        to: points[1],
                    }
                }
            };
            let net = if highlighted && matches!(probe.kind, ProbeKind::Voltage { .. }) {
                net_segments(&probe.signal)
            } else {
                Vec::new()
            };
            markers.push(ProbeMarker {
                probe: Some(index),
                shape,
                color: color(&probe.signal),
                label: label(&probe.signal),
                highlighted,
                net,
            });
        }
        if let Some(first) = self.probes.pending() {
            markers.push(ProbeMarker {
                probe: None,
                shape: MarkerShape::Pending(first.at),
                color: neutral(dark_mode),
                label: LabelStyle::Named(first.signal.clone()),
                highlighted: false,
                net: Vec::new(),
            });
        }
        markers
    }

    /// The signal to point out this frame: that of the marker under the pointer, or of the row of
    /// the signal list that the pointer is over. The plot draws its trace thicker and the canvas
    /// marks its net or element (spec 015, User Story 5).
    pub(super) fn probe_focus(&mut self) -> Option<String> {
        let listed = self.plot.list_hover.take();
        let Some(over) = self.canvas.hover else {
            return listed;
        };
        let schematic = &self.doc.schematic;
        let marker = self.probes.probes().iter().find(|probe| match probe.kind {
            ProbeKind::Voltage { at } => at == over,
            ProbeKind::Differential { plus, minus } => plus == over || minus == over,
            ProbeKind::Current { component, .. } => schematic
                .component(component)
                .is_some_and(|c| c.terminal_points().iter().take(2).any(|p| *p == over)),
        });
        marker.map(|p| p.signal.clone()).or(listed)
    }

    /// Whether the probe tool is the one in use.
    pub(super) fn probing(&self) -> bool {
        matches!(self.canvas.tool.0, Tool::Probe(_))
    }
}
