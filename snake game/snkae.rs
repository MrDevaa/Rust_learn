use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, ClearType},
};
use std::collections::VecDeque;
use std::io::{stdout, Write};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq)]
struct Point {
    x: u16,
    y: u16,
}

fn main() {
    let mut stdout = stdout();
    terminal::enable_raw_mode().unwrap();
    execute!(stdout, terminal::Clear(ClearType::All)).unwrap();

    let width = 20;
    let height = 10;

    let mut snake = VecDeque::from([Point { x: 5, y: 5 }]);
    let mut direction = Direction::Right;
    let mut food = Point { x: 10, y: 5 };
    let speed = Duration::from_millis(200);

    loop {
        // Input
        if event::poll(Duration::from_millis(0)).unwrap() {
            if let Event::Key(key_event) = event::read().unwrap() {
                direction = match key_event.code {
                    KeyCode::Up if direction != Direction::Down => Direction::Up,
                    KeyCode::Down if direction != Direction::Up => Direction::Down,
                    KeyCode::Left if direction != Direction::Right => Direction::Left,
                    KeyCode::Right if direction != Direction::Left => Direction::Right,
                    KeyCode::Char('q') => break,
                    _ => direction,
                };
            }
        }

        // Move snake
        let mut new_head = *snake.front().unwrap();
        match direction {
            Direction::Up => {
                if new_head.y > 0 {
                    new_head.y -= 1;
                } else {
                    break;
                }
            }
            Direction::Down => {
                if new_head.y < height - 1 {
                    new_head.y += 1;
                } else {
                    break;
                }
            }
            Direction::Left => {
                if new_head.x > 0 {
                    new_head.x -= 1;
                } else {
                    break;
                }
            }
            Direction::Right => {
                if new_head.x < width - 1 {
                    new_head.x += 1;
                } else {
                    break;
                }
            }
        }

        // Collision avec soi-même
        if snake.contains(&new_head) {
            break;
        }

        snake.push_front(new_head);

        // Mange la nourriture
        if new_head == food {
            food = Point {
                x: rand::random::<u16>() % width,
                y: rand::random::<u16>() % height,
            };
        } else {
            snake.pop_back();
        }

        // Render
        execute!(stdout, cursor::MoveTo(0, 0)).unwrap();
        for y in 0..height {
            for x in 0..width {
                let point = Point { x, y };
                if snake.contains(&point) {
                    print!("O");
                } else if point == food {
                    print!("X");
                } else {
                    print!(" ");
                }
            }
            println!();
        }
        stdout.flush().unwrap();
        thread::sleep(speed);
    }

    terminal::disable_raw_mode().unwrap();
    println!("Game Over!");
}
