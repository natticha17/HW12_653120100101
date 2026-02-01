import 'dart:math';

void main() {
  var rect = Rectangle(5,10);
  var cir = Circle(7);
  
  rect.info();
  cir.info();
}

mixin Shape {
  double area();
  double perimeter();
  void info();
}


class Rectangle with Shape {
  double width;
  double height;
  
  Rectangle(this.width, this.height);
  
  @override
  double area() => width * height;
  
  @override
  double perimeter() => 2 * (width + height);
  
  @override
  void info() {
    print("Rectangle [Width: $width , Height: $height,"
          "Area: ${area()}, Perimeter: ${perimeter()}]");
  }
}

class Circle with Shape {
  double radius;
  
  Circle(this.radius);
  
  @override
  double area() => pi * radius * radius;
  
  @override
  double perimeter() => 2 * pi * radius;
  
  @override
  void info() {
    print("Circle [Radius: $radius, Area: ${area()}, Perimeter: ${perimeter()}]");
  }
}