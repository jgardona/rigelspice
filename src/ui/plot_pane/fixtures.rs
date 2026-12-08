//! Small results shared by the tests of the plot pane.

use rigelspice_core::sim::{AnalysisKind, PlotData, Quantity, Vector, VectorData};

use super::view::PlotView;

pub(super) fn tran() -> PlotData {
    PlotData {
        name: "Transient Analysis".into(),
        analysis: AnalysisKind::Transient,
        scale: Vector {
            name: "time".into(),
            quantity: Quantity::Time,
            data: VectorData::Real(vec![0.0, 1e-3, 2e-3]),
        },
        vectors: vec![
            Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(vec![0.0, 0.5, 1.0]),
            },
            Vector {
                name: "i(v1)".into(),
                quantity: Quantity::Current,
                data: VectorData::Real(vec![1.0, 0.5, 0.0]),
            },
        ],
    }
}

/// A transient plot with `vectors` in the given order. The names choose the data: `v(out)`
/// spans 0..1 V, `v(in)` 0..10 V, `i(v1)` 0..1 mA and `temp`, a quantity without unit, 20..40.
pub(super) fn plot_of(vectors: &[&str]) -> PlotData {
    let vector = |name: &str| {
        let (quantity, data) = match name {
            "v(out)" => (Quantity::Voltage, vec![0.0, 0.5, 1.0]),
            "i(v1)" => (Quantity::Current, vec![1e-3, 5e-4, 0.0]),
            "v(in)" => (Quantity::Voltage, vec![0.0, 5.0, 10.0]),
            _ => (
                Quantity::Other("temperature".into()),
                vec![20.0, 30.0, 40.0],
            ),
        };
        Vector {
            name: name.into(),
            quantity,
            data: VectorData::Real(data),
        }
    };
    PlotData {
        vectors: vectors.iter().map(|n| vector(n)).collect(),
        ..tran()
    }
}

/// A view of `plot` with every vector selected and its traces built.
pub(super) fn view_of(plot: &PlotData) -> PlotView {
    let mut view = PlotView {
        selected: plot.vectors.iter().map(|v| v.name.clone()).collect(),
        ..PlotView::default()
    };
    view.cached_traces(plot);
    view
}

pub(super) fn value_of(readout: &[(String, String)], key: &str) -> String {
    readout
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_else(|| panic!("no readout line {key}: {readout:?}"))
}

/// A DC sweep of `v(out)` over the given X values.
pub(super) fn sweep(xs: Vec<f64>, ys: Vec<f64>) -> PlotData {
    PlotData {
        name: "DC transfer characteristic".into(),
        analysis: AnalysisKind::DcSweep,
        scale: Vector {
            name: "v-sweep".into(),
            quantity: Quantity::Voltage,
            data: VectorData::Real(xs),
        },
        vectors: vec![Vector {
            name: "v(out)".into(),
            quantity: Quantity::Voltage,
            data: VectorData::Real(ys),
        }],
    }
}

/// A transient plot with `n` points: a ramp on v(out) and its negative on i(v1).
pub(super) fn big(n: usize) -> PlotData {
    let t: Vec<f64> = (0..n).map(|i| i as f64).collect();
    PlotData {
        name: "Transient Analysis".into(),
        analysis: AnalysisKind::Transient,
        scale: Vector {
            name: "time".into(),
            quantity: Quantity::Time,
            data: VectorData::Real(t.clone()),
        },
        vectors: vec![
            Vector {
                name: "v(out)".into(),
                quantity: Quantity::Voltage,
                data: VectorData::Real(t.iter().map(|x| x / n as f64).collect()),
            },
            Vector {
                name: "i(v1)".into(),
                quantity: Quantity::Current,
                data: VectorData::Real(t.iter().map(|x| -x / n as f64).collect()),
            },
        ],
    }
}
