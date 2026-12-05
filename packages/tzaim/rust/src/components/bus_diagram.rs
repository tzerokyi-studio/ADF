use egui::{Pos2, Rect, pos2, vec2};

pub const MIN_WIDTH: f32 = 300.0;
const SIDE: f32 = 24.0;
const RAIL_GAP: f32 = 24.0;
const NODE_HEIGHT: f32 = 30.0;
const ROW_PITCH: f32 = 62.0;
const FIRST_AXIS_TOP: f32 = 236.0;

pub type Segment = [Pos2; 2];
pub struct BusLayout {
    pub root: Rect,
    pub control: [Rect; 3],
    pub axes: Vec<Rect>,
    pub wires: Vec<Segment>,
    pub junctions: Vec<Pos2>,
}
fn columns(width: f32) -> usize {
    (((width - 2.0 * SIDE - RAIL_GAP) / 92.0).floor() as usize).clamp(2, 6)
}
pub fn height(width: f32, count: usize) -> f32 {
    FIRST_AXIS_TOP + count.div_ceil(columns(width)) as f32 * ROW_PITCH + 12.0
}
pub fn layout(origin: Pos2, width: f32, count: usize) -> BusLayout {
    let width = width.max(MIN_WIDTH);
    let root = Rect::from_min_size(origin, vec2(width, height(width, count)));
    let center = root.center().x;
    let control = [30.0, 94.0, 158.0]
        .map(|y| Rect::from_center_size(pos2(center, origin.y + y), vec2(148.0, 38.0)));
    let mut wires = Vec::new();
    for pair in control.windows(2) {
        wires.push([pair[0].center_bottom(), pair[1].center_top()]);
    }
    let cols = columns(width);
    let grid_left = origin.x + SIDE + RAIL_GAP;
    let cell = (root.right() - SIDE - grid_left) / cols as f32;
    let rail_x = origin.x + SIDE;
    let mut axes = Vec::with_capacity(count);
    let mut junctions = Vec::new();
    if count > 0 {
        let start = pos2(rail_x, control[2].center().y);
        wires.push([control[2].left_center(), start]);
        let rows = count.div_ceil(cols);
        let last_y = origin.y + FIRST_AXIS_TOP + (rows - 1) as f32 * ROW_PITCH - 15.0;
        wires.push([start, pos2(rail_x, last_y)]);
        for row in 0..rows {
            let len = (count - row * cols).min(cols);
            let top = origin.y + FIRST_AXIS_TOP + row as f32 * ROW_PITCH;
            let branch_y = top - 15.0;
            let last_x = grid_left + (len as f32 - 0.5) * cell;
            wires.push([pos2(rail_x, branch_y), pos2(last_x, branch_y)]);
            junctions.push(pos2(rail_x, branch_y));
            for col in 0..len {
                let x = grid_left + (col as f32 + 0.5) * cell;
                let node = Rect::from_center_size(
                    pos2(x, top + NODE_HEIGHT * 0.5),
                    vec2((cell - 12.0).min(112.0), NODE_HEIGHT),
                );
                let port = pos2(x, branch_y);
                wires.push([port, node.center_top()]);
                if col + 1 < len {
                    junctions.push(port);
                }
                axes.push(node);
            }
        }
    }
    BusLayout {
        root,
        control,
        axes,
        wires,
        junctions,
    }
}

pub fn crosses_interior(segment: Segment, node: Rect) -> bool {
    let [a, b] = segment;
    let low = a.min(b);
    let high = a.max(b);
    if (a.x - b.x).abs() < 0.01 {
        a.x > node.left() && a.x < node.right() && high.y > node.top() && low.y < node.bottom()
    } else if (a.y - b.y).abs() < 0.01 {
        a.y > node.top() && a.y < node.bottom() && high.x > node.left() && low.x < node.right()
    } else {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_wires_stay_outside_all_node_interiors() {
        for width in [300.0, 360.0, 512.0, 780.0, 1200.0] {
            for count in [0, 1, 5, 12, 18, 37] {
                let l = layout(pos2(17.0, 23.0), width, count);
                assert_eq!(l.axes.len(), count);
                for node in l.control.iter().chain(l.axes.iter()) {
                    assert!(l.root.contains(node.min) && l.root.contains(node.max));
                    for &wire in &l.wires {
                        assert!(
                            !crosses_interior(wire, *node),
                            "wire {wire:?} crosses {node:?}"
                        );
                    }
                }
                for node in &l.axes {
                    assert!(l.wires.iter().any(|w| w[1] == node.center_top()));
                }
            }
        }
    }
}
