use std::{
    fs::File,
    io::{self, Read},
};

// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

fn main() {
    // panic!("crash and burn");

    let v = vec![1, 2, 3];

    // throws error run this to check `RUST_BACKTRACE=1 cargo run`
    // v[99];
    println!("{:?}", v);

    let file_result =
        File::open("/home/calibraint/Documents/rust-practice/error-handling/src/abc.txt");

    println!("{:?}", file_result);

    let mut file_exist = match file_result {
        Ok(file) => file,
        Err(error) => panic!("Error opening file.... {error}"),
    };

    println!("{:?}", file_exist);

    let mut content = String::new();

    match file_exist.read_to_string(&mut content) {
        Ok(_) => println!("content = {content}"),
        Err(_) => println!("Error reading file"),
    }

    let res = read_username_from_file();

    match res {
        Ok(content) => println!("{content}"),
        Err(err) => println!("{err}"),
    }
}

fn read_username_from_file() -> Result<String, io::Error> {
    // ? Operator to bypass using match with Ok and Err
    let mut username_file =
        File::open("/home/calibraint/Documents/rust-practice/error-handling/src/abc.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}

fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}
