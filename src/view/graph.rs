//! Draws a graph in layers as inline SVG, so that every line leads downwards.

use std::fmt::Write;

use super::html::escape;
use super::visible;

pub(super) struct Node {
    /// What it is, in small print.
    pub kind: String,
    pub name: String,
    pub text: String,
    pub class: &'static str,
    /// The anchor it leads to.
    pub link: Option<String>,
}

/// `from` is always less than `to`, so there are no circles.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Edge {
    pub from: usize,
    pub to: usize,
    pub class: &'static str,
}

/// How many characters fit on one line of a node.
const COLUMNS: usize = 30;
/// An upper estimate of the width of a character, as fonts differ.
const CHARACTER: f64 = 7.8;
const LINE: f64 = 17.0;
const PADDING: f64 = 10.0;
/// Between neighbours, and between layers.
const GAP: f64 = 24.0;
const DROP: f64 = 44.0;
const MARGIN: f64 = 6.0;

/// A node, or the place where a long edge passes through a layer.
struct Cell {
    lines: Vec<String>,
    layer: usize,
    x: f64,
    width: f64,
    height: f64,
    above: Vec<usize>,
    below: Vec<usize>,
}

impl Cell {
    fn centre(&self) -> f64 {
        self.x + self.width / 2.0
    }
}

fn real(n: usize) -> f64 {
    u32::try_from(n).map_or(f64::MAX, f64::from)
}

/// `label` is HTML. The last node comes below all others.
pub(super) fn draw(label: &str, nodes: &[Node], edges: &[Edge]) -> String {
    let layers = layers(nodes.len(), edges);
    let mut cells: Vec<Cell> = nodes
        .iter()
        .zip(&layers)
        .map(|(node, layer)| cell(node, *layer))
        .collect();
    let mut routes = vec![];
    for edge in edges {
        let mut route = vec![edge.from];
        for layer in layers[edge.from] + 1..layers[edge.to] {
            route.push(cells.len());
            cells.push(Cell {
                lines: vec![],
                layer,
                x: 0.0,
                width: 0.0,
                height: 0.0,
                above: vec![],
                below: vec![],
            });
        }
        route.push(edge.to);
        for pair in route.windows(2) {
            cells[pair[0]].below.push(pair[1]);
            cells[pair[1]].above.push(pair[0]);
        }
        routes.push(route);
    }

    let mut rows = vec![vec![]; layers.iter().max().map_or(0, |last| last + 1)];
    for (n, cell) in cells.iter().enumerate() {
        rows[cell.layer].push(n);
    }
    arrange(&mut rows, &cells);
    place(&rows, &mut cells);

    let mut tops = vec![];
    let mut y = MARGIN;
    for row in &rows {
        let height = row.iter().map(|n| cells[*n].height).fold(0.0, f64::max);
        tops.push((y, y + height));
        y += height + DROP;
    }
    let width = cells.iter().map(|c| c.x + c.width).fold(0.0, f64::max) + MARGIN;
    let height = y - DROP + MARGIN;
    let mut svg = format!(
        "<svg role=\"group\" aria-label=\"{label}\" width=\"{width:.0}\" height=\"{height:.0}\" \
         viewBox=\"0 0 {width:.0} {height:.0}\">\n"
    );
    for (edge, route) in edges.iter().zip(&routes) {
        svg += &line(edge, route, &cells, &tops);
    }
    for (node, cell) in nodes.iter().zip(&cells) {
        svg += &shape(node, cell, tops[cell.layer].0);
    }
    svg + "</svg>\n"
}

fn cell(node: &Node, layer: usize) -> Cell {
    let mut lines = wrap(&node.kind);
    lines.extend(wrap(&node.name));
    lines.extend(wrap(&node.text));
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    Cell {
        layer,
        x: 0.0,
        width: real(longest) * CHARACTER + 2.0 * PADDING,
        height: real(lines.len()) * LINE + 2.0 * PADDING,
        lines,
        above: vec![],
        below: vec![],
    }
}

fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut used = COLUMNS;
    for word in visible(text).split_whitespace() {
        let characters: Vec<char> = word.chars().collect();
        for (i, part) in characters.chunks(COLUMNS).enumerate() {
            match lines.last_mut() {
                Some(line) if i == 0 && used + 1 + part.len() <= COLUMNS => {
                    line.push(' ');
                    line.extend(part);
                    used += 1 + part.len();
                }
                _ => {
                    lines.push(part.iter().collect());
                    used = part.len();
                }
            }
        }
    }
    lines
}

/// Puts each node just above the first that it leads to.
fn layers(count: usize, edges: &[Edge]) -> Vec<usize> {
    let mut layers = vec![0; count];
    for n in 0..count {
        let before = edges.iter().filter(|e| e.to == n);
        layers[n] = before.map(|e| layers[e.from] + 1).max().unwrap_or(0);
    }
    if let Some((last, others)) = layers.split_last_mut() {
        *last = others.iter().max().map_or(0, |lowest| lowest + 1);
    }
    for n in (0..count).rev() {
        let after = edges.iter().filter(|e| e.from == n);
        if let Some(next) = after.map(|e| layers[e.to]).min() {
            layers[n] = next - 1;
        }
    }
    layers
}

/// Orders each row by where its neighbours are, and keeps the order in which the fewest lines cross.
fn arrange(rows: &mut Vec<Vec<usize>>, cells: &[Cell]) {
    let mut best = (crossings(rows, cells), rows.clone());
    for round in 0..8 {
        let downwards = round % 2 == 0;
        for step in 1..rows.len() {
            let row = if downwards {
                step
            } else {
                rows.len() - 1 - step
            };
            let next = if downwards { row - 1 } else { row + 1 };
            let position = positions(&rows[next], cells.len());
            let mut keyed: Vec<_> = rows[row]
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let cell = &cells[*n];
                    let near = if downwards { &cell.above } else { &cell.below };
                    let sum: f64 = near.iter().map(|m| real(position[*m])).sum();
                    let key = if near.is_empty() {
                        real(i)
                    } else {
                        sum / real(near.len())
                    };
                    (key, *n)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            rows[row] = keyed.into_iter().map(|(_, n)| n).collect();
        }
        let found = crossings(rows, cells);
        if found < best.0 {
            best = (found, rows.clone());
        }
    }
    *rows = best.1;
}

fn positions(row: &[usize], count: usize) -> Vec<usize> {
    let mut position = vec![0; count];
    for (i, n) in row.iter().enumerate() {
        position[*n] = i;
    }
    position
}

fn crossings(rows: &[Vec<usize>], cells: &[Cell]) -> usize {
    let mut count = 0;
    for pair in rows.windows(2) {
        let below = positions(&pair[1], cells.len());
        let ends: Vec<Vec<usize>> = pair[0]
            .iter()
            .map(|n| cells[*n].below.iter().map(|m| below[*m]).collect())
            .collect();
        for (i, left) in ends.iter().enumerate() {
            for right in &ends[i + 1..] {
                for a in left {
                    count += right.iter().filter(|b| *b < a).count();
                }
            }
        }
    }
    count
}

/// Moves each cell towards its neighbours, as far as the others in its row allow.
fn place(rows: &[Vec<usize>], cells: &mut [Cell]) {
    for _ in 0..24 {
        for row in rows {
            let wanted: Vec<f64> = row
                .iter()
                .map(|n| {
                    let cell = &cells[*n];
                    let near: Vec<f64> = cell
                        .above
                        .iter()
                        .chain(&cell.below)
                        .map(|m| cells[*m].centre())
                        .collect();
                    if near.is_empty() {
                        cell.x
                    } else {
                        near.iter().sum::<f64>() / real(near.len()) - cell.width / 2.0
                    }
                })
                .collect();
            // Pushed to the right, and pushed to the left. Between two arrangements without
            // overlaps, halfway has none either.
            let mut right = wanted.clone();
            for i in 1..row.len() {
                right[i] = right[i].max(right[i - 1] + cells[row[i - 1]].width + GAP);
            }
            let mut left = wanted;
            for i in (1..row.len()).rev() {
                left[i - 1] = left[i - 1].min(left[i] - GAP - cells[row[i - 1]].width);
            }
            for (i, n) in row.iter().enumerate() {
                cells[*n].x = f64::midpoint(left[i], right[i]);
            }
        }
    }
    let first = cells.iter().map(|c| c.x).fold(f64::INFINITY, f64::min);
    for cell in cells {
        cell.x += MARGIN - first;
    }
}

fn line(edge: &Edge, route: &[usize], cells: &[Cell], tops: &[(f64, f64)]) -> String {
    let start = &cells[route[0]];
    let mut x = start.centre();
    let top = tops[start.layer].0;
    let mut path = format!("M{x:.1} {:.1}", top + start.height);
    for pair in route.windows(2) {
        let cell = &cells[pair[1]];
        let (from, to) = (tops[cells[pair[0]].layer].1, tops[cell.layer].0);
        let is_end = pair[1] == edge.to;
        let end = if is_end {
            port(cell, pair[0], cells)
        } else {
            cell.centre()
        };
        // The line stops inside the head of the arrow.
        let to = if is_end { to - 6.0 } else { to };
        let middle = f64::midpoint(from, to);
        let _ = write!(
            path,
            " L{x:.1} {from:.1} C{x:.1} {middle:.1} {end:.1} {middle:.1} {end:.1} {to:.1}"
        );
        x = end;
    }
    let y = tops[cells[edge.to].layer].0;
    format!(
        "<g class=\"edge {}\"><path d=\"{path}\"/><path class=\"head\" \
         d=\"M{x:.1} {y:.1} L{:.1} {:.1} L{:.1} {:.1} Z\"/></g>\n",
        edge.class,
        x - 4.5,
        y - 9.0,
        x + 4.5,
        y - 9.0
    )
}

/// Where the line from `from` meets the top of `cell`, so that lines arrive side by side.
fn port(cell: &Cell, from: usize, cells: &[Cell]) -> f64 {
    let mut above = cell.above.clone();
    above.sort_by(|a, b| cells[*a].centre().total_cmp(&cells[*b].centre()));
    let place = above.iter().position(|n| *n == from).unwrap_or(0);
    cell.x + cell.width * real(place + 1) / real(above.len() + 1)
}

fn shape(node: &Node, cell: &Cell, y: f64) -> String {
    let (kinds, names) = (wrap(&node.kind).len(), wrap(&node.name).len());
    let mut text = String::new();
    for (i, line) in cell.lines.iter().enumerate() {
        let class = if i < kinds {
            "kind"
        } else if i < kinds + names {
            "name"
        } else {
            "formula"
        };
        let _ = write!(
            text,
            "<text class=\"{class}\" x=\"{:.1}\" y=\"{:.1}\">{}</text>",
            cell.x + PADDING,
            y + PADDING + LINE * real(i) + 12.0,
            escape(line)
        );
    }
    let shape = format!(
        "<g class=\"node {}\"><rect x=\"{:.1}\" y=\"{y:.1}\" width=\"{:.1}\" height=\"{:.1}\" \
         rx=\"5\"/>{text}</g>",
        node.class, cell.x, cell.width, cell.height
    );
    match &node.link {
        Some(anchor) => format!("<a href=\"#{anchor}\">{shape}</a>\n"),
        None => shape + "\n",
    }
}
