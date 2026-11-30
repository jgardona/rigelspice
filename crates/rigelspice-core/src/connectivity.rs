//! Electrical connectivity: which terminals, wires and labels form one node (research R7).

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::geometry::{GridPoint, Segment};
use crate::schematic::{ComponentId, ComponentKind, Schematic};

/// Two different node labels on one net (a netlist generation error).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelConflict {
    /// The distinct names found on the net (sorted). `0` stands for ground.
    pub names: Vec<String>,
    /// The smallest grid point of the net, to locate it.
    pub at: GridPoint,
}

/// One electrical node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Net {
    /// Netlist name: `0` for ground, a label name, or a generated `nNNN` name.
    pub name: String,
    /// `true` for the ground net.
    pub is_ground: bool,
    /// `true` when the name was made up because the net has no label; `false` for ground and
    /// labeled nets.
    pub generated: bool,
    /// Every grid point of the net (sorted).
    pub points: Vec<GridPoint>,
    /// Terminals on the net as (component, terminal index).
    pub terminals: Vec<(ComponentId, usize)>,
}

/// The nets of a schematic.
#[derive(Clone, Debug, Default)]
pub struct Connectivity {
    /// Nets that contain at least one terminal or label, sorted by their smallest point.
    pub nets: Vec<Net>,
    /// Net index of every terminal.
    pub terminal_net: HashMap<(ComponentId, usize), usize>,
    /// Nets with more than one distinct label name.
    pub conflicts: Vec<LabelConflict>,
    point_net: HashMap<GridPoint, usize>,
}

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new() -> Self {
        Self { parent: Vec::new() }
    }
    fn add(&mut self) -> usize {
        self.parent.push(self.parent.len());
        self.parent.len() - 1
    }
    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[ra.max(rb)] = ra.min(rb);
        }
    }
}

impl Connectivity {
    /// Builds the nets of `s`.
    ///
    /// Rules: points that coincide are connected; every point of a wire is connected to the rest
    /// of that wire; a terminal, label anchor, junction or wire end lying on a wire (end points
    /// included) connects to it, which gives T-junctions; two wires crossing at a point interior
    /// to both are not connected unless a junction sits there (FR-018); labels with the same name
    /// (ignoring case) are connected; ground terminals make their net `0`.
    ///
    /// Unlabeled nets are named `n001`, `n002`, … in order of their smallest (y, x) point,
    /// skipping any name in `reserved` (compared ignoring case) and any label name. Label
    /// conflicts are reported in [`Connectivity::conflicts`]; the first name in sorted order is
    /// used for such a net.
    pub fn build(s: &Schematic, reserved: &HashSet<String>) -> Connectivity {
        let mut uf = UnionFind::new();
        let mut index: HashMap<GridPoint, usize> = HashMap::new();
        let mut node = |uf: &mut UnionFind, p: GridPoint| -> usize {
            *index.entry(p).or_insert_with(|| uf.add())
        };

        // Wires: all vertices of a wire are one net.
        let mut segments: Vec<(usize, Segment)> = Vec::new();
        for w in &s.wires {
            let first = node(&mut uf, w.points()[0]);
            for &p in w.points() {
                let n = node(&mut uf, p);
                uf.union(first, n);
            }
            for seg in w.segments() {
                segments.push((first, seg));
            }
        }

        // Points that attach to wires anywhere along them.
        let mut attach_points: Vec<GridPoint> = Vec::new();
        let mut terminal_points: Vec<(ComponentId, usize, GridPoint, bool)> = Vec::new();
        for c in &s.components {
            let ground = c.kind() == ComponentKind::Ground;
            for (i, p) in c.terminal_points().into_iter().enumerate() {
                node(&mut uf, p);
                attach_points.push(p);
                terminal_points.push((c.id, i, p, ground));
            }
        }
        for l in &s.labels {
            node(&mut uf, l.anchor);
            attach_points.push(l.anchor);
        }
        for &j in &s.junctions {
            node(&mut uf, j);
            attach_points.push(j);
        }
        for w in &s.wires {
            let (a, b) = w.ends();
            attach_points.push(a);
            attach_points.push(b);
        }
        for &p in &attach_points {
            let pn = node(&mut uf, p);
            for (wn, seg) in &segments {
                if seg.contains(p) {
                    uf.union(pn, *wn);
                }
            }
        }

        // Labels with equal names are one net.
        let mut first_label: HashMap<String, usize> = HashMap::new();
        for l in &s.labels {
            let n = node(&mut uf, l.anchor);
            let key = l.name.as_str().to_ascii_lowercase();
            match first_label.get(&key) {
                Some(&other) => uf.union(n, other),
                None => {
                    first_label.insert(key, n);
                }
            }
        }

        // Group points by root.
        let mut groups: BTreeMap<usize, Vec<GridPoint>> = BTreeMap::new();
        let points: Vec<GridPoint> = index.keys().copied().collect();
        for p in points {
            let root = uf.find(index[&p]);
            groups.entry(root).or_default().push(p);
        }

        // Collect per-group facts.
        struct Group {
            points: Vec<GridPoint>,
            terminals: Vec<(ComponentId, usize)>,
            ground: bool,
            labels: Vec<String>,
        }
        let mut by_root: HashMap<usize, Group> = HashMap::new();
        for (root, mut pts) in groups {
            pts.sort_by_key(|p| (p.y, p.x));
            by_root.insert(
                root,
                Group {
                    points: pts,
                    terminals: Vec::new(),
                    ground: false,
                    labels: Vec::new(),
                },
            );
        }
        for (cid, i, p, ground) in &terminal_points {
            let root = uf.find(index[p]);
            if let Some(g) = by_root.get_mut(&root) {
                g.terminals.push((*cid, *i));
                g.ground |= *ground;
            }
        }
        for l in &s.labels {
            let root = uf.find(index[&l.anchor]);
            if let Some(g) = by_root.get_mut(&root) {
                let name = l.name.as_str().to_owned();
                if !g.labels.iter().any(|x| x.eq_ignore_ascii_case(&name)) {
                    g.labels.push(name);
                }
            }
        }

        let mut groups: Vec<(usize, Group)> = by_root
            .into_iter()
            .filter(|(_, g)| !g.terminals.is_empty() || !g.labels.is_empty())
            .collect();
        groups.sort_by_key(|(_, g)| (g.points[0].y, g.points[0].x));

        let mut taken: HashSet<String> = reserved.iter().map(|r| r.to_ascii_lowercase()).collect();
        for l in &s.labels {
            taken.insert(l.name.as_str().to_ascii_lowercase());
        }
        let mut counter = 0u32;
        let mut next_name = |taken: &mut HashSet<String>| loop {
            counter += 1;
            let name = format!("n{counter:03}");
            if taken.insert(name.clone()) {
                return name;
            }
        };

        let mut conn = Connectivity::default();
        for (root, mut g) in groups {
            g.labels.sort();
            let mut names = g.labels.clone();
            if g.ground {
                names.insert(0, "0".to_owned());
            }
            if names.len() > 1 {
                conn.conflicts.push(LabelConflict {
                    names: names.clone(),
                    at: g.points[0],
                });
            }
            let (name, is_ground, generated) = if g.ground {
                ("0".to_owned(), true, false)
            } else if let Some(label) = g.labels.first() {
                (label.clone(), false, false)
            } else {
                (next_name(&mut taken), false, true)
            };
            let net_index = conn.nets.len();
            for &t in &g.terminals {
                conn.terminal_net.insert(t, net_index);
            }
            for &p in &g.points {
                conn.point_net.insert(p, net_index);
            }
            let _ = root;
            conn.nets.push(Net {
                name,
                is_ground,
                generated,
                points: g.points,
                terminals: g.terminals,
            });
        }
        conn
    }

    /// Returns the net index of a point, if it belongs to a net with a terminal or label.
    pub fn net_of_point(&self, p: GridPoint) -> Option<usize> {
        self.point_net.get(&p).copied()
    }

    /// Returns the net name of a terminal.
    pub fn terminal_name(&self, component: ComponentId, terminal: usize) -> Option<&str> {
        self.terminal_net
            .get(&(component, terminal))
            .map(|&i| self.nets[i].name.as_str())
    }

    /// Returns the net of a terminal.
    pub fn terminal_net(&self, component: ComponentId, terminal: usize) -> Option<&Net> {
        self.terminal_net
            .get(&(component, terminal))
            .map(|&i| &self.nets[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Orientation;
    use crate::schematic::edit::{add_junction, add_label, add_wire, place_component};
    use crate::schematic::{NodeName, Schematic};

    fn p(x: i32, y: i32) -> GridPoint {
        GridPoint::new(x, y)
    }

    fn build(s: &Schematic) -> Connectivity {
        Connectivity::build(s, &HashSet::new())
    }

    #[test]
    fn wire_connects_two_terminals() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(10, 0),
            Orientation::default(),
        );
        add_wire(&mut s, &[p(2, 0), p(8, 0)]).unwrap();
        let c = build(&s);
        assert_eq!(c.terminal_name(r1, 1), c.terminal_name(r2, 0));
        assert_ne!(c.terminal_name(r1, 0), c.terminal_name(r1, 1));
    }

    #[test]
    fn t_junction_connects() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(20, 0),
            Orientation::default(),
        );
        add_wire(&mut s, &[p(-2, 5), p(18, 5)]).unwrap();
        // Ends on the interior of the horizontal wire.
        add_wire(&mut s, &[p(-2, 0), p(-2, 5)]).unwrap();
        add_wire(&mut s, &[p(18, 0), p(18, 5)]).unwrap();
        let c = build(&s);
        assert_eq!(c.terminal_name(r1, 0), c.terminal_name(r2, 0));
    }

    #[test]
    fn crossing_without_junction_does_not_connect() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 10),
            Orientation::default(),
        );
        // Horizontal wire from r1.n going right; vertical wire from r2.p going up through it.
        add_wire(&mut s, &[p(2, 0), p(10, 0)]).unwrap();
        add_wire(&mut s, &[p(-2, 10), p(-2, 12), p(6, 12), p(6, -4)]).unwrap();
        let c = build(&s);
        assert_ne!(c.terminal_name(r1, 1), c.terminal_name(r2, 0));
        add_junction(&mut s, p(6, 0));
        let c = build(&s);
        assert_eq!(c.terminal_name(r1, 1), c.terminal_name(r2, 0));
    }

    #[test]
    fn ground_and_labels() {
        let mut s = Schematic::default();
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        place_component(
            &mut s,
            ComponentKind::Ground,
            p(2, 0),
            Orientation::default(),
        );
        add_label(&mut s, p(-2, 0), NodeName::new("out").unwrap());
        let c = build(&s);
        assert_eq!(c.terminal_name(r, 1), Some("0"));
        assert!(c.terminal_net(r, 1).unwrap().is_ground);
        assert_eq!(c.terminal_name(r, 0), Some("out"));
        assert!(c.conflicts.is_empty());
    }

    #[test]
    fn same_label_name_connects_ignoring_case() {
        let mut s = Schematic::default();
        let r1 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let r2 = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(20, 20),
            Orientation::default(),
        );
        add_label(&mut s, p(2, 0), NodeName::new("mid").unwrap());
        add_label(&mut s, p(18, 20), NodeName::new("MID").unwrap());
        let c = build(&s);
        assert_eq!(
            c.terminal_net(r1, 1).map(|n| &n.points),
            c.terminal_net(r2, 0).map(|n| &n.points)
        );
    }

    #[test]
    fn conflicting_labels_are_reported() {
        let mut s = Schematic::default();
        place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        add_label(&mut s, p(2, 0), NodeName::new("a").unwrap());
        add_label(&mut s, p(2, 0), NodeName::new("b").unwrap());
        let c = build(&s);
        assert_eq!(c.conflicts.len(), 1);
        assert_eq!(c.conflicts[0].names, vec!["a".to_owned(), "b".to_owned()]);
    }

    #[test]
    fn generated_names_are_ordered_and_skip_reserved() {
        let mut s = Schematic::default();
        let lower = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 10),
            Orientation::default(),
        );
        let upper = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let c = build(&s);
        assert_eq!(c.terminal_name(upper, 0), Some("n001"));
        assert_eq!(c.terminal_name(upper, 1), Some("n002"));
        assert_eq!(c.terminal_name(lower, 0), Some("n003"));
        let reserved: HashSet<String> = ["N001".to_owned()].into();
        let c = Connectivity::build(&s, &reserved);
        assert_eq!(c.terminal_name(upper, 0), Some("n002"));
    }

    #[test]
    fn unconnected_terminals_get_their_own_net() {
        let mut s = Schematic::default();
        let r = place_component(
            &mut s,
            ComponentKind::Resistor,
            p(0, 0),
            Orientation::default(),
        );
        let c = build(&s);
        assert_eq!(c.terminal_net(r, 0).unwrap().terminals.len(), 1);
        assert_ne!(c.terminal_name(r, 0), c.terminal_name(r, 1));
    }

    #[test]
    fn only_a_net_without_a_label_has_a_generated_name() {
        let mut s = Schematic::default();
        let kind = ComponentKind::Resistor;
        place_component(&mut s, kind, p(0, 0), Orientation::default());
        let r2 = place_component(&mut s, kind, p(10, 0), Orientation::default());
        add_label(&mut s, p(-2, 0), NodeName::new("n001").unwrap());
        let right = s.component(r2).unwrap().terminal_points()[1];
        place_component(&mut s, ComponentKind::Ground, right, Orientation::default());
        let nets = build(&s).nets;
        let kinds: Vec<(&str, bool, bool)> = nets
            .iter()
            .map(|n| (n.name.as_str(), n.is_ground, n.generated))
            .collect();
        // A label keeps its name even when it looks like a generated one.
        assert!(kinds.contains(&("n001", false, false)), "{kinds:?}");
        assert!(kinds.contains(&("0", true, false)), "{kinds:?}");
        assert!(kinds.contains(&("n002", false, true)), "{kinds:?}");
        assert!(kinds.contains(&("n003", false, true)), "{kinds:?}");
        assert_eq!(kinds.len(), 4, "{kinds:?}");
    }
}
