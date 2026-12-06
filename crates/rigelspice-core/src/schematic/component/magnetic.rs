//! Parameters of the transformers and mutual inductors (feature 024).
//!
//! The parameter names and defaults follow the Qucs-S parts `transformer`, `symtrafo`, `mutual`
//! and `mutual2` (`../qucs_s/qucs/components/`).

use crate::units::Value;

use super::{FieldKind, ParamMeta};

param_struct! {
    /// Ideal transformer: the secondary voltage is the primary voltage divided by the ratio.
    TransformerParams {
        ratio: "ratio", "Turns ratio", "1", true, "turns ratio, primary to secondary";
    }
}

param_struct! {
    /// Ideal symmetrical transformer: two secondary windings with a ratio each.
    SymTransformerParams {
        ratio1: "ratio1", "Ratio 1", "1", true, "turns ratio, primary to the first secondary";
        ratio2: "ratio2", "Ratio 2", "1", true, "turns ratio, primary to the second secondary";
    }
}

param_struct! {
    /// Two mutually coupled inductors.
    MutualParams {
        l1: "l1", "L1", "1m", true, "inductance of the first winding in henries";
        l2: "l2", "L2", "1m", true, "inductance of the second winding in henries";
        k: "k", "k", "0.9", true, "coupling factor, from 0 to 1";
    }
}

param_struct! {
    /// Three mutually coupled inductors.
    Mutual3Params {
        l1: "l1", "L1", "1m", true, "inductance of the first winding in henries";
        l2: "l2", "L2", "1m", true, "inductance of the second winding in henries";
        l3: "l3", "L3", "1m", true, "inductance of the third winding in henries";
        k12: "k12", "k12", "0.9", true, "coupling factor of windings 1 and 2, from 0 to 1";
        k13: "k13", "k13", "0.9", true, "coupling factor of windings 1 and 3, from 0 to 1";
        k23: "k23", "k23", "0.9", true, "coupling factor of windings 2 and 3, from 0 to 1";
    }
}
