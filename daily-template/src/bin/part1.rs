use {{crate_name}}::Context;
use {{crate_name}}::part1::process;

#[tracing::instrument]
fn main() -> {{crate_name}}::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input1.txt");
    let result = process(file).context("process part 1")?;
    println!("{}", result);
    Ok(())
}
