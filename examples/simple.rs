use rustycad::{AnchoredWall, Axis, FixedWall, FloatingWall, Pos, StraightWall};

fn main() {
    let left = StraightWall::new()
        .short_side(10_000)
        .width(20)
        .height(30)
        .connects_with(&Axis::PosY);

    println!("{}", left.scad_code())
}
