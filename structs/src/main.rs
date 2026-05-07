#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn increase_by_10(&self) -> Self {
        Self {
            width: self.width + 10,
            height: self.height + 10,
        }
    }
}

fn main() {
    let rect = Rectangle {
        width: 20,
        height: 5,
    };

    println!("rect = {rect:?}");
    println!("The area of rectangle is {}", area(&rect));
    dbg!(&rect);
    println!("Area = {:?}", rect.area());
    println!("Area = {:?}", Rectangle::increase_by_10(&rect));
}

fn area(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}
