mod straight;

use std::ops::Add;

use crate::straight::{
    AnchoredStraightWall, ConnectedStraightWall, FixedStraightWall, StraightWall,
};

struct Pos {
    x: f32,
    y: f32,
    z: f32,
}

impl Pos {
    const ORIGIN: Self = Self {
        x: 0.,
        y: 0.,
        z: 0.,
    };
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

struct Edge(Line);

struct Line {
    start: Pos,
    end: Pos,
}

enum Axis {
    PosX,
    PosY,
    PosZ,
    NegX,
    NegY,
    NegZ,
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

trait FloatingWall {
    type Connected: ConnectedWall;
    type Anchored: AnchoredWall;
    // TODO all the others (front/back, left/right, bottom/top)
    /// figures out whichever corner is closest to the
    /// front (-y) and left (-x) and bottom (-z) then moves the whole wall such that
    /// it attaches there
    fn front_left_bottom_at(self, pos: Pos) -> Self::Anchored;
    fn rear_right_bottom_at(self, pos: Pos) -> Self::Anchored;

    /// Build a wall as in many games (like sims) by connecting
    /// it to a previous one. Connects the left side of this wall
    /// (as looking out from it)
    ///
    /// # Diagroms
    /// wall we connect to: `____`
    /// our wall: `\`
    ///   
    /// left connected:
    /// ```txt
    /// ____________  <- left corner as seen looking
    ///             \    along the new wall (self).
    /// _________    \   Note the edge is in the outer
    ///          \    \  corner in this example.
    ///           \    \
    /// ```
    ///
    /// right connected (bad as you can see):
    /// ```txt       
    /// _________
    ///          \    \
    /// _________ \    \
    ///            \    \
    /// ```
    fn left_connects_with(self, edge: Edge) -> Self::Connected;
    /// See [`left_connects_with`]
    fn right_connects_with(self, edge: Edge) -> Self::Connected;
}

/// A wall with defined dimensions that has a corner anchored on some
/// point (usually the corner of another wall).
trait AnchoredWall {
    type Fixed: FixedWall;
    fn along(self, line: impl Into<Line>) -> Self::Fixed;
}

/// A wall connected to another leaving only the angle
/// around the connection undefined
trait ConnectedWall {
    /// Fully positioned wall, has fixed:
    /// - orientation
    /// - dimensions
    /// - position
    type Fixed: FixedWall;
    /// Angle relative to the origin
    ///
    /// Example with `===` the wall this connects to
    /// and --- this wall.
    /// ```md
    ///    =======          |
    ///        0°|      180°|
    ///          |   ========
    /// ```
    fn at_absolute_angle(self, degrees: f32) -> Self::Fixed;
    /// Angle relative to the center-line of the wall
    /// this one connects to
    ///
    /// Note: A turn to the right is positive, left is negative
    ///
    /// Example with `===` the wall this connects to
    /// and --- this wall.
    /// ```md
    ///    =======          |
    ///       90°|      -90°|
    ///          |   ========
    /// ```
    fn at_relative_angle(self, degrees: f32) -> Self::Fixed;
}

trait FixedWall {
    /// The edge farthest in the +y (rear) direction that is also
    /// the most to the left (x-)
    fn rear_left_edge(&self) -> Edge;
    fn rear_right_edge(&self) -> Edge;
    fn front_right_edge(&self) -> Edge;
    fn front_left_edge(&self) -> Edge;
}

impl FloatingWall for StraightWall {
    type Connected = ConnectedStraightWall;
    type Anchored = AnchoredStraightWall;

    fn front_left_bottom_at(self, pos: Pos) -> Self::Anchored {
        todo!()
    }

    fn rear_right_bottom_at(self, pos: Pos) -> Self::Anchored {
        todo!()
    }

    fn left_connects_with(self, edge: Edge) -> Self::Connected {
        todo!()
    }

    fn right_connects_with(self, edge: Edge) -> Self::Connected {
        todo!()
    }
}

fn erker() -> [FixedStraightWall; 4] {
    let left = StraightWall::new()
        .length(100)
        .width(20)
        .height(20)
        .rear_right_bottom_at(Pos::ORIGIN)
        .along(Axis::NegX);
    let left_middle = StraightWall::new()
        .length(100)
        .width(20)
        .height(20)
        .right_connects_with(left.front_left_edge())
        .at_relative_angle(30.0);
    let right_middle = StraightWall::new()
        .length(100)
        .width(20)
        .height(20)
        .right_connects_with(left_middle.front_left_edge())
        .at_relative_angle(-30.0);
    let right = StraightWall::new()
        .length(100)
        .width(20)
        .height(20)
        .right_connects_with(left.front_right_edge())
        .at_relative_angle(-20.0);

    [left, left_middle, right_middle, right]
}

fn main() {
    let house_front_left_bottom = Pos::ORIGIN + Y(300);

    let left = StraightWall::new()
        .length(10_000)
        .width(20)
        .height(30)
        .front_left_bottom_at(house_front_left_bottom)
        .along(Axis::PosY);

    erker()
    .left_connects_with(left.front_right_edge())
    .at_absolute_angle(0.0);

    let rear = StraightWall::new()
        .length(5000)
        .width(20)
        .height(30)
        .left_connects_with(left.rear_left_edge())
        .at_relative_angle(90.0);

    let right = StraightWall::new()
        .length(10_000)
        .width(20)
        .height(30)
        .right_connects_with(rear.rear_right_edge())
        .at_relative_angle(90.0);

    draw((left, erker, rear, right));
}

// this will be defined by some macro or something, see the trick
// used in Rodio experiments for neat mixed/queued APIs 
pub fn draw<A: FixedWall, B: FixedWall, C: FixedWall, D: FixedWall>(items: (A,B,C,D)) {
    todo!()
    // items.0.draw()
    // items.1.draw()
    // items.2.draw()
    // items.3.draw()
}

fn erker_left() -> StraightWall {
    todo!()
}
fn erker_left_middle() -> StraightWall {
    todo!()
}
fn erker_right_middle() -> StraightWall {
    todo!()
}
fn erker_right() -> StraightWall {
    todo!()
}
