use day_03::Context;
use day_03::part2::process;

#[tracing::instrument]
fn main() -> day_03::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input2.txt");
    let result = process(file).context("process part 2")?;
    println!("{}", result);
    Ok(())
}
