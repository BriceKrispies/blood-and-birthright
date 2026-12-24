//! A development tool, not part of any run: holds one game session open and carries out single commands written by
//! the author to a command file, so that screens can be looked at while the strategies are written.

use crate::backend::{Backend, Input};
use crate::frame::Frame;
use crate::perceive::ocr;
use crate::{Res, control::Human};
use std::path::Path;
use std::time::Duration;

fn one(b: &mut dyn Backend, human: &mut Human, dir: &Path, line: &str) -> Res<bool> {
    let a: Vec<&str> = line.split_whitespace().collect();
    let n = |i: usize| -> Res<i32> { Ok(a.get(i).ok_or("missing number")?.parse()?) };
    match a.first().copied().unwrap_or("") {
        "tap" => human.tap(b, crate::frame::Point { x: n(1)?, y: n(2)? })?,
        "key" => {
            let name = a.get(1).ok_or("key name")?.to_string();
            let ms = a.get(2).map_or(Ok(120), |s| s.parse::<u64>())?;
            b.send(Input::Key {
                name: name.clone(),
                down: true,
            })?;
            std::thread::sleep(Duration::from_millis(ms));
            b.send(Input::Key { name, down: false })?;
        }
        "drag" => {
            let (x0, y0, x1, y1, ms) = (n(1)?, n(2)?, n(3)?, n(4)?, n(5)? as u64);
            b.send(Input::PointerDown { id: 1, x: x0, y: y0 })?;
            let steps = 12;
            for i in 1..=steps {
                std::thread::sleep(Duration::from_millis(ms / steps as u64));
                b.send(Input::PointerMove {
                    id: 1,
                    x: x0 + (x1 - x0) * i / steps,
                    y: y0 + (y1 - y0) * i / steps,
                })?;
            }
            std::thread::sleep(Duration::from_millis(ms));
            b.send(Input::PointerUp { id: 1 })?;
        }
        "down" | "up" => b.send(Input::Key {
            name: a.get(1).ok_or("key name")?.to_string(),
            down: a[0] == "down",
        })?,
        "mouse" => b.send(Input::MouseRelative { dx: n(1)?, dy: n(2)? })?,
        "wheel" => b.send(Input::Wheel { notches: n(1)? })?,
        "sleep" => std::thread::sleep(Duration::from_millis(n(1)? as u64)),
        "shot" => {
            let f: Frame = b.capture()?;
            std::fs::write(
                dir.join(format!("{}.png", a.get(1).unwrap_or(&"shot"))),
                f.to_png()?,
            )?;
        }
        "read" => {
            let f = b.capture()?;
            let words = ocr::read(&f, None, &dir.join(".scratch"))?;
            for l in ocr::text_lines(&words) {
                if l.conf > 30.0 {
                    println!(
                        "{:4},{:4} {:4}x{:<3} {:3.0} {}",
                        l.rect.x, l.rect.y, l.rect.w, l.rect.h, l.conf, l.text
                    );
                }
            }
        }
        // How often the picture changes: a lower bound on the frame rate, for waiting times.
        "fps" => {
            let until = std::time::Instant::now() + Duration::from_secs(n(1)? as u64);
            let mut last = b.capture()?;
            let (mut changes, mut grabs) = (0u32, 0u32);
            while std::time::Instant::now() < until {
                let f = b.capture()?;
                grabs += 1;
                if f.rgb != last.rgb {
                    changes += 1;
                    last = f;
                }
                std::thread::sleep(Duration::from_millis(30));
            }
            println!("{changes} changed pictures in {} s ({grabs} captures)", n(1)?);
        }
        "quit" => return Ok(false),
        "" => {}
        other => return Err(format!("unknown command {other}").into()),
    }
    Ok(true)
}

/// Follows `commands`, a file that grows; prints "ok" after each line so that the author knows it is done.
pub fn run(b: &mut dyn Backend, commands: &Path, dir: &Path, limit: Duration) -> Res<()> {
    let mut human = Human::new(1);
    let mut done = 0;
    let until = std::time::Instant::now() + limit;
    std::fs::create_dir_all(dir)?;
    while std::time::Instant::now() < until {
        let text = std::fs::read_to_string(commands).unwrap_or_default();
        let lines: Vec<&str> = text.split_inclusive('\n').filter(|l| l.ends_with('\n')).collect();
        if done >= lines.len() {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        let line = lines[done].trim().to_string();
        done += 1;
        match one(b, &mut human, dir, &line) {
            Ok(true) => println!("ok {done} {line}"),
            Ok(false) => break,
            Err(e) => println!("error {done} {line}: {e}"),
        }
    }
    b.release_all();
    Ok(())
}
