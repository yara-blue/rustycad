/// An assembly is a collection of fixed walls (need not be connected) that is 
/// conceptually treated as a single wall. That is we pretend it has two sides.

mod list_of_fixed;

use crate::assembly::list_of_fixed::ListOfFixed;
use crate::{AnchoredWall, ConnectedWall, Edge, FixedWall, FloatingWall, Line, Pos};

pub struct ConnectedAssembly<L: ListOfFixed>(L);
pub struct AnchoredAssembly<L: ListOfFixed>(L);
pub struct FixedAssembly<L: ListOfFixed>(L);

impl<L: ListOfFixed> FloatingWall for L {
    type Connected = ConnectedAssembly<L>;
    type Anchored = AnchoredAssembly<L>;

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

impl<L: ListOfFixed> ConnectedWall for ConnectedAssembly<L> {
    type Fixed = FixedAssembly<L>;

    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }

    fn at_relative_angle(self, degrees: f32) -> Self::Fixed {
        todo!()
    }
}

impl<L: ListOfFixed> AnchoredWall for AnchoredAssembly<L> {
    type Fixed = FixedAssembly<L>;

    fn along(self, line: impl Into<Line>) -> Self::Fixed {
        todo!()
    }
}

impl<L: ListOfFixed> FixedWall for FixedAssembly<L> {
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
        let mut res = String::new();
        for i in 0..self.0.len() {
            res += "\n";
            res += &self.0.scad_code(i);
        }

        res
    }
}
