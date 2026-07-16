use crate::{AnchoredWall, ConnectedWall, Edge, FixedWall, FloatingWall, Line, Pos};

impl<const N: usize, T: FloatingWall> FloatingWall for [T; N] {
    type Connected = [T::Connected; N];
    type Anchored = [T::Anchored; N];

    fn front_left_bottom_at(self, pos: Pos) -> Self::Anchored {
        todo!()
    }

    fn left_connects_with(self, edge: Edge) -> Self::Connected {
        todo!()
    }

    fn right_connects_with(self, edge: Edge) -> Self::Connected {
        todo!()
    }

    fn rear_right_bottom_at(self, pos: Pos) -> Self::Anchored {
        todo!()
    }
}

impl<const N: usize, T: ConnectedWall> ConnectedWall for [T; N] {
    type Fixed = [T::Fixed; N];

    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }

    fn at_relative_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }
}

impl<const N: usize, T: AnchoredWall> AnchoredWall for [T; N] {
    type Fixed = [T::Fixed; N];

    fn along(self, line: impl Into<Line>) -> Self::Fixed {
        todo!()
    }
}

impl<const N: usize, T: FixedWall> FixedWall for [T; N] {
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
}
