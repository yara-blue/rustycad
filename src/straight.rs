use crate::{AnchoredWall, ConnectedWall, Edge, FixedWall, FloatingWall, Pos};

pub struct StraightWall {
    // mm
    length: usize,
    // mm
    width: usize,
    // mm
    height: usize,
}

impl StraightWall {
    pub fn new() -> Self {
        Self {
            length: 1000,
            width: 1000,
            height: 1000,
        }
    }
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    pub fn width(mut self, width: usize) -> Self {
        self.width = width;
        self
    }

    pub fn height(mut self, height: usize) -> Self {
        self.height = height;
        self
    }
}

impl FloatingWall for StraightWall {
    type Connected = ConnectedStraightWall;
    type Anchored = AnchoredStraightWall;

    fn front_left_bottom_at(self, pos: Pos) -> Self::Anchored {
        Self::Anchored {
            dimensions: self,
            anchor_pos: pos,
            anchor_point: AnchorPoint::FrontLeftBottom,
        }
    }

    fn rear_right_bottom_at(self, pos: Pos) -> Self::Anchored {
        todo!()
    }

    fn left_connects_with(self, edge: Edge) -> Self::Connected {
        Self::Connected {
            dimensions: self,
            connected_side: ConnectedSide::Left,
            connected_to: edge,
        }
    }

    fn right_connects_with(self, edge: Edge) -> Self::Connected {
        todo!()
    }
}

pub struct ConnectedStraightWall {
    dimensions: StraightWall,
    connected_side: ConnectedSide,
    connected_to: Edge,
}

enum ConnectedSide {
    Left,
    Right,
}

impl ConnectedWall for ConnectedStraightWall {
    type Fixed = FixedStraightWall;

    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }

    fn at_relative_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }
}

enum AnchorPoint {
    RearRightBottom,
    FrontLeftBottom,
}

pub struct AnchoredStraightWall {
    dimensions: StraightWall,
    anchor_pos: Pos,
    anchor_point: AnchorPoint,
}

impl AnchoredWall for AnchoredStraightWall {
    type Fixed = FixedStraightWall;

    fn along(self, line: impl Into<crate::Line>) -> Self::Fixed {
        Self::Fixed {
            dimensions: self.dimensions,
            pos: todo!(),
            orientation: todo!(),
        }
    }
}

struct Orientation {
    // todo!()
}

pub struct FixedStraightWall {
    dimensions: StraightWall,
    pos: Pos,
    orientation: Orientation,
}

impl FixedWall for FixedStraightWall {
    fn rear_left_edge(&self) -> Edge {
        todo!()
    }

    fn rear_right_edge(&self) -> Edge {
        todo!()
    }

    fn front_right_edge(&self) -> Edge {
        todo!()
    }

    fn front_left_edge(&self) -> Edge {
        todo!()
    }

    fn left_connects_with(self, edge: Edge) -> Self {
        todo!()
    }

    fn right_connects_with(self, edge: Edge) -> Self {
        todo!()
    }

    fn scad_code(&self) -> String {
        todo!()
    }
}
