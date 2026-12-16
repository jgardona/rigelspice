//! The probe of a net or of a part (spec 028): a click on a wire or a part shows its signal in the
//! plot, and the wires of the net glow in the color of the trace. Nothing is added to the
//! circuit, and nothing is saved.
//!
//! The meters (spec 018) are the permanent form of this: they are parts of the drawing. A probe is
//! a look, and ends with the next click.

use std::sync::Arc;

use rigelspice_core::connectivity::Connectivity;
use rigelspice_core::geometry::GridPoint;
use rigelspice_core::netlist::writer::text_tokens;
use rigelspice_core::schematic::{ComponentId, Schematic};
use rigelspice_core::signal::unlabeled::Stash;
use rigelspice_core::sim::ResultSet;

use super::{RigelApp, RunState};
use crate::ui::canvas::interaction::ProbeHit;
use crate::ui::canvas::meter::{Glow, MeterOverlay, NetGlow, neutral};

/// What a probe looks at.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    /// A net, by its name in the netlist.
    Net(String),
    /// The current of a part.
    Part(ComponentId),
}

/// The probe that is active.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Active {
    target: Target,
    /// The signal it shows, as `v(out)` or `i(v1)`.
    signal: String,
}

/// What the application keeps about the probe. Nothing of it is saved.
#[derive(Debug, Default)]
pub(super) struct Probes {
    active: Option<Active>,
    /// The signal the probe made displayed, with the user's edits of the signal list at that time.
    /// A trace that was already displayed, or that the user has since chosen, is not the probe's
    /// and stays when the probe ends.
    owned: Option<(String, u64)>,
    /// The wire segments of the active net.
    wires: Vec<(GridPoint, GridPoint)>,
    /// The signal that the pointer is over, in the signal list, the legend or on its trace,
    /// found on the drawing.
    hover: Option<Active>,
    /// The wire segments of the net of that signal.
    hover_wires: Vec<(GridPoint, GridPoint)>,
    /// The anchors of the node labels on the active net, and on the net pointed at.
    anchors: Vec<GridPoint>,
    hover_anchors: Vec<GridPoint>,
    /// What was taken out of the results of the last run: the voltages of nets with no label.
    stash: Stash,
    /// The signal of the stash that the probe brought back into the results, and its plot.
    brought: Option<(usize, String)>,
}

/// Why a click shows nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// There are no results to take a signal from.
    NoResults,
    /// The results are of a drawing that is not the one on the screen.
    Stale,
    /// The net is ground.
    Ground,
    /// ngspice does not give the current of the part with this designator.
    NoCurrent(String),
    /// The voltage of this net is not in the results.
    NoVoltage(String),
}

impl Refusal {
    /// What the status bar says.
    pub(super) fn message(&self) -> String {
        match self {
            Self::NoResults => "Run the simulation to probe a net or a part.".to_owned(),
            Self::Stale => {
                "The results are not of this drawing. Run the simulation again to probe it."
                    .to_owned()
            }
            Self::Ground => "Ground is 0 V.".to_owned(),
            Self::NoCurrent(part) => format!(
                "ngspice does not give the current of {part}. Place an ammeter in series to read it."
            ),
            Self::NoVoltage(net) => {
                format!("The voltage of {net} is not in the results.")
            }
        }
    }
}

/// The signal of the voltage of a net.
pub(super) fn net_signal(name: &str) -> String {
    format!("v({})", name.to_ascii_lowercase())
}

/// The signal of the current of a part.
pub(super) fn part_signal(designator: &str) -> String {
    format!("i({})", designator.to_ascii_lowercase())
}

/// Whether plot `plot` of `results` has the signal `signal`, whatever the letter case.
pub(super) fn has_signal(results: &ResultSet, plot: usize, signal: &str) -> bool {
    results.plots.get(plot).is_some_and(|p| {
        std::iter::once(&p.scale)
            .chain(&p.vectors)
            .any(|v| v.name.eq_ignore_ascii_case(signal))
    })
}

/// The segments of the wires of `schematic` that lie within `points`.
fn wires_within(
    schematic: &Schematic,
    points: &std::collections::HashSet<GridPoint>,
) -> Vec<(GridPoint, GridPoint)> {
    schematic
        .wires
        .iter()
        .flat_map(|w| w.segments())
        .filter(|s| points.contains(&s.a()) && points.contains(&s.b()))
        .map(|s| (s.a(), s.b()))
        .collect()
}

/// The net that `point` lies on, as a probe target with its signal.
fn net_target_at(schematic: &Schematic, point: GridPoint) -> Option<(Target, String)> {
    let conn = Connectivity::build(schematic, &text_tokens(schematic));
    let net = &conn.nets[conn.net_of_point(point)?];
    Some((Target::Net(net.name.clone()), net_signal(&net.name)))
}

/// The anchors of the node labels of `schematic` that lie within `points` (spec 035).
fn anchors_within(
    schematic: &Schematic,
    points: &std::collections::HashSet<GridPoint>,
) -> Vec<GridPoint> {
    schematic
        .labels
        .iter()
        .map(|l| l.anchor)
        .filter(|a| points.contains(a))
        .collect()
}

impl Probes {
    /// Keeps what the last run's results had taken out of them.
    pub(super) fn set_stash(&mut self, stash: Stash) {
        self.stash = stash;
        self.brought = None;
    }

    /// Finds the wires of the active net and of the net pointed at again, after the drawing changed.
    pub(super) fn refresh(&mut self, schematic: &Schematic, conn: &Connectivity) {
        let of_net = |target: Option<&Active>| match target {
            Some(Active {
                target: Target::Net(name),
                ..
            }) => conn
                .nets
                .iter()
                .find(|n| n.name.eq_ignore_ascii_case(name))
                .map(|net| {
                    let points = net.points.iter().copied().collect();
                    (
                        wires_within(schematic, &points),
                        anchors_within(schematic, &points),
                    )
                })
                .unwrap_or_default(),
            _ => Default::default(),
        };
        (self.wires, self.anchors) = of_net(self.active.as_ref());
        (self.hover_wires, self.hover_anchors) = of_net(self.hover.as_ref());
    }
}

impl RigelApp {
    /// A click of the Select tool, or `Esc`: starts, switches or ends a probe. `None` is a click
    /// on anything that cannot be probed.
    pub(super) fn handle_probe_click(&mut self, hit: Option<ProbeHit>) {
        let Some(hit) = hit else {
            self.release_probe();
            return;
        };
        self.sync_meters();
        let Some((target, signal)) = self.probe_of(hit) else {
            self.release_probe();
            return;
        };
        // A second click on what is probed ends the probe, as it does for a meter.
        if self
            .probes
            .active
            .as_ref()
            .is_some_and(|a| a.target == target)
        {
            self.release_probe();
            return;
        }
        self.release_probe();
        match self.can_show(&target, &signal) {
            Ok(()) => self.start_probe(target, signal),
            Err(refusal) => self.status_message = Some(refusal.message()),
        }
    }

    /// The target of a click and its signal; `None` when the click names nothing to probe.
    fn probe_of(&self, hit: ProbeHit) -> Option<(Target, String)> {
        let schematic = &self.doc.schematic;
        match hit {
            ProbeHit::Wire(id) => {
                let point = *schematic
                    .wires
                    .iter()
                    .find(|w| w.id == id)?
                    .points()
                    .first()?;
                net_target_at(schematic, point)
            }
            // A label probes the net its anchor lies on, as the wire under it would.
            ProbeHit::Label(id) => {
                let anchor = schematic.labels.iter().find(|l| l.id == id)?.anchor;
                net_target_at(schematic, anchor)
            }
            ProbeHit::Part(id) => {
                let designator = schematic.component(id)?.designator.as_ref()?;
                Some((Target::Part(id), part_signal(designator.as_str())))
            }
        }
    }

    /// Whether the results allow showing `signal` for `target`.
    fn can_show(&self, target: &Target, signal: &str) -> Result<(), Refusal> {
        if self.run_state != RunState::Succeeded {
            return Err(Refusal::NoResults);
        }
        let Some(results) = self.shown_results() else {
            return Err(Refusal::NoResults);
        };
        if !self.meters.is_current() {
            return Err(Refusal::Stale);
        }
        if let Target::Net(name) = target
            && name == "0"
        {
            return Err(Refusal::Ground);
        }
        if has_signal(results, self.plot.plot_index, signal)
            || self
                .probes
                .stash
                .find(self.plot.plot_index, signal)
                .is_some()
        {
            return Ok(());
        }
        Err(match target {
            Target::Net(name) => Refusal::NoVoltage(name.clone()),
            Target::Part(id) => Refusal::NoCurrent(
                self.doc
                    .schematic
                    .component(*id)
                    .and_then(|c| c.designator.as_ref())
                    .map_or_else(|| "this part".to_owned(), |d| d.as_str().to_owned()),
            ),
        })
    }

    /// Displays the signal, unless it already is, and makes the probe active.
    fn start_probe(&mut self, target: Target, signal: String) {
        self.bring_back(&signal);
        if !self.plot.selected.contains(&signal) {
            self.plot.selected.show(signal.clone());
            self.plot.refit();
            self.probes.owned = Some((signal.clone(), self.plot.hand_edits));
        }
        self.probes.active = Some(Active { target, signal });
        // The wires are found with the next synchronization with the drawing.
        self.meters.forget_drawing();
    }

    /// Puts the signal back into the results when it is one that was taken out of them, as the
    /// voltage of a net with no label is. It goes again when the probe ends.
    fn bring_back(&mut self, signal: &str) {
        let plot = self.plot.plot_index;
        let present = self
            .shown_results()
            .is_some_and(|r| has_signal(r, plot, signal));
        let Some(vector) = self
            .probes
            .stash
            .find(plot, signal)
            .filter(|_| !present)
            .cloned()
        else {
            return;
        };
        let name = vector.name.clone();
        if let Some(results) = self
            .last_success
            .as_mut()
            .and_then(|out| Arc::make_mut(out).results.as_mut())
            && let Some(p) = results.plots.get_mut(plot)
        {
            p.vectors.push(vector);
            self.probes.brought = Some((plot, name));
        }
    }

    /// Takes away the signal that the probe brought back.
    fn send_back(&mut self) {
        let Some((plot, name)) = self.probes.brought.take() else {
            return;
        };
        if let Some(p) = self
            .last_success
            .as_mut()
            .and_then(|out| Arc::make_mut(out).results.as_mut())
            .and_then(|r| r.plots.get_mut(plot))
        {
            p.vectors.retain(|v| v.name != name);
        }
    }

    /// Ends the probe, and takes away the trace it displayed.
    pub(super) fn release_probe(&mut self) {
        self.probes.active = None;
        self.probes.wires.clear();
        self.probes.anchors.clear();
        if let Some((signal, edits)) = self.probes.owned.take()
            && self.plot.hand_edits == edits
            && self.plot.selected.contains(&signal)
        {
            self.plot.selected.hide(&signal);
        }
        self.send_back();
    }

    /// Makes the place of the signal that the pointer is over stand out on the drawing, in the
    /// color of its trace: the wires of the net of a voltage, the part of a current. `pointed` is
    /// what the pointer is over this frame, in the signal list, the legend or on a trace. A meter
    /// has its own way of standing out, and a signal that is neither a net nor a part, as a math
    /// signal, has no place.
    pub(super) fn update_hover(
        &mut self,
        dark_mode: bool,
        pointed: &[String],
        overlay: &mut MeterOverlay,
    ) {
        let wanted = pointed
            .iter()
            .find(|s| {
                !self
                    .meters
                    .signal_names()
                    .any(|m| m.eq_ignore_ascii_case(s))
            })
            .cloned();
        let current = self.probes.hover.as_ref().map(|h| h.signal.clone());
        if wanted.as_deref().map(str::to_ascii_lowercase)
            != current.as_deref().map(str::to_ascii_lowercase)
        {
            self.probes.hover = wanted.as_deref().and_then(|s| self.target_of_signal(s));
            let schematic = &self.doc.schematic;
            let conn = Connectivity::build(schematic, &text_tokens(schematic));
            self.probes.refresh(schematic, &conn);
        }
        let Some(hover) = &self.probes.hover else {
            return;
        };
        // Results that no longer fit the drawing do not say where anything is.
        let color = if self.meters.is_current() {
            self.plot
                .trace_color(&hover.signal, dark_mode)
                .unwrap_or_else(|| neutral(dark_mode))
        } else {
            neutral(dark_mode)
        };
        match hover.target {
            Target::Net(_) => overlay.net_glows.push(NetGlow {
                color,
                wires: self.probes.hover_wires.clone(),
                anchors: self.probes.hover_anchors.clone(),
            }),
            Target::Part(id) => overlay.glows.push(Glow {
                meter: id,
                color,
                wires: Vec::new(),
            }),
        }
    }

    /// Whether the signal has a place on the drawing: a meter's, a net's or a part's.
    pub(super) fn signal_has_place(&self, signal: &str) -> bool {
        self.meters
            .signal_names()
            .any(|m| m.eq_ignore_ascii_case(signal))
            || self.target_of_signal(signal).is_some()
    }

    /// What a signal is on the drawing: a net for `v(name)`, a part for
    /// `i(designator)`.
    fn target_of_signal(&self, signal: &str) -> Option<Active> {
        let lower = signal.to_ascii_lowercase();
        // A signal of one net or one part: what stands between the parentheses is a name, not an
        // expression.
        let inner = |prefix: &str| {
            lower
                .strip_prefix(prefix)
                .and_then(|s| s.strip_suffix(')'))
                .filter(|s| !s.contains(['(', ')', ' ', '+', '-', '*', '/']))
                .map(str::to_owned)
        };
        let target = if let Some(name) = inner("v(") {
            Target::Net(name)
        } else {
            let designator = inner("i(")?;
            let part = self.doc.schematic.components.iter().find(|c| {
                c.designator
                    .as_ref()
                    .is_some_and(|d| d.as_str().eq_ignore_ascii_case(&designator))
            })?;
            Target::Part(part.id)
        };
        Some(Active {
            target,
            signal: signal.to_owned(),
        })
    }

    /// Brings the probe up to date for a frame: it ends when its trace is unchecked, and the
    /// canvas is told what to make stand out. Returns the signal to draw in front.
    pub(super) fn update_probe(
        &mut self,
        dark_mode: bool,
        overlay: &mut MeterOverlay,
    ) -> Option<String> {
        let active = self.probes.active.clone()?;
        if !self.plot.selected.contains(&active.signal) {
            self.probes.active = None;
            self.probes.owned = None;
            self.probes.wires.clear();
            self.probes.anchors.clear();
            self.send_back();
            return None;
        }
        // A probe of results that no longer fit the drawing keeps its place but no color.
        let color = if self.meters.is_current() {
            self.plot
                .trace_color(&active.signal, dark_mode)
                .unwrap_or_else(|| neutral(dark_mode))
        } else {
            neutral(dark_mode)
        };
        match active.target {
            Target::Net(_) => overlay.net_glows.push(NetGlow {
                color,
                wires: self.probes.wires.clone(),
                anchors: self.probes.anchors.clone(),
            }),
            Target::Part(id) => overlay.glows.push(Glow {
                meter: id,
                color,
                wires: Vec::new(),
            }),
        }
        Some(active.signal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, Vector, VectorData};

    fn results(names: &[&str]) -> ResultSet {
        let vector = |name: &str| Vector {
            name: name.into(),
            quantity: Quantity::Voltage,
            data: VectorData::Real(vec![0.0]),
        };
        ResultSet {
            plots: vec![PlotData {
                name: "p".into(),
                analysis: AnalysisKind::Op,
                scale: vector(names[0]),
                vectors: names[1..].iter().map(|n| vector(n)).collect(),
            }],
        }
    }

    #[test]
    fn signals_are_named_as_ngspice_names_them() {
        assert_eq!(net_signal("Out"), "v(out)");
        assert_eq!(part_signal("V1"), "i(v1)");
    }

    #[test]
    fn a_signal_is_found_whatever_its_letter_case_and_even_as_a_scale() {
        let r = results(&["V(IN)", "i(v1)"]);
        assert!(has_signal(&r, 0, "v(in)"), "the scale");
        assert!(has_signal(&r, 0, "I(V1)"));
        assert!(!has_signal(&r, 0, "v(out)"));
        assert!(!has_signal(&r, 1, "v(in)"), "no such plot");
    }

    #[test]
    fn every_refusal_says_what_to_do() {
        assert!(Refusal::NoResults.message().contains("Run the simulation"));
        assert!(Refusal::Stale.message().contains("again"));
        assert_eq!(Refusal::Ground.message(), "Ground is 0 V.");
        let part = Refusal::NoCurrent("R1".into()).message();
        assert!(part.contains("R1") && part.contains("ammeter"), "{part}");
        assert!(Refusal::NoVoltage("out".into()).message().contains("out"));
    }
}
