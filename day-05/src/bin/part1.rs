use day_05::Context;
use day_05::part1::process;

#[tracing::instrument]
fn main() -> day_05::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input1.txt");
    let result = process(file).context("process part 1")?;
    println!("{}", result);
    Ok(())
}
