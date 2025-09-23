struct Rectangle {
width: f64,
height: f64,
}
impl Rectangle {
    fn new(width: f64, height: f64) -> Rectangle {
        Rectangle { width, height }
}
fn area(&self) -> f64 {
    self.width * self.height
}
fn perimeter(&self) -> f64 {
    (2 as f64* self.width) + (2 as f64* self.height)
}
fn is_square(&self) -> bool {
    if self.width == self.height{
        return true;
    }else{
        return false;
    }
}

}
// task 3 
//create struct

//create implementation of the struct
struct Circle {
radius: f64, // assume radius > 0
}
impl Circle {
    fn new (radius: f64) -> Circle{
        Circle{radius}
    }
    fn area(&self) -> f64{
        3.14 * self.radius * self.radius

    }
    fn circumfrence(&self)-> f64{
        3.14 * self.radius * 2 as f64
    }
}
fn main() {
let rect = Rectangle::new(10.0, 5.0);
println!("Area: {}", rect.area());
println!("Perimeter: {}", rect.perimeter());
println!("Is square? {}", rect.is_square());
assert!(Rectangle::new(5.0, 5.0).is_square());
assert!(!Rectangle::new(5.0, 6.0).is_square());

// task 3
//define the new circle
let circ1 = Circle::new(15.0);
println!("Area of this circle: {}", circ1.area());
println!("Circumfrence of this circle: {}", circ1.circumfrence());
}