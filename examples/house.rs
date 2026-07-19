use rustycad::{
    AnchoredWall, Axis, ConnectedWall, Edge, FixedWall, FloatingWall, Pos, StraightWall,
};

const DEPTH_HOUSE: usize = 10350; //mm
const WIDTH_HOUSE: usize = 5000; //mm
const HEIGHT_FLOOR0: usize = 2630 + 100; //mm
const DEPTH_FRONT_GARDEN: usize = 4800; //mm

mod foundation {
    use rustycad::StraightWall;

    pub const WIDTH: usize = 220;
    pub const HEIGHT: usize = 500; // unsure
    pub fn wall(len: usize) -> StraightWall {
        StraightWall::new().length(len).width(WIDTH).height(HEIGHT)
    }
}

fn erker(edge: Edge) -> [impl FixedWall; 4] {
    let left = foundation::wall(720)
        .left_connects_with(edge)
        .at_relative_angle(-50.0);
    // TODO design, binnenmaat vs buitenmaat abstractie?
    let left_middle = foundation::wall(1060)
        .right_connects_with(left.front_right_edge())
        .at_relative_angle(180. - 45.0);
    let right_middle = foundation::wall(1060)
        .right_connects_with(left_middle.front_right_edge())
        .at_relative_angle(-23.0);
    let right = foundation::wall(720)
        .right_connects_with(right_middle.front_right_edge())
        .at_relative_angle(-45.0);

    [left, left_middle, right_middle, right]
}

#[track_caller]
fn unknown(placeholder: usize) -> usize {
    let location = std::panic::Location::caller();
    eprintln!("warning using placeholder {placeholder} for unknown value at: {location}");
    placeholder
}

fn fundament() -> impl FixedWall {
    let left_of_erker = foundation::wall(400)
        .front_left_bottom_at(Pos::ORIGIN) // we move it later
        .along(Axis::PosY);
    erker(left_of_erker.rear_right_edge())
        .front_left_bottom_at(Pos::ORIGIN) // we move it later
        .along(Axis::PosY)

    // let left = foundation::wall(DEPTH_HOUSE)
    //     .front_left_bottom_at(Pos::ORIGIN) // we move it later
    //     .along(Axis::PosY);
    //
    // let rear = foundation::wall(WIDTH_HOUSE)
    //     .left_connects_with(left.rear_left_edge())
    //     .at_relative_angle(90.0);
    // let right = foundation::wall(DEPTH_HOUSE)
    //     .left_connects_with(rear.rear_right_edge())
    //     .at_relative_angle(90.0);
    //
    // let left_of_erker = foundation::wall(400)
    //     .right_connects_with(left.front_right_edge())
    //     .at_relative_angle(90.0);
    //
    // let erker = erker()
    //     .left_connects_with(left_of_erker.front_right_edge())
    //     .at_absolute_angle(0.0);
    // // let right_of_erker = foundation::wall(unknown(400)).right_connects_with(erker)
    //
    // let house_front_left_bottom = Pos::ORIGIN.back(DEPTH_FRONT_GARDEN);
    // (left, rear, right, left_of_erker, erker)
    //     .front_left_bottom_at(house_front_left_bottom)
    //     .along(Axis::PosY)
}

fn main() {
    let code = fundament().scad_code();
    std::fs::write("house.scad", code).unwrap();
}
