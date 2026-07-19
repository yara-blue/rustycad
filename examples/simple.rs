use rustycad::{AnchoredWall, Axis, FixedWall, FloatingWall, Pos, StraightWall};

fn main() {
    let left = StraightWall::new()
        .length(10_000)
        .width(20)
        .height(30)
        .front_left_bottom_at(Pos::ORIGIN) // we move it later
        .along(Axis::PosY);

    println!("{}", left.scad_code())
}
