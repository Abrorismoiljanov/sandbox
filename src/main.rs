use macroquad::{prelude::*, rand::gen_range};

#[derive(Clone, Copy, PartialEq)]
enum CellType {
    Empty,
    Sand,
    Water,
    Wall,
}

fn conf() -> Conf {
    Conf {
        window_title: String::from("Sandbox"),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    const WIDTH: usize = 200;
    const HEIGHT: usize = 150;
    let mut cells = [[CellType::Empty; WIDTH]; HEIGHT];

    let mut ptype = CellType::Sand;

    loop {
        clear_background(BLACK);

        if let Some(key) = get_last_key_pressed() {
            match key {
                KeyCode::Key1 => ptype = CellType::Sand,
                KeyCode::Key2 => ptype = CellType::Water,
                KeyCode::Key3 => ptype = CellType::Wall,
                KeyCode::Key0 => {
                    for x in 0..HEIGHT {
                        for y in 0..WIDTH {
                            cells[x][y] = CellType::Empty;
                        }
                    }
                }
                _ => {}
            }
        }

        let mp = mouse_position();
        let cell_x = (mp.0 / 4.0) as usize;
        let cell_y = (mp.1 / 4.0) as usize;
        if cell_x < WIDTH && cell_y < HEIGHT {
            if is_mouse_button_down(MouseButton::Left) {
                cells[cell_y][cell_x] = ptype;
            }
            if is_mouse_button_down(MouseButton::Right) {
                cells[cell_y][cell_x] = CellType::Empty;
            }
        }
        for y in (0..HEIGHT - 1).rev() {
            for x in 0..WIDTH {
                if cells[y][x] == CellType::Sand {
                    if cells[y + 1][x] == CellType::Empty || cells[y + 1][x] == CellType::Water {
                        cells[y + 1][x] = CellType::Sand;
                        cells[y][x] = CellType::Empty;
                    } else {
                        if cells[y + 1][x] == CellType::Sand {
                            if x + 1 < WIDTH && cells[y + 1][x + 1] == CellType::Empty
                                || x + 1 < WIDTH && cells[y + 1][x + 1] == CellType::Water
                            {
                                cells[y + 1][x + 1] = CellType::Sand;
                                cells[y][x] = CellType::Empty;
                            } else if x > 0 && cells[y + 1][x - 1] == CellType::Empty
                                || x > 0 && cells[y + 1][x - 1] == CellType::Water
                            {
                                cells[y + 1][x - 1] = CellType::Sand;
                                cells[y][x] = CellType::Empty;
                            }
                        }
                    }
                } else if cells[y][x] == CellType::Water {
                    if cells[y + 1][x] == CellType::Empty {
                        cells[y + 1][x] = CellType::Water;
                        cells[y][x] = CellType::Empty;
                    } else if gen_range(0, 2) == 0 {
                        if x + 1 < WIDTH
                            && cells[y + 1][x + 1] == CellType::Empty
                            && cells[y][x + 1] == CellType::Empty
                        {
                            cells[y + 1][x + 1] = CellType::Water;
                            cells[y][x] = CellType::Empty;
                        } else if x > 0
                            && cells[y + 1][x - 1] == CellType::Empty
                            && cells[y][x - 1] == CellType::Empty
                        {
                            cells[y + 1][x - 1] = CellType::Water;
                            cells[y][x] = CellType::Empty;
                        } else if x + 1 < WIDTH && cells[y][x + 1] == CellType::Empty {
                            cells[y][x + 1] = CellType::Water;
                            cells[y][x] = CellType::Empty;
                        } else if x > 0 && cells[y][x - 1] == CellType::Empty {
                            cells[y][x - 1] = CellType::Water;
                            cells[y][x] = CellType::Empty;
                        }
                    }
                }
            }
        }

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let color = match cells[y][x] {
                    CellType::Empty => continue,
                    CellType::Sand => YELLOW,
                    CellType::Water => BLUE,
                    CellType::Wall => GRAY,
                };
                draw_rectangle(x as f32 * 4.0, y as f32 * 4.0, 4.0, 4.0, color);
            }
        }
        next_frame().await;
    }
}
