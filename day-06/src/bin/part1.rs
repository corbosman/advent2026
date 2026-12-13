use day_06::Context;
use day_06::part1::process;

#[tracing::instrument]
fn main() -> day_06::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input1.txt");
    let result = process(file).context("process part 1")?;
    println!("{}", result);
    Ok(())
}
