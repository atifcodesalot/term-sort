#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_imports)]

mod random;
mod sorting;
mod termgraphics;

use std::thread::sleep;
use std::time::Duration;
use std::{env, io, println, todo};

use crate::sorting::SortAlgoType;
use crate::termgraphics::TermRenderer;

const USAGE_STR: &str = "Usage: term-sort [sort-algo] [delay in ms]";

fn try_visualize_sort(sort_name: &String, delay: Duration) -> io::Result<()> {
    let mut renderer = TermRenderer::new();
    match SortAlgoType::from_str(sort_name) {
        Some(algo) => {
            renderer.visualize_sorting(algo, delay, 40)?;
        }
        None => println!(
            "{} is not implemented yet or a valid sorting algorithm.",
            sort_name
        ),
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut delay = Duration::from_millis(50);
    match args.get(1) {
        Some(sort_name) => {
            match args.get(2) {
                Some(ms_str) => todo!(),
                None => {}
            }
            try_visualize_sort(&sort_name.to_lowercase(), delay)?;
        }
        None => println!("{}", USAGE_STR),
    }
    Ok(())
}
