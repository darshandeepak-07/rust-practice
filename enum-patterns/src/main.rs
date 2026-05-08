#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug)]
enum IpAddr {
    V4(String),
    V6(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn get_value(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;

    println!("V4 = {:?}", four);
    println!("V6 = {:?}", six);

    let home = IpAddr::V4(String::from("0.0.0.0"));
    let loopback = IpAddr::V6(String::from("::1"));

    println!("home = {:?}", home);
    println!("loopback = {:?}", loopback);

    let y: Option<i32> = Some(3);
}
