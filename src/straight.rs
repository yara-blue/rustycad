use crate::{AnchoredWall, ConnectedWall, FixedWall};


pub struct StraightWall;

impl StraightWall {
    pub fn new() -> Self {
        Self
    }
    pub fn length(self, len: usize) -> Self {
        self
    }

    pub fn width(self, width: usize) -> Self {
        self
    }

    pub fn height(self, height: usize) -> Self {
        self
    }
}

pub struct ConnectedStraightWall {}

impl ConnectedWall for ConnectedStraightWall {
    type Fixed = FixedStraightWall;

    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }

    fn at_relative_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }
}

pub struct AnchoredStraightWall {}

impl AnchoredWall for AnchoredStraightWall {
    type Fixed = FixedStraightWall;

    fn along(self, line: impl Into<crate::Line>) -> Self::Fixed {
        todo!()
    }
}

pub struct FixedStraightWall {}

impl FixedWall for FixedStraightWall {
    fn rear_left_edge(&self) -> crate::Edge {
        todo!()
    }

    fn rear_right_edge(&self) -> crate::Edge {
        todo!()
    }

    fn front_right_edge(&self) -> crate::Edge {
        todo!()
    }

    fn front_left_edge(&self) -> crate::Edge {
        todo!()
    }

    fn left_connects_with(self, edge: crate::Edge) -> Self {
        todo!()
    }

    fn right_connects_with(self, edge: crate::Edge) -> Self {
        todo!()
    }

    fn scad_code(&self) -> String {
        todo!()
    }
}
