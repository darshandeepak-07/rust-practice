use std::io;

fn main() {
    let mut x = 5;
    println!("x = {x}");
    x = 10;
    println!("x = {x}");

    // Compound types

    // let tup: (i32, f64, u8) = (500, 6.4, 1);

    // let a: [i32; 5] = [1, 2, 3, 4, 5];

    // let a = [3; 5];

    println!("Enter index");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line!");

    let index = 5;

    println!("Index = {index}");

    let y = {
        let x = 3;
        x + 1
    };

    println!("Y = {y}");

    let v = plus_two(5);
    println!("Increase from function = {v}");

    let num = 5;

    if num < 5 {
        println!("Num is less than 5");
    } else {
        println!("Num is 5 or greated than 5");
    }

    // loop

    // loop {
    //     println!("looping........")
    // }

    let mut counter = 1;

    let _result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("Counter values is {counter}");

    // labeling loops

    let mut count = 10;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("End count = {count}");

    // let s1 = String::from("abc");
    // let _s2 = s1;

    // println!("{s1}, world!");
    // println!("s1 = {s1}");
    // println!("s2 = {s2}");

    let mut n1 = 5;
    let n2 = n1;

    println!("n1 = {n1}");
    println!("n2 = {n2}");

    n1 = 10;
}

fn plus_two(x: i32) -> i32 {
    x + 2
}
