use std::f64::consts::PI;

pub trait Shape {
  fn area(&self) -> f64;
  fn perimeter(&self) -> f64;
  fn info(&self);
}

pub struct Rectangle{
  pub width: f64,
  pub height: f64,
}

impl Shape for Rectangle {
  fn area(&self) -> f64 {
    return self.width * self.height;
  }
  fn perimeter(&self) -> f64 {
    return 2.0 * (self.width + self.height)
  }
  fn info(&self) {
    println!("------Rectangle-----");
    println!("Width: {:6.2}", self.width);
    println!("Height: {:6.2}", self.height);
    println!("Area: {:6.2}", self.area());
    println!("Perimeter: {:6.2}", self.perimeter());
  }
}

pub struct Circle {
  pub radius: f64,
}

impl Shape for Circle {
  fn area(&self) -> f64 {
    return PI * self.radius * self.radius
  }
  fn perimeter(&self) -> f64 {
    return 2.0 * PI * self.radius
  }
  fn info(&self) {
    println!("-----Circle-----");
    println!("Radius: {:6.2}", self.radius);
    println!("Area: {:6.2}", self.area());
    println!("Perimeter: {:6.2}", self.perimeter());
  }
}


fn main() {
    let r1 = Rectangle { width: 5.5, height: 10.0};
    let c1 = Circle { radius: 3.3};
    
    r1.info();
    c1.info();
}