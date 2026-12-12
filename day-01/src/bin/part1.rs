use day_01::Context;
use day_01::part1::process;

#[tracing::instrument]
fn main() -> day_01::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input1.txt");
    let result = process(file).context("process part 1")?;
    println!("{}", result);
    Ok(())
}
