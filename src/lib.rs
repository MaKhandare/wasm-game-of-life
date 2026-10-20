mod utils;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub enum Cell {
    Dead,
    Alive,
    Zombie,
}

#[wasm_bindgen]
pub struct World {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
}

#[wasm_bindgen]
impl World {
    pub fn new() -> Self {
        let width = 20;
        let height = 20;

        let cells = (0..width * height)
            .map(|i| {
                let x = i % width;
                let y = i / width;

                if (x + y) % 2 == 0 {
                    Cell::Alive
                } else {
                    Cell::Dead
                }
            })
            .collect();

        Self {
            width,
            height,
            cells,
        }
    }
}

#[wasm_bindgen]
extern "C" {}

#[wasm_bindgen]
pub fn greet() {}
