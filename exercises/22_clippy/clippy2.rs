fn main() {
    let mut res = 42;
    let option = Some(12);
    // TODO: Fix the Clippy lint.
    //res += option.unwrap_or(0);
    if let Some(x) = option {
        res += x;
    }

    println!("{res}");
}
