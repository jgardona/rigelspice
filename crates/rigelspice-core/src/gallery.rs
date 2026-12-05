//! The symbol gallery of the SPICE library device (feature 023, research R9).
//!
//! The 28 symbols follow `library/symbols/*.sym` of Qucs-S, revision f2964897, which is
//! distributed under the GNU General Public License, version 2 or any later version, by the
//! Qucs and Qucs-S authors. They are drawn anew on the grid of RigelSpice; terminal `i` of a
//! symbol is `.PortSym` number `i` of the original.

/// One drawing step, in grid units around the symbol origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draw {
    /// A polyline.
    Line(&'static [(f32, f32)]),
    /// A filled convex polygon.
    Fill(&'static [(f32, f32)]),
    /// A circle: center and radius.
    Circle(f32, f32, f32),
    /// Upright text centered on a point.
    Text(f32, f32, &'static str),
}

/// A symbol of the gallery.
#[derive(Debug, PartialEq)]
pub struct GallerySymbol {
    /// The name of the symbol, as in Qucs-S.
    pub id: &'static str,
    /// The name shown to the user.
    pub title: &'static str,
    /// The terminal offsets in grid units, in terminal order.
    pub terminals: &'static [(i32, i32)],
    /// The drawing.
    pub shapes: &'static [Draw],
}

/// The symbol named `id`.
pub fn find(id: &str) -> Option<&'static GallerySymbol> {
    SYMBOLS.iter().find(|s| s.id == id)
}

/// The symbols that have `terminals` terminals.
pub fn fitting(terminals: usize) -> impl Iterator<Item = &'static GallerySymbol> {
    SYMBOLS
        .iter()
        .filter(move |s| s.terminals.len() == terminals)
}

/// Every symbol.
pub static SYMBOLS: [GallerySymbol; 28] = [
    GallerySymbol {
        id: "diode",
        title: "Diode",
        terminals: &[(-2, 0), (2, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.7, 0.0)]),
            Draw::Line(&[(0.7, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(-0.7, -0.8), (-0.7, 0.8), (0.7, 0.0)]),
            Draw::Line(&[(0.7, -0.8), (0.7, 0.8)]),
        ],
    },
    GallerySymbol {
        id: "zener",
        title: "Zener diode",
        terminals: &[(-2, 0), (2, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.7, 0.0)]),
            Draw::Line(&[(0.7, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(-0.7, -0.8), (-0.7, 0.8), (0.7, 0.0)]),
            Draw::Line(&[(1.0, -1.0), (0.7, -0.8), (0.7, 0.8), (0.4, 1.0)]),
        ],
    },
    GallerySymbol {
        id: "zener3",
        title: "Zener diode, three terminals",
        terminals: &[(-2, 0), (2, 0), (0, 2)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.7, 0.0)]),
            Draw::Line(&[(0.7, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(-0.7, -0.8), (-0.7, 0.8), (0.7, 0.0)]),
            Draw::Line(&[(1.0, -1.0), (0.7, -0.8), (0.7, 0.8), (0.4, 1.0)]),
            Draw::Line(&[(0.0, 0.4), (0.0, 2.0)]),
        ],
    },
    GallerySymbol {
        id: "varactor",
        title: "Varactor",
        terminals: &[(-2, 0), (2, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.7, 0.0)]),
            Draw::Line(&[(0.7, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(-0.7, -0.8), (-0.7, 0.8), (0.7, 0.0)]),
            Draw::Line(&[(0.7, -0.8), (0.7, 0.8)]),
            Draw::Line(&[(1.1, -0.8), (1.1, 0.8)]),
            Draw::Line(&[(1.1, 0.0), (2.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "schottky",
        title: "Schottky diode",
        terminals: &[(0, 2), (0, -2)],
        shapes: &[
            Draw::Line(&[(0.0, 2.0), (0.0, 0.7)]),
            Draw::Line(&[(0.0, -0.7), (0.0, -2.0)]),
            Draw::Fill(&[(-0.8, 0.7), (0.8, 0.7), (0.0, -0.7)]),
            Draw::Line(&[(-0.8, -0.4), (-0.8, -0.7), (0.8, -0.7), (0.8, -1.0)]),
        ],
    },
    GallerySymbol {
        id: "led",
        title: "Light-emitting diode",
        terminals: &[(0, -2), (0, 2)],
        shapes: &[
            Draw::Line(&[(0.0, -2.0), (0.0, -0.7)]),
            Draw::Line(&[(0.0, 0.7), (0.0, 2.0)]),
            Draw::Fill(&[(-0.8, -0.7), (0.8, -0.7), (0.0, 0.7)]),
            Draw::Line(&[(-0.8, 0.7), (0.8, 0.7)]),
            Draw::Line(&[(1.0, -0.4), (1.8, -1.2)]),
            Draw::Fill(&[(1.9, -1.3), (1.4, -1.1), (1.7, -0.8)]),
            Draw::Line(&[(1.1, 0.4), (1.9, -0.4)]),
            Draw::Fill(&[(2.0, -0.5), (1.5, -0.3), (1.8, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "diac",
        title: "Diac",
        terminals: &[(0, -2), (0, 2)],
        shapes: &[
            Draw::Line(&[(0.0, -2.0), (0.0, -0.7)]),
            Draw::Line(&[(0.0, 0.7), (0.0, 2.0)]),
            Draw::Line(&[(-1.2, -0.7), (1.2, -0.7)]),
            Draw::Line(&[(-1.2, 0.7), (1.2, 0.7)]),
            Draw::Fill(&[(-1.1, -0.7), (0.1, -0.7), (-0.5, 0.7)]),
            Draw::Fill(&[(-0.1, 0.7), (1.1, 0.7), (0.5, -0.7)]),
        ],
    },
    GallerySymbol {
        id: "triac",
        title: "Triac",
        terminals: &[(0, -2), (0, 2), (-2, 1)],
        shapes: &[
            Draw::Line(&[(0.0, -2.0), (0.0, -0.7)]),
            Draw::Line(&[(0.0, 0.7), (0.0, 2.0)]),
            Draw::Line(&[(-1.2, -0.7), (1.2, -0.7)]),
            Draw::Line(&[(-1.2, 0.7), (1.2, 0.7)]),
            Draw::Fill(&[(-1.1, -0.7), (0.1, -0.7), (-0.5, 0.7)]),
            Draw::Fill(&[(-0.1, 0.7), (1.1, 0.7), (0.5, -0.7)]),
            Draw::Line(&[(-2.0, 1.0), (-1.5, 1.0), (-0.8, 0.7)]),
        ],
    },
    GallerySymbol {
        id: "thyristor",
        title: "Thyristor",
        terminals: &[(0, -2), (0, 2), (-2, 1)],
        shapes: &[
            Draw::Line(&[(0.0, -2.0), (0.0, -0.7)]),
            Draw::Line(&[(0.0, 0.7), (0.0, 2.0)]),
            Draw::Fill(&[(-0.8, -0.7), (0.8, -0.7), (0.0, 0.7)]),
            Draw::Line(&[(-0.8, 0.7), (0.8, 0.7)]),
            Draw::Line(&[(-2.0, 1.0), (-1.0, 1.0), (-0.2, 0.7)]),
        ],
    },
    GallerySymbol {
        id: "darlington_npn",
        title: "Darlington NPN",
        terminals: &[(1, -3), (-3, 0), (1, 3)],
        shapes: &[
            Draw::Circle(0.0, 0.0, 2.2),
            Draw::Line(&[(-3.0, 0.0), (-1.3, 0.0)]),
            Draw::Line(&[(-1.3, -1.0), (-1.3, 1.0)]),
            Draw::Line(&[(-1.3, -0.4), (-0.4, -1.1), (1.0, -1.8), (1.0, -3.0)]),
            Draw::Line(&[(-1.3, 0.4), (-0.4, 0.8)]),
            Draw::Line(&[(-0.4, 0.1), (-0.4, 1.5)]),
            Draw::Line(&[(-0.4, 0.4), (1.0, -0.6), (1.0, -1.8)]),
            Draw::Line(&[(-0.4, 1.2), (1.0, 2.0), (1.0, 3.0)]),
            Draw::Fill(&[(1.0, 1.6), (0.4, 1.5), (0.8, 1.0)]),
        ],
    },
    GallerySymbol {
        id: "darlington_pnp",
        title: "Darlington PNP",
        terminals: &[(1, -3), (-3, 0), (1, 3)],
        shapes: &[
            Draw::Circle(0.0, 0.0, 2.2),
            Draw::Line(&[(-3.0, 0.0), (-1.3, 0.0)]),
            Draw::Line(&[(-1.3, -1.0), (-1.3, 1.0)]),
            Draw::Line(&[(-1.3, -0.4), (-0.4, -1.1), (1.0, -1.8), (1.0, -3.0)]),
            Draw::Line(&[(-1.3, 0.4), (-0.4, 0.8)]),
            Draw::Line(&[(-0.4, 0.1), (-0.4, 1.5)]),
            Draw::Line(&[(-0.4, 0.4), (1.0, -0.6), (1.0, -1.8)]),
            Draw::Line(&[(-0.4, 1.2), (1.0, 2.0), (1.0, 3.0)]),
            Draw::Fill(&[(0.2, 0.8), (0.8, 0.9), (0.4, 1.4)]),
        ],
    },
    GallerySymbol {
        id: "nmos4",
        title: "N-channel MOSFET, four terminals",
        terminals: &[(0, -2), (-2, 0), (0, 2), (2, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.8, 0.0)]),
            Draw::Line(&[(-0.8, -1.0), (-0.8, 1.0)]),
            Draw::Line(&[(-0.3, -1.2), (-0.3, -0.6)]),
            Draw::Line(&[(-0.3, -0.3), (-0.3, 0.3)]),
            Draw::Line(&[(-0.3, 0.6), (-0.3, 1.2)]),
            Draw::Line(&[(0.0, -2.0), (0.0, -0.9), (-0.3, -0.9)]),
            Draw::Line(&[(0.0, 2.0), (0.0, 0.9), (-0.3, 0.9)]),
            Draw::Line(&[(-0.3, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(-0.2, 0.0), (0.5, -0.35), (0.5, 0.35)]),
        ],
    },
    GallerySymbol {
        id: "pmos4",
        title: "P-channel MOSFET, four terminals",
        terminals: &[(0, -2), (-2, 0), (0, 2), (2, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, 0.0), (-0.8, 0.0)]),
            Draw::Line(&[(-0.8, -1.0), (-0.8, 1.0)]),
            Draw::Line(&[(-0.3, -1.2), (-0.3, -0.6)]),
            Draw::Line(&[(-0.3, -0.3), (-0.3, 0.3)]),
            Draw::Line(&[(-0.3, 0.6), (-0.3, 1.2)]),
            Draw::Line(&[(0.0, -2.0), (0.0, -0.9), (-0.3, -0.9)]),
            Draw::Line(&[(0.0, 2.0), (0.0, 0.9), (-0.3, 0.9)]),
            Draw::Line(&[(-0.3, 0.0), (2.0, 0.0)]),
            Draw::Fill(&[(0.9, 0.0), (0.2, -0.35), (0.2, 0.35)]),
        ],
    },
    GallerySymbol {
        id: "opamp3t",
        title: "Op-amp, 3 terminals",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 0.0), (-2.0, -2.0)]),
            Draw::Line(&[(-1.7, -1.0), (-1.1, -1.0)]),
            Draw::Line(&[(-1.4, -1.3), (-1.4, -0.7)]),
            Draw::Line(&[(-1.7, 1.0), (-1.1, 1.0)]),
            Draw::Line(&[(-3.0, -1.0), (-2.0, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-2.0, 1.0)]),
            Draw::Line(&[(2.0, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "opamp5t",
        title: "Op-amp, 5 terminals",
        terminals: &[(-3, -1), (-3, 1), (0, -3), (0, 3), (3, 0)],
        shapes: &[
            Draw::Line(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 0.0), (-2.0, -2.0)]),
            Draw::Line(&[(-1.7, -1.0), (-1.1, -1.0)]),
            Draw::Line(&[(-1.4, -1.3), (-1.4, -0.7)]),
            Draw::Line(&[(-1.7, 1.0), (-1.1, 1.0)]),
            Draw::Line(&[(-3.0, -1.0), (-2.0, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-2.0, 1.0)]),
            Draw::Line(&[(2.0, 0.0), (3.0, 0.0)]),
            Draw::Line(&[(0.0, -3.0), (0.0, -1.0)]),
            Draw::Line(&[(0.0, 3.0), (0.0, 1.0)]),
        ],
    },
    GallerySymbol {
        id: "opamp6t",
        title: "Op-amp, 6 terminals",
        terminals: &[(-3, -1), (-3, 1), (0, -3), (0, 3), (3, 0), (2, 3)],
        shapes: &[
            Draw::Line(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 0.0), (-2.0, -2.0)]),
            Draw::Line(&[(-1.7, -1.0), (-1.1, -1.0)]),
            Draw::Line(&[(-1.4, -1.3), (-1.4, -0.7)]),
            Draw::Line(&[(-1.7, 1.0), (-1.1, 1.0)]),
            Draw::Line(&[(-3.0, -1.0), (-2.0, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-2.0, 1.0)]),
            Draw::Line(&[(2.0, 0.0), (3.0, 0.0)]),
            Draw::Line(&[(0.0, -3.0), (0.0, -1.0)]),
            Draw::Line(&[(0.0, 3.0), (0.0, 1.0)]),
            Draw::Line(&[(2.0, 3.0), (2.0, 0.0)]),
            Draw::Text(1.5, 1.7, "6"),
        ],
    },
    GallerySymbol {
        id: "opamp7t",
        title: "Op-amp, 7 terminals",
        terminals: &[(-3, -1), (-3, 1), (0, -3), (-1, 3), (3, 0), (1, 3), (2, 3)],
        shapes: &[
            Draw::Line(&[(-2.0, -2.0), (-2.0, 2.0), (2.0, 0.0), (-2.0, -2.0)]),
            Draw::Line(&[(-1.7, -1.0), (-1.1, -1.0)]),
            Draw::Line(&[(-1.4, -1.3), (-1.4, -0.7)]),
            Draw::Line(&[(-1.7, 1.0), (-1.1, 1.0)]),
            Draw::Line(&[(-3.0, -1.0), (-2.0, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-2.0, 1.0)]),
            Draw::Line(&[(2.0, 0.0), (3.0, 0.0)]),
            Draw::Line(&[(0.0, -3.0), (0.0, -1.0)]),
            Draw::Line(&[(-1.0, 3.0), (-1.0, 1.5)]),
            Draw::Line(&[(1.0, 3.0), (1.0, 0.5)]),
            Draw::Line(&[(2.0, 3.0), (2.0, 0.0)]),
            Draw::Text(0.5, 2.2, "6"),
            Draw::Text(2.5, 2.2, "7"),
        ],
    },
    GallerySymbol {
        id: "buf",
        title: "Buffer",
        terminals: &[(-3, 0), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, 0.0), (-1.5, 0.0)]),
            Draw::Line(&[(-1.5, -1.5), (-1.5, 1.5), (1.5, 0.0), (-1.5, -1.5)]),
            Draw::Line(&[(1.5, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "inv",
        title: "Inverter",
        terminals: &[(-3, 0), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, 0.0), (-1.5, 0.0)]),
            Draw::Line(&[(-1.5, -1.5), (-1.5, 1.5), (1.5, 0.0), (-1.5, -1.5)]),
            Draw::Circle(1.8, 0.0, 0.3),
            Draw::Line(&[(2.1, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "and2",
        title: "AND gate",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, -1.0), (-1.5, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-1.5, 1.0)]),
            Draw::Line(&[
                (0.0, -1.5),
                (-1.5, -1.5),
                (-1.5, 1.5),
                (0.0, 1.5),
                (0.7, 1.3),
                (1.3, 0.8),
                (1.5, 0.0),
                (1.3, -0.8),
                (0.7, -1.3),
                (0.0, -1.5),
            ]),
            Draw::Line(&[(1.5, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "nand2",
        title: "NAND gate",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, -1.0), (-1.5, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-1.5, 1.0)]),
            Draw::Line(&[
                (0.0, -1.5),
                (-1.5, -1.5),
                (-1.5, 1.5),
                (0.0, 1.5),
                (0.7, 1.3),
                (1.3, 0.8),
                (1.5, 0.0),
                (1.3, -0.8),
                (0.7, -1.3),
                (0.0, -1.5),
            ]),
            Draw::Circle(1.8, 0.0, 0.3),
            Draw::Line(&[(2.1, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "or2",
        title: "OR gate",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, -1.0), (-1.45, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-1.45, 1.0)]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-0.3, -1.5),
                (0.7, -1.0),
                (1.5, 0.0),
                (0.7, 1.0),
                (-0.3, 1.5),
                (-1.8, 1.5),
            ]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-1.3, -0.7),
                (-1.2, 0.0),
                (-1.3, 0.7),
                (-1.8, 1.5),
            ]),
            Draw::Line(&[(1.5, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "nor2",
        title: "NOR gate",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, -1.0), (-1.45, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-1.45, 1.0)]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-0.3, -1.5),
                (0.7, -1.0),
                (1.5, 0.0),
                (0.7, 1.0),
                (-0.3, 1.5),
                (-1.8, 1.5),
            ]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-1.3, -0.7),
                (-1.2, 0.0),
                (-1.3, 0.7),
                (-1.8, 1.5),
            ]),
            Draw::Circle(1.8, 0.0, 0.3),
            Draw::Line(&[(2.1, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "xor",
        title: "XOR gate",
        terminals: &[(-3, -1), (-3, 1), (3, 0)],
        shapes: &[
            Draw::Line(&[(-3.0, -1.0), (-1.45, -1.0)]),
            Draw::Line(&[(-3.0, 1.0), (-1.45, 1.0)]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-0.3, -1.5),
                (0.7, -1.0),
                (1.5, 0.0),
                (0.7, 1.0),
                (-0.3, 1.5),
                (-1.8, 1.5),
            ]),
            Draw::Line(&[
                (-1.8, -1.5),
                (-1.3, -0.7),
                (-1.2, 0.0),
                (-1.3, 0.7),
                (-1.8, 1.5),
            ]),
            Draw::Line(&[
                (-2.2, -1.5),
                (-1.7, -0.7),
                (-1.6, 0.0),
                (-1.7, 0.7),
                (-2.2, 1.5),
            ]),
            Draw::Line(&[(1.5, 0.0), (3.0, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "tube_triode",
        title: "Triode",
        terminals: &[(0, -3), (-3, 0), (1, 3)],
        shapes: &[
            Draw::Circle(0.0, 0.0, 2.2),
            Draw::Line(&[(0.0, -3.0), (0.0, -1.4)]),
            Draw::Line(&[(-1.0, -1.4), (1.0, -1.4)]),
            Draw::Line(&[(-1.0, 1.2), (1.0, 1.2), (1.0, 3.0)]),
            Draw::Line(&[(-3.0, 0.0), (-1.4, 0.0)]),
            Draw::Line(&[(-1.0, 0.0), (-0.5, 0.0)]),
            Draw::Line(&[(-0.2, 0.0), (0.3, 0.0)]),
            Draw::Line(&[(0.6, 0.0), (1.1, 0.0)]),
        ],
    },
    GallerySymbol {
        id: "tube_penthode",
        title: "Pentode",
        terminals: &[(0, -3), (3, 0), (-3, 1), (1, 3)],
        shapes: &[
            Draw::Circle(0.0, 0.0, 2.2),
            Draw::Line(&[(0.0, -3.0), (0.0, -1.4)]),
            Draw::Line(&[(-1.0, -1.4), (1.0, -1.4)]),
            Draw::Line(&[(-1.0, 1.2), (1.0, 1.2), (1.0, 3.0)]),
            Draw::Line(&[(-1.4, 0.6), (-0.5, 0.6)]),
            Draw::Line(&[(-0.2, 0.6), (0.3, 0.6)]),
            Draw::Line(&[(0.6, 0.6), (1.1, 0.6)]),
            Draw::Line(&[(-1.1, 0.0), (-0.6, 0.0)]),
            Draw::Line(&[(-0.3, 0.0), (0.2, 0.0)]),
            Draw::Line(&[(0.5, 0.0), (3.0, 0.0)]),
            Draw::Line(&[(-1.1, -0.6), (-0.5, -0.6)]),
            Draw::Line(&[(-0.2, -0.6), (0.3, -0.6)]),
            Draw::Line(&[(0.6, -0.6), (1.1, -0.6)]),
            Draw::Line(&[(-3.0, 1.0), (-1.9, 1.0), (-1.4, 0.6)]),
        ],
    },
    GallerySymbol {
        id: "opto_bjt4",
        title: "Optocoupler, 4 terminals",
        terminals: &[(-3, -2), (-3, 2), (3, -2), (3, 2)],
        shapes: &[
            Draw::Line(&[
                (-2.0, -2.5),
                (2.0, -2.5),
                (2.0, 2.5),
                (-2.0, 2.5),
                (-2.0, -2.5),
            ]),
            Draw::Line(&[(-3.0, -2.0), (-1.0, -2.0), (-1.0, -0.5)]),
            Draw::Line(&[(-3.0, 2.0), (-1.0, 2.0), (-1.0, 0.5)]),
            Draw::Fill(&[(-1.5, -0.5), (-0.5, -0.5), (-1.0, 0.5)]),
            Draw::Line(&[(-1.5, 0.5), (-0.5, 0.5)]),
            Draw::Line(&[(-0.4, -0.3), (0.2, -0.3)]),
            Draw::Fill(&[(0.4, -0.3), (0.1, -0.5), (0.1, -0.1)]),
            Draw::Line(&[(-0.4, 0.3), (0.2, 0.3)]),
            Draw::Fill(&[(0.4, 0.3), (0.1, 0.1), (0.1, 0.5)]),
            Draw::Line(&[(0.8, -0.8), (0.8, 0.8)]),
            Draw::Line(&[(0.8, -0.4), (1.5, -1.2), (1.5, -2.0), (3.0, -2.0)]),
            Draw::Line(&[(0.8, 0.4), (1.5, 1.2), (1.5, 2.0), (3.0, 2.0)]),
            Draw::Fill(&[(1.5, 1.2), (0.9, 1.0), (1.3, 0.6)]),
        ],
    },
    GallerySymbol {
        id: "opto_bjt5",
        title: "Optocoupler, 5 terminals",
        terminals: &[(-3, -2), (-3, 2), (3, -2), (3, 2), (1, -3)],
        shapes: &[
            Draw::Line(&[
                (-2.0, -2.5),
                (2.0, -2.5),
                (2.0, 2.5),
                (-2.0, 2.5),
                (-2.0, -2.5),
            ]),
            Draw::Line(&[(-3.0, -2.0), (-1.0, -2.0), (-1.0, -0.5)]),
            Draw::Line(&[(-3.0, 2.0), (-1.0, 2.0), (-1.0, 0.5)]),
            Draw::Fill(&[(-1.5, -0.5), (-0.5, -0.5), (-1.0, 0.5)]),
            Draw::Line(&[(-1.5, 0.5), (-0.5, 0.5)]),
            Draw::Line(&[(-0.4, -0.3), (0.2, -0.3)]),
            Draw::Fill(&[(0.4, -0.3), (0.1, -0.5), (0.1, -0.1)]),
            Draw::Line(&[(-0.4, 0.3), (0.2, 0.3)]),
            Draw::Fill(&[(0.4, 0.3), (0.1, 0.1), (0.1, 0.5)]),
            Draw::Line(&[(0.8, -0.8), (0.8, 0.8)]),
            Draw::Line(&[(0.8, -0.4), (1.5, -1.2), (1.5, -2.0), (3.0, -2.0)]),
            Draw::Line(&[(0.8, 0.4), (1.5, 1.2), (1.5, 2.0), (3.0, 2.0)]),
            Draw::Fill(&[(1.5, 1.2), (0.9, 1.0), (1.3, 0.6)]),
            Draw::Line(&[(1.0, -3.0), (1.0, 0.0), (0.8, 0.0)]),
        ],
    },
];
