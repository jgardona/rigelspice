//! Exported data read back is the simulation's own (spec 003, SC-008).

mod common;

use common::data;
use rigelspice_core::export::write_csv;
use rigelspice_core::sim::rawfile::read_raw;
use rigelspice_core::sim::{PlotData, VectorData};

/// Writes every vector of `plot` and returns the text.
fn exported(plot: &PlotData) -> String {
    let x = plot.scale.data.real_parts();
    let columns: Vec<(String, Vec<f64>)> = plot
        .vectors
        .iter()
        .map(|v| (v.name.clone(), v.data.real_parts()))
        .collect();
    let columns: Vec<(String, &[f64])> = columns
        .iter()
        .map(|(name, values)| (name.clone(), values.as_slice()))
        .collect();
    let mut out = Vec::new();
    write_csv(&mut out, (&plot.scale.name, &x), &columns, None).expect("written");
    String::from_utf8(out).expect("UTF-8")
}

#[test]
fn every_sample_reads_back_bit_for_bit() {
    let raw = std::fs::read(data("raw/tran_binary.raw")).expect("fixture");
    let results = read_raw(&raw).expect("raw file");
    let plot = &results.plots[0];
    let text = exported(plot);
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().expect("header").split(',').collect();
    assert_eq!(header.len(), plot.vectors.len() + 1);
    let all: Vec<&VectorData> = std::iter::once(&plot.scale.data)
        .chain(plot.vectors.iter().map(|v| &v.data))
        .collect();
    let mut rows = 0;
    for (row, line) in lines.enumerate() {
        for (cell, column) in line.split(',').zip(&all) {
            let back: f64 = cell.parse().expect("a number");
            let original = column.real_parts()[row];
            assert_eq!(back.to_bits(), original.to_bits(), "row {row}: {cell}");
        }
        rows += 1;
    }
    assert_eq!(rows, plot.scale.data.len());
}

#[test]
fn a_descending_sweep_keeps_the_order_of_the_simulator() {
    let raw = "Title: sweep\nPlotname: DC transfer characteristic\nFlags: real\n\
               No. Variables: 2\nNo. Points: 3\nVariables:\n\t0\tv(v-sweep)\tvoltage\n\
               \t1\tv(out)\tvoltage\nValues:\n 0\t5\n\t50\n 1\t2.5\n\t25\n 2\t0\n\t0\n";
    let results = read_raw(raw.as_bytes()).expect("raw text");
    let text = exported(&results.plots[0]);
    assert_eq!(text, "v(v-sweep),v(out)\n5,50\n2.5,25\n0,0\n");
}
