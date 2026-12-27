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
    let mut world = World::new();

    for _ in 0..iteration {
        world.tick();
    }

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

    fn live_neighbors(&self, x: u32, y: u32) -> u8 {
        let mut count = 0;

        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }

                let nx = x as i32 + dx;
                let ny = y as i32 + dy;

                if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.height as i32 {
                    continue;
                }

                let idx = (ny as u32 * self.width + nx as u32) as usize;
                if let Cell::Alive = self.cells[idx] {
                    count += 1;
                }
            }
        }

        count
    }

    fn tick(&mut self) {
        let next: Vec<Cell> = (0..self.width * self.height)
            .map(|i| {
                let x = i % self.width;
                let y = i / self.width;
                let cell = self.cells[i as usize];
                let n = self.live_neighbors(x, y);

                match (cell, n) {
                    (Cell::Alive, 2) | (Cell::Alive, 3) => Cell::Alive,
                    (Cell::Alive, _) => Cell::Zombie(3),
                    (Cell::Dead, 3) | (Cell::Zombie(_), 3) => Cell::Alive,
                    (Cell::Zombie(0), _) => Cell::Dead,
                    (Cell::Zombie(x), _) => Cell::Zombie(x - 1),
                    (Cell::Dead, _) => Cell::Dead,
                }
            })
            .collect();

        self.cells = next;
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
                Cell::Zombie(3) => "#00FF00",
                Cell::Zombie(2) => "#00DD00",
                Cell::Zombie(1) => "#00BB00",
                Cell::Zombie(0) => "#00AA00",
                Cell::Zombie(_) => "#FF0000", // should not happen but exhaustive match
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
