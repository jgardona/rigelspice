//! The signals that were taken out of a result set (spec 028): the voltages of nets with no
//! label and the currents inside subcircuits.

use crate::sim::Vector;

/// The signals that [`super::unlabeled::UnlabeledNodes::split_from`] took out of a result set, by plot. They are
/// kept apart so that they are in no list, table or expression, and can still be shown on
/// request, as when a net with no label is probed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stash {
    plots: Vec<Vec<Vector>>,
}

impl Stash {
    /// A stash of what was taken out of each plot, in the order of the plots.
    pub fn new(plots: Vec<Vec<Vector>>) -> Self {
        Self { plots }
    }

    /// The vector named `name`, whatever its letter case, that was taken out of plot `plot`.
    pub fn find(&self, plot: usize, name: &str) -> Option<&Vector> {
        self.plots
            .get(plot)?
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
    }

    /// Whether nothing was taken out.
    pub fn is_empty(&self) -> bool {
        self.plots.iter().all(Vec::is_empty)
    }
}
