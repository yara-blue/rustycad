use std::marker::PhantomData;

use crate::{AnchoredWall, ConnectedWall, Edge, FixedWall, FloatingWall, No, Pos, Yes};

enum Length {
    /// The shortest length you could measure the wall as.
    /// This is usually the inside length
    Shortest(usize),
    /// The longest length you could measure the wall as.
    /// This is usually the outside length
    Longest(usize),
}

pub struct StraightWall<LenSet = Yes, WidthSet = Yes, HeightSet = Yes> {
    // mm
    length: Length,
    // mm
    width: usize,
    // mm
    height: usize,

    phantom_len_set: PhantomData<LenSet>,
    phantom_width_set: PhantomData<WidthSet>,
    phantom_height_set: PhantomData<HeightSet>,
}


impl StraightWall<No, No, No> {
    pub fn new() -> StraightWall<No, No, No> {
        StraightWall {
            length: Length::Longest(1000),
            width: 1000,
            height: 1000,

            phantom_len_set: PhantomData,
            phantom_width_set: PhantomData,
            phantom_height_set: PhantomData,
        }
    }
}

impl<LenSet, WidthSet, HeightSet> StraightWall<LenSet, WidthSet, HeightSet> {
    pub fn short_side(self, length: usize) -> StraightWall<Yes, WidthSet, HeightSet> {
        StraightWall::<Yes, WidthSet, HeightSet> {
            length: Length::Shortest(length),
            ..unsafe { std::mem::transmute(self) }
        }
    }

    pub fn long_side(self, length: usize) -> StraightWall<Yes, WidthSet, HeightSet> {
        StraightWall::<Yes, WidthSet, HeightSet> {
            length: Length::Longest(length),
            ..unsafe { std::mem::transmute(self) }
        }
    }

    pub fn width(self, width: usize) -> StraightWall<LenSet, Yes, HeightSet> {
        StraightWall::<LenSet, Yes, HeightSet> {
            width: width,
            ..unsafe { std::mem::transmute(self) }
        }
    }

    pub fn height(self, height: usize) -> StraightWall<LenSet, WidthSet, Yes> {
        StraightWall::<LenSet, WidthSet, Yes> {
            height: height,
            ..unsafe { std::mem::transmute(self) }
        }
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

    fn connects_with(self, wall: &(impl FixedWall + Clone + 'static)) -> Self::Connected {
        Self::Connected {
            dimensions: self,
            connected_to: Box::new(wall.clone()),
        }
    }
}

pub struct ConnectedStraightWall {
    dimensions: StraightWall<Yes, Yes, Yes>,
    connected_to: Box<dyn FixedWall>,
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
