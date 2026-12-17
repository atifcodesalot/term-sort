#![allow(dead_code)]
#![allow(unused_variables)]

mod random;
mod sorting;
mod termgraphics;

use std::time::Duration;
use std::{env, io, println, todo};

use crate::sorting::SortAlgoType;
use crate::termgraphics::SortRenderer;

const USAGE_STR: &str = "Usage: term-sort [sort-algo] [delay in ms]";

fn try_visualize_sort(sort_name: &String, delay: Duration) -> io::Result<()> {
    let mut renderer = SortRenderer::new();
    match SortAlgoType::from_str(sort_name) {
        Some(algo) => {
            renderer.visualize_sorting(algo, delay)?;
        }
        None => println!(
            "{} is not implemented yet or a valid sorting algorithm.",
            sort_name
        ),
    }
    Ok(())
}

#[allow(unused_mut)]
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut delay = Duration::from_millis(20);
    match args.get(1) {
        Some(sort_name) => {
            match args.get(2) {
                Some(ms_str) => todo!(),
                None => {}
            }
            try_visualize_sort(&sort_name.to_lowercase(), delay)?;
        }
        None => {
            try_visualize_sort(&String::from("random"), delay)?;
        }
    }
    Ok(())
}
