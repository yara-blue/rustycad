pub struct Wall;

pub trait Cube {
    fn generate(&self) -> String;
}

impl Cube for Wall {
    fn generate(&self) -> String {
        format!("cube([muur_fundament, length, hoogte]);")
    }
}
