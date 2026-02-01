package main
import "fmt"
import "math"

type Shape interface {
  Area() float64
  Perimeter() float64
  Info()
}

type Rectangle struct {
  Width, Height float64
}

func (r Rectangle) Area() float64 {
  return r.Width * r.Height
}

func (r Rectangle) Perimeter() float64 {
  return 2 * (r.Width + r.Height)
}

func (r Rectangle) Info() {
  fmt.Printf("Rectangle - Width: %.2f, Height: %.2f, Area: %.2f, Perimeter: %.2f\n",
  r.Width, r.Height, r.Area(), r.Perimeter())
}

type Circle struct {
  Radius float64
}

func (c Circle) Area() float64 {
  return math.Pi * c.Radius * c.Radius
}
func (c Circle) Perimeter() float64 {
  return 2 * math.Pi * c.Radius
}
func (c Circle) Info() {
  fmt.Printf("Circle - Radius: %.2f, Area: %.2f, Perimeter: %.2f",
  c.Radius, c.Area(), c.Perimeter())
}



func main() {
	var r1 = Rectangle {Width:5, Height: 10}
	var c1 = Circle {Radius: 7}
	r1.Info()
	c1.Info()
}