use std::collections::HashMap;

fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(10);
    v.push(15);
    println!("v = {:?}", v);

    let mut v = vec![1, 2, 3, 4, 5];
    println!("v = {:?}", v);

    v.push(1000);

    println!("v = {:?}", v);

    let mut third: &i32 = &v[2];
    third = &5;
    println!("3rd element = {third}");

    let third: Option<&i32> = v.get(2);
    println!("3rd element = {:?}", third);

    match third {
        Some(third) => println!("The 3rd element is {third}"),
        None => println!("There is no third element"),
    }

    let mut v1 = vec![1, 2, 3, 4, 5];

    let first = &v1[0];

    // Error occurs (cannot borrow `v1` as mutable because it is also borrowed as immutable)
    // v1.push(6);

    println!("The first element is: {first}");

    for i in &mut v {
        *i += 10;
        println!("{i}")
    }

    // Strings....
    let hello1 = "Здравствуйте";

    // throws error
    //let answer = &hello1[0];

    let hello = String::from("नमस्ते");

    println!("{:?}", hello.as_bytes());

    for c in hello.chars() {
        println!("{c}")
    }

    let mut scores = HashMap::new();

    scores.insert("abc".to_string(), 10);
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    for (key, value) in &scores {
        println!("{key}: {value}");
    }
}
