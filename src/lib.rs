mod utils;

use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[derive(Clone, Copy)]
pub enum Cell {
    Dead,
    Alive,
    Zombie(u8),
}

#[wasm_bindgen]
pub struct World {
    width: u32,
    height: u32,
    cells: Vec<Cell>,
}

#[wasm_bindgen]
pub fn life(iteration: i32) -> Result<(), JsValue> {
    let world = World::new();

    world.render()
}

impl World {
    fn new() -> Self {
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

    fn render(&self) -> Result<(), JsValue> {
        let window = web_sys::window().expect("No window");
        let document = window.document().expect("No document");
        let canvas = document
            .get_element_by_id("canvas")
            .expect("No canvas")
            // spooky dynamic cast from slides
            .dyn_into::<HtmlCanvasElement>()?;

        // get_context returns Result<Option,... >
        // thats why 2 expects i assume
        // there must be a better way?
        let context = canvas
            .get_context("2d")
            .expect("No context")
            .expect("No context")
            .dyn_into::<CanvasRenderingContext2d>()?;

        for (i, cell) in self.cells.iter().enumerate() {
            let x = (i as u32 % self.width) as f64 * 20.0;
            let y = (i as u32 / self.width) as f64 * 20.0;

            let color = match cell {
                Cell::Alive => "#000000",
                Cell::Dead => "#FFFFFF",
                Cell::Zombie(_) => "#00AA00",
            };

            context.set_fill_style_str(color);
            context.fill_rect(x, y, 20.0, 20.0);
        }

        Ok(())
    }
}

#[wasm_bindgen]
extern "C" {}

#[wasm_bindgen]
pub fn greet() {}
