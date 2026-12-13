#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_imports)]

mod random;
mod sorting;
mod termgraphics;

use std::thread::sleep;
use std::time::Duration;
use std::{println, todo};

use crate::sorting::SortAlgoType;
use crate::termgraphics::TermRenderer;

fn test() {
    let mut renderer = TermRenderer::new();
    renderer
        .visualize_sorting(SortAlgoType::Gnome, Duration::from_millis(20), 40)
        .unwrap();
}

fn main() {
    test();
}
