#![allow(dead_code, unused_variables)]

// mod assembly;
mod straight;

use std::ops::Add;

pub use crate::straight::StraightWall;

pub struct No;
pub struct Yes;

pub struct Pos {
    x: f32,
    y: f32,
    z: f32,
}

impl Pos {
    pub const ORIGIN: Self = Self {
        x: 0.,
        y: 0.,
        z: 0.,
    };

    pub fn back(mut self, distance: usize) -> Self {
        self.y += distance as f32;
        self
    }
}

struct Shift {
    x: f32,
    y: f32,
    z: f32,
}

impl Shift {
    fn y(y: usize) -> Self {
        Self {
            x: 0.0,
            y: y as f32,
            z: 0.0,
        }
    }
}

struct Y(usize);

impl Add<Y> for Pos {
    type Output = Self;

    fn add(mut self, rhs: Y) -> Self::Output {
        self.y += rhs.0 as f32;
        self
    }
}

pub trait Cube {
    fn generate(&self) -> String;
}

impl Cube for StraightWall {
    fn generate(&self) -> String {
        // format!("cube([muur_fundament, length, hoogte]);")
        todo!()
    }
}

pub struct Edge(Line);

pub struct Line {
    start: Pos,
    end: Pos,
}

pub enum Axis {
    PosX,
    PosY,
    PosZ,
    NegX,
    NegY,
    NegZ,
}

impl FixedWall for Axis {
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

    fn left_connects_with(&mut self, edge: Edge) {
        todo!()
    }

    fn right_connects_with(&mut self, edge: Edge) {
        todo!()
    }

    fn scad_code(&self) -> String {
        todo!()
    }
}

impl From<Axis> for Line {
    fn from(axis: Axis) -> Self {
        match axis {
            Axis::PosX => todo!(),
            Axis::PosY => todo!(),
            Axis::PosZ => todo!(),
            Axis::NegX => todo!(),
            Axis::NegY => todo!(),
            Axis::NegZ => todo!(),
        }
    }
}

pub trait FloatingWall {
    type Connected: ConnectedWall;
    type Anchored: AnchoredWall;
    // TODO all the others (front/back, left/right, bottom/top)
    /// figures out whichever corner is closest to the
    /// front (-y) and left (-x) and bottom (-z) then moves the whole wall such that
    /// it attaches there
    fn front_left_bottom_at(self, pos: Pos) -> Self::Anchored;
    fn rear_right_bottom_at(self, pos: Pos) -> Self::Anchored;

    /// Connects to the end of what is passed in. 
    /// This defaults to the side that was not yet connected which is usually a good 
    /// guess however since a wall has two sides that might be wrong. 
    ///
    /// In that case use one of the methods provided by `Self::Connected` to 
    /// determine which side to connect to.
    fn connects_with(self, wall: &(impl FixedWall + Clone + 'static)) -> Self::Connected;
}

/// A wall with defined dimensions that has a corner anchored on some
/// point (usually the corner of another wall).
pub trait AnchoredWall {
    type Fixed: FixedWall;
    fn along(self, line: impl Into<Line>) -> Self::Fixed;
}

/// A wall connected to another leaving only the angle
/// around the connection undefined
pub trait ConnectedWall {
    /// Fully positioned wall, has fixed:
    /// - orientation
    /// - dimensions
    /// - position
    type Fixed: FixedWall;
    #[doc = include_str!("abs_angle_docs.md")]
    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed;
    #[doc = include_str!("rel_angle_docs.md")]
    fn at_relative_angle(self, degrees: f32) -> Self::Fixed;
}

pub trait FixedWall {
    /// The edge farthest in the +y (rear) direction that is also
    /// the most to the left (x-)
    fn rear_left_edge(&self) -> Edge;
    fn rear_right_edge(&self) -> Edge;
    fn front_right_edge(&self) -> Edge;
    fn front_left_edge(&self) -> Edge;

    #[doc = include_str!("connects_doc.md")]
    fn left_connects_with(&mut self, edge: Edge);
    #[doc = include_str!("connects_doc.md")]
    fn right_connects_with(&mut self, edge: Edge);

    fn scad_code(&self) -> String;
}
