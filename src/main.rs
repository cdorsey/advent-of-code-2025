use clap::Parser;
use serde::Serialize;

mod day01;

#[derive(Debug, Clone, clap::ValueEnum, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Module {
    Day1
}

#[derive(Parser, Debug)]
#[command(author = "Chase Dorsey", version = "25.0.0")]
struct Args {
    module: Module,
}

fn main() {
    let args = Args::parse();
    
    match args.module {
        Module::Day1 => day01::run().unwrap()
    };
}
