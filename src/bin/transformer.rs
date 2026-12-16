use rust_cook::transform::{ fetch_yaml, write_json };
use std::error::Error;
use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    file: String,
}


fn main() -> Result<(),Box<dyn Error>> {
    let args: Args = Parser::parse();
    
    let my_recipies = fetch_yaml(&args.file)?;
    write_json(my_recipies)?;

    Ok(())
}
