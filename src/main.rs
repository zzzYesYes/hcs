use clap::Parser;

mod frontend;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = match frontend::Args::try_parse() {
        Ok(a) => a,
        Err(e) => {
            e.exit();
        }
    };
    let mut env = frontend::Env::init()?;
    println!("Hello, world!");
    println!("{}", args.source);
    println!("{}", env.config.local_registry);
    Ok(())
}
