//! `pictures BEFORE AFTER OUT`: compares the pictures of the same name in two folders, prints a
//! table (Markdown), and writes those that changed side by side into the third.
//!
//! `pictures --alike A B MOST`: fails if the upper halves of two pictures, seen from afar, differ by more than `MOST`
//! on average, of 255.

use pictures::{Change, Picture, side_by_side};
use std::{
    error::Error,
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::Path,
};

fn read(path: &Path) -> Result<Picture, Box<dyn Error>> {
    let mut reader = png::Decoder::new(BufReader::new(File::open(path)?)).read_info()?;
    let mut bytes = vec![0; reader.output_buffer_size().ok_or("too large")?];
    let info = reader.next_frame(&mut bytes)?;
    let rgb = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgb, png::BitDepth::Eight) => bytes,
        (png::ColorType::Rgba, png::BitDepth::Eight) => bytes
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|[r, g, b, _]| [*r, *g, *b])
            .collect(),
        other => return Err(format!("{}: can't read {other:?}", path.display()).into()),
    };
    Ok(Picture {
        wide: info.width as usize,
        high: info.height as usize,
        rgb,
    })
}

fn write(path: &Path, picture: &Picture) -> Result<(), Box<dyn Error>> {
    let file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(file, picture.wide as u32, picture.high as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header()?.write_image_data(&picture.rgb)?;
    Ok(())
}

fn line(name: &str, before: &Path, after: &Path, out: &Path) -> Result<String, Box<dyn Error>> {
    if !before.exists() {
        return Ok(format!("| {name} | | | new here |"));
    }
    let (before, after) = (read(before)?, read(after)?);
    let Some(change) = Change::between(&before, &after) else {
        return Ok(format!("| {name} | | | another size |"));
    };
    if change.mean > 0.0 {
        write(&out.join(name), &side_by_side(&before, &after))?;
    }
    let Change { mean, seen } = change;
    let (seen, words) = (seen * 100.0, change.verdict());
    Ok(format!("| {name} | {seen:.1} % | {mean:.2} | {words} |"))
}

fn main() -> Result<(), Box<dyn Error>> {
    let folders: Vec<String> = std::env::args().skip(1).collect();
    if let [flag, a, b, most] = &folders[..]
        && flag == "--alike"
    {
        let [a, b] =
            [read(Path::new(a))?, read(Path::new(b))?].map(|p| p.upper_half().from_afar(8));
        let mean = Change::between(&a, &b).ok_or("another size")?.mean;
        println!("{mean:.2} apart, {most} at most");
        return if mean <= most.parse()? {
            Ok(())
        } else {
            Err("they aren't alike".into())
        };
    }
    let [before, after, out] = &folders[..] else {
        return Err("usage: pictures BEFORE AFTER OUT".into());
    };
    let [before, after, out] = [before, after, out].map(Path::new);
    fs::create_dir_all(out)?;
    let mut names: Vec<String> = fs::read_dir(after)?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".png"))
        .collect();
    names.sort();
    println!("| picture | of it one sees change | mean difference, of 255 | |");
    println!("| --- | --- | --- | --- |");
    for name in names {
        let (before, after) = (before.join(&name), after.join(&name));
        println!("{}", line(&name, &before, &after, out)?);
    }
    Ok(())
}
