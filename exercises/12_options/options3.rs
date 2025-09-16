#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
enum Options {
    Meow,
    Tau,
    Xd,
}

#[derive(Debug)]
struct Test {
    a: Option<String>,
    b: bool,
    c: Options,
}

fn main() {
    let optional_point = Some(Point { x: 100, y: 200 });

    // TODO: Fix the compiler error by adding something to this match statement.
    match &optional_point {
        Some(p) => println!("Coordinates are {},{}", p.x, p.y),
        _ => panic!("No match!"),
    }
    let mut opt_test = Some(Test {
        a: Some("AA".to_owned()),
        b: true,
        c: Options::Meow,
    });

    match opt_test {
        Some(ref mut test) => {
            if let Some(ref mut a) = test.a {
                *a += "meow";
            }
        }
        None => panic!(),
    }

    println!("{opt_test:?}"); // Don't change this line.
    println!("{optional_point:?}"); // Don't change this line.
}
