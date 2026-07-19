use crate::{Edge, FixedWall};

pub trait ListOfFixed {
    /// number of sources in the "list"
    fn len(&self) -> usize;

    fn rear_left_edge(&self, idx: usize) -> Edge;
    fn rear_right_edge(&self, idx: usize) -> Edge;
    fn front_right_edge(&self, idx: usize) -> Edge;
    fn front_left_edge(&self, idx: usize) -> Edge;

    fn left_connects_with(self, idx: usize, edge: Edge) -> Self;
    fn right_connects_with(self, idx: usize, edge: Edge) -> Self;

    fn scad_code(&self, idx: usize) -> String;
}

impl<const N: usize, S: FixedWall> ListOfFixed for [S; N] {
    fn len(&self) -> usize {
        N
    }

    fn rear_left_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn rear_right_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn front_right_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn front_left_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn left_connects_with(self, idx: usize, edge: Edge) -> Self {
        todo!()
    }

    fn right_connects_with(self, idx: usize, edge: Edge) -> Self {
        todo!()
    }

    fn scad_code(&self, idx: usize) -> String {
        todo!()
    }
}

impl<W: FixedWall> ListOfFixed for Vec<W> {
    fn len(&self) -> usize {
        self.len()
    }

    fn rear_left_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn rear_right_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn front_right_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn front_left_edge(&self, idx: usize) -> Edge {
        todo!()
    }

    fn left_connects_with(self, idx: usize, edge: Edge) -> Self {
        todo!()
    }

    fn right_connects_with(self, idx: usize, edge: Edge) -> Self {
        todo!()
    }

    fn scad_code(&self, idx: usize) -> String {
        self[idx].scad_code()
    }
}

macro_rules! tuple_impl {
    ($len:literal; $($generics:ident),+; $($count:tt),*) => {

        impl<$($generics),+> ListOfFixed
            for ($($generics),+)
        where
            $($generics: crate::FixedWall),+
        {
            fn len(&self) -> usize {
                $len
            }

            fn rear_left_edge(&self, idx: usize) -> Edge {
                todo!()
            }

            fn rear_right_edge(&self, idx: usize) -> Edge {
                todo!()
            }

            fn front_right_edge(&self, idx: usize) -> Edge {
                todo!()
            }

            fn front_left_edge(&self, idx: usize) -> Edge {
                todo!()
            }

            fn left_connects_with(self, idx: usize, edge: Edge) -> Self {
                todo!()
            }

            fn right_connects_with(self, idx: usize, edge: Edge) -> Self {
                todo!()
            }

            fn scad_code(&self, idx: usize) -> String {
                match idx {
                    $($count => self.$count.scad_code(),)*
                    _ => unreachable!(),
                }
            }
        } // impl trait
    } // transcriber
} // macro rules

tuple_impl! {2; W1,W2; 0,1}
tuple_impl! {3; W1,W2,W3; 0,1,2}
tuple_impl! {4; W1,W2,W3,W4; 0,1,2,3}
tuple_impl! {5; W1,W2,W3,W4,W5; 0,1,2,3,4}
tuple_impl! {6; W1,W2,W3,W4,W5,W6; 0,1,2,3,4,5}
tuple_impl! {7; W1,W2,W3,W4,W5,W6,W7; 0,1,2,3,4,5,6}
tuple_impl! {8; W1,W2,W3,W4,W5,W6,W7,W8; 0,1,2,3,4,5,6,7}
tuple_impl! {9; W1,W2,W3,W4,W5,W6,W7,W8,W9; 0,1,2,3,4,5,6,7,8}
tuple_impl! {10; W1,W2,W3,W4,W5,W6,W7,W8,W9,W10; 0,1,2,3,4,5,6,7,8,9}
tuple_impl! {11; W1,W2,W3,W4,W5,W6,W7,W8,W9,W10,W11; 0,1,2,3,4,5,6,7,8,9,10}
tuple_impl! {12; W1,W2,W3,W4,W5,W6,W7,W8,W9,W10,W11,W12; 0,1,2,3,4,5,6,7,8,9,10,11}
