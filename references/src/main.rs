fn main() {
    let s1 = String::from("Deepak");
    let len = calculate_length(&s1);
    println!("Length = {len}");
    // throws error
    // change(&s1);

    let mut s = String::from("hello");
    {
        // mutating s1 with r1
        let r1 = &mut s;
        println!("r1 ref = {r1}");
        *r1 = "abc".to_string();
        println!("r1 = {r1}")
    }
    println!("s = {s}");

    let mut s = String::from("hello");

    // let r1 = &s; // no problem
    // let r2 = &s; // no problem
    // let r3 = &mut s; // BIG PROBLEM

    // println!("{r1}, {r2}, and {r3}");

    // Dangling references
    // let reference_to_nothing = dangle();

    // No dangling return string directly
    //let reference_to_nothing = no_dangle();

    // Slice

    let mut s = String::from("hello bye");
    let res = first_word(&s);
    println!("First word = {res}");

    s.clear();

    println!("word = {res}");
    println!("str = {s}");

    let word = String::from("hello world");
    let first_half = &word[0..5];
    let second_half = &word[6..11];

    println!("first = {first_half}");
    println!("second = {second_half}");

    let f1: &str = &word[0..5];
    println!("f1 = {f1}");

    let mut sd = "hello world";
    println!("sd = {sd}");
    sd = "df"
}

fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

// Dangling reference
// fn dangle() -> &String {
//     &s
// }

// No dangle
fn no_dangle() -> String {
    let s = String::new();

    s
}

fn calculate_length(str: &String) -> usize {
    str.len()
}

// throws error for modifying a borrowed value
// fn change(str: &String) {
//     str.push_str("change");
// }
