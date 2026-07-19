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

fn fundament() -> impl FixedWall {
    let left = StraightWall::new()
        .length(10_000)
        .width(20)
        .height(30)
        .front_left_bottom_at(Pos::ORIGIN) // we move it later
        .along(Axis::PosY);

    let erker = erker()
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

    let house_front_left_bottom = Pos::ORIGIN + Y(300);
    (left, rear, right, erker)
        .front_left_bottom_at(house_front_left_bottom)
        .along(Axis::PosY)
}

fn main() {
    let code = fundament().scad_code();
    println!("code: {code}");
}
