use {{crate_name}}::Context;
use {{crate_name}}::part2::process;

#[tracing::instrument]
fn main() -> {{crate_name}}::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input2.txt");
    let result = process(file).context("process part 2")?;
    println!("{}", result);
    Ok(())
}
