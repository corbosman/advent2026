use day_09::Context;
use day_09::part2::process;

#[tracing::instrument]
fn main() -> day_09::Result<()> {
    tracing_subscriber::fmt::init();

    let file = include_str!("../../input2.txt");
    let result = process(file).context("process part 2")?;
    println!("{}", result);
    Ok(())
}
