//! Reads a scene from a text file. README.md shows how to write one.
//!
//! The file is a list of blocks. The first line of a block says what it is,
//! and the indented lines below it say more, each beginning with a key.

use crate::camera::View;
use crate::material::Material;
use crate::object::Object;
use crate::picture::{Picture, check_size};
use crate::render::Settings;
use crate::shapes::{Block, Cone, Plane, Quad, Shape, Sphere, Triangle, in_line};
use crate::srgb;
use crate::texture::Texture;
use crate::vec3::{Color, Vec3};
use crate::world::{Sky, World};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Scene {
    pub settings: Settings,
    pub view: View,
    pub sky: Sky,
    pub objects: Vec<Object>,
}

/// What a file has if it does not say otherwise.
impl Default for Scene {
    fn default() -> Scene {
        Scene {
            settings: Settings {
                width: 960,
                height: 540,
                samples: 100,
                bounces: 50,
                seed: 1,
                threads: 1,
            },
            view: View::default(),
            sky: Sky::default(),
            objects: Vec::new(),
        }
    }
}

impl Scene {
    pub fn open(path: &Path) -> Result<Scene, String> {
        let name = path.display();
        let bytes = fs::read(path).map_err(|error| format!("could not read {name}: {error}"))?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{name} is not a text file"))?;
        let folder = path.parent().unwrap_or(Path::new(""));
        Scene::read(&text, folder).map_err(|error| format!("{name}, {error}"))
    }

    /// The names of pictures in the text start from the folder. An error
    /// begins with the number of the line that it is about.
    pub fn read(text: &str, folder: &Path) -> Result<Scene, String> {
        // Some editors put an invisible mark in front.
        let blocks = blocks(text.trim_start_matches('\u{feff}'))?;
        // The materials first, so that they can stand anywhere in the file.
        let mut pictures = Pictures {
            folder,
            read: BTreeMap::new(),
        };
        let mut materials = BTreeMap::new();
        for block in blocks.iter().filter(|block| block.kind == "material") {
            let (name, material) = read_material(block, &mut pictures)?;
            if materials.insert(name, material).is_some() {
                return block.error(format!("there is another material \"{name}\" before this"));
            }
        }

        let mut scene = Scene::default();
        let mut seen = Vec::new();
        for block in &blocks {
            match block.kind {
                "material" => continue,
                "picture" => scene.settings = read_settings(block)?,
                "camera" => scene.view = read_view(block)?,
                "sky" => scene.sky = read_sky(block)?,
                _ => {
                    let shape = read_shape(block)?;
                    let material = pick_material(block, &materials)?;
                    scene.objects.push(Object::new(shape, material));
                    continue;
                }
            }
            if seen.contains(&block.kind) {
                return block.error(format!("this is the second \"{}\"", block.kind));
            }
            seen.push(block.kind);
        }
        Ok(scene)
    }

    pub fn world(&self) -> World {
        let mut world = World::new(self.objects.clone());
        world.sky = self.sky;
        world
    }
}

fn read_settings(block: &Lines) -> Result<Settings, String> {
    block.expect(&["size", "rays", "bounces", "seed"])?;
    let mut settings = Scene::default().settings;
    if let Some(line) = block.find("size") {
        [settings.width, settings.height] = line.whole_numbers()?;
        if settings.width == 0 || settings.height == 0 {
            return line.error("the width and the height must be above 0");
        }
        check_size(settings.width, settings.height).or_else(|error| line.error(error))?;
    }
    if let Some(line) = block.find("rays") {
        [settings.samples] = line.whole_numbers()?;
        if settings.samples == 0 {
            return line.error("the rays per pixel must be above 0");
        }
    }
    if let Some(line) = block.find("bounces") {
        [settings.bounces] = line.whole_numbers()?;
    }
    if let Some(line) = block.find("seed") {
        [settings.seed] = line.whole_numbers()?;
    }
    Ok(settings)
}

fn read_view(block: &Lines) -> Result<View, String> {
    block.expect(&["from", "to", "up", "view", "lens", "focus"])?;
    let usual = View::default();
    let from = block.vector("from")?.unwrap_or(usual.from);
    let to = block.vector("to")?.unwrap_or(usual.to);
    let view = View {
        from,
        to,
        up: block.vector("up")?.unwrap_or(usual.up),
        vertical_fov: block.number("view")?.unwrap_or(usual.vertical_fov),
        lens_radius: block.number("lens")?.unwrap_or(usual.lens_radius),
        focus_distance: block.number("focus")?.unwrap_or((to - from).length()),
    };
    view.check().or_else(|error| block.error(error))?;
    Ok(view)
}

fn read_sky(block: &Lines) -> Result<Sky, String> {
    block.expect(&["below", "above"])?;
    let usual = Sky::default();
    let read = |key, usual| match block.find(key) {
        Some(line) => line.only(Words::light),
        None => Ok(usual),
    };
    Ok(Sky {
        below: read("below", usual.below)?,
        above: read("above", usual.above)?,
    })
}

fn read_material<'a>(
    block: &Lines<'a>,
    pictures: &mut Pictures,
) -> Result<(&'a str, Material), String> {
    const KINDS: &str = "matt, metal, glass or light";
    let (name, kind) = match block.rest[..] {
        [] => return block.error("a material needs a name"),
        [name] => return block.error(format!("after \"{name}\" there must be {KINDS}")),
        [name, kind] => (name, kind),
        [_, _, more, ..] => return block.error(format!("\"{more}\" is too much here")),
    };
    let material = match kind {
        "matt" => {
            block.expect(&["color"])?;
            let color = block.need("color")?;
            Material::matt(color.only(|words| words.texture(pictures))?)
        }
        "metal" => {
            block.expect(&["color", "roughness"])?;
            let color = block.need("color")?;
            let color = color.only(|words| words.texture(pictures))?;
            let roughness = match block.find("roughness") {
                Some(line) => line.only(Words::share)?,
                None => 0.0,
            };
            Material::metal(color, roughness)
        }
        "glass" => {
            block.expect(&["index"])?;
            Material::glass(block.size("index")?.unwrap_or(1.5))
        }
        "light" => {
            block.expect(&["color"])?;
            Material::light(block.need("color")?.only(Words::light)?)
        }
        _ => return block.error(format!("\"{kind}\" is no kind of material, only {KINDS}")),
    };
    Ok((name, material))
}

fn pick_material(block: &Lines, materials: &BTreeMap<&str, Material>) -> Result<Material, String> {
    let line = block.need("material")?;
    let name = line.only(|words| words.next().ok_or("it needs the name of a material".into()))?;
    match materials.get(name) {
        Some(material) => Ok(material.clone()),
        None => {
            let names: Vec<&str> = materials.keys().copied().collect();
            line.error(format!(
                "there is no material \"{name}\", only these: {}",
                names.join(", ")
            ))
        }
    }
}

fn read_shape(block: &Lines) -> Result<Shape, String> {
    match block.kind {
        "sphere" => {
            block.expect(&["center", "radius", "material"])?;
            let center = block.vector("center")?.unwrap_or(Vec3::ZERO);
            Ok(Sphere::new(center, block.need_size("radius")?).into())
        }
        "plane" => {
            block.expect(&["point", "out", "material"])?;
            let point = block.vector("point")?.unwrap_or(Vec3::ZERO);
            let out = match block.find("out") {
                Some(line) => line.only(Words::direction)?,
                None => Vec3::new(0.0, 1.0, 0.0),
            };
            Ok(Plane::new(point, out).into())
        }
        "quad" => {
            block.expect(&["corner", "right", "up", "material"])?;
            let corner = block.need_vector("corner")?;
            let (right, up) = (block.need_vector("right")?, block.need_vector("up")?);
            if in_line(right, up) {
                return block.error("the sides of this quad are in line, or one has no length");
            }
            Ok(Quad::new(corner, right, up).into())
        }
        "triangle" => {
            block.expect(&["a", "b", "c", "material"])?;
            let a = block.need_vector("a")?;
            let (b, c) = (block.need_vector("b")?, block.need_vector("c")?);
            if in_line(b - a, c - a) {
                return block.error("the corners of this triangle are in line");
            }
            Ok(Triangle::new(a, b, c).into())
        }
        "block" => {
            block.expect(&["center", "size", "turn", "material"])?;
            let center = block.vector("center")?.unwrap_or(Vec3::ZERO);
            let size = block.need("size")?.only(|words| {
                let [width, height, depth] = [words.size(3)?, words.size(3)?, words.size(3)?];
                Ok(Vec3::new(width, height, depth))
            })?;
            let mut shape = Block::new(center, size);
            for line in block.lines.iter().filter(|line| line.key == "turn") {
                let (axis, degrees) =
                    line.only(|words| Ok((words.direction()?, words.number(1)?)))?;
                shape = shape.turned(axis, degrees);
            }
            Ok(shape.into())
        }
        "cylinder" => {
            block.expect(&["bottom", "top", "radius", "material"])?;
            let (bottom, top) = ends(block)?;
            Ok(Cone::cylinder(bottom, top, block.need_size("radius")?).into())
        }
        "cone" => {
            block.expect(&["bottom", "top", "radius", "top_radius", "material"])?;
            let (bottom, top) = ends(block)?;
            let radius = block.need("radius")?.only(Words::positive)?;
            let top_radius = match block.find("top_radius") {
                Some(line) => line.only(Words::positive)?,
                None => 0.0,
            };
            if radius + top_radius == 0.0 {
                return block.error("a cone needs a radius above 0 at one end");
            }
            Ok(Cone::new(bottom, top, radius, top_radius).into())
        }
        other => block.error(format!(
            "\"{other}\" is not known. There are picture, camera, sky and material, \
             and the shapes sphere, plane, quad, triangle, block, cylinder and cone. \
             What belongs to one of them must be indented"
        )),
    }
}

/// The ends of a cylinder or a cone.
fn ends(block: &Lines) -> Result<(Vec3, Vec3), String> {
    let (bottom, top) = (block.need_vector("bottom")?, block.need_vector("top")?);
    if bottom == top {
        return block.error("the bottom and the top are in the same place");
    }
    Ok((bottom, top))
}

/// The pictures that were read so far.
struct Pictures<'a> {
    folder: &'a Path,
    read: BTreeMap<PathBuf, Arc<Picture>>,
}

impl Pictures<'_> {
    fn get(&mut self, name: &str) -> Result<Arc<Picture>, String> {
        let path = self.folder.join(name);
        if let Some(picture) = self.read.get(&path) {
            return Ok(picture.clone());
        }
        let bytes = fs::read(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        let picture = Picture::read(&bytes)
            .map_err(|error| format!("{} can not be used: {error}", path.display()))?;
        let picture = Arc::new(picture);
        self.read.insert(path, picture.clone());
        Ok(picture)
    }
}

/// A block of the file.
struct Lines<'a> {
    number: usize,
    /// The first word, and what follows on the same line.
    kind: &'a str,
    rest: Vec<&'a str>,
    lines: Vec<Line<'a>>,
}

struct Line<'a> {
    number: usize,
    key: &'a str,
    values: Vec<&'a str>,
}

fn blocks(text: &str) -> Result<Vec<Lines<'_>>, String> {
    let mut blocks: Vec<Lines> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        let words = split(line).or_else(|reason| error_at(number, reason))?;
        let Some((&first, rest)) = words.split_first() else {
            continue;
        };
        if !line.starts_with(char::is_whitespace) {
            blocks.push(Lines {
                number,
                kind: first,
                rest: rest.to_vec(),
                lines: Vec::new(),
            });
        } else if let Some(block) = blocks.last_mut() {
            block.lines.push(Line {
                number,
                key: first,
                values: rest.to_vec(),
            });
        } else {
            return error_at(number, "this line is indented, but belongs to nothing");
        }
    }
    Ok(blocks)
}

/// The words of a line, without a comment. What stands between quotes is one
/// word.
fn split(line: &str) -> Result<Vec<&str>, String> {
    let mut words = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() && !rest.starts_with("//") {
        if let Some(quoted) = rest.strip_prefix('"') {
            let (word, after) = quoted
                .split_once('"')
                .ok_or("the second quote is missing")?;
            words.push(word);
            rest = after;
        } else {
            let space = rest.find(|c: char| c.is_whitespace() || c == '"');
            let end = space.unwrap_or(rest.len());
            let end = rest.find("//").map_or(end, |comment| comment.min(end));
            words.push(&rest[..end]);
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    Ok(words)
}

fn error_at<T>(line: usize, reason: impl AsRef<str>) -> Result<T, String> {
    Err(format!("line {line}: {}", reason.as_ref()))
}

impl<'a> Lines<'a> {
    fn error<T>(&self, reason: impl AsRef<str>) -> Result<T, String> {
        error_at(self.number, reason)
    }

    /// Checks that there are only these keys, and each once.
    fn expect(&self, keys: &[&str]) -> Result<(), String> {
        match self.rest.first() {
            // Those of a material are its name and its kind.
            Some(word) if self.kind != "material" => {
                return self.error(format!("\"{word}\" is too much here"));
            }
            _ => {}
        }
        for (i, line) in self.lines.iter().enumerate() {
            let key = line.key;
            if !keys.contains(&key) {
                return line.error(format!(
                    "\"{key}\" is not known here, only these: {}",
                    keys.join(", ")
                ));
            }
            // A block can be turned more than once.
            if key != "turn" && self.lines[..i].iter().any(|other| other.key == key) {
                return line.error(format!("\"{key}\" is there twice"));
            }
        }
        Ok(())
    }

    fn find(&self, key: &str) -> Option<&Line<'a>> {
        self.lines.iter().find(|line| line.key == key)
    }

    fn need(&self, key: &str) -> Result<&Line<'a>, String> {
        match self.find(key) {
            Some(line) => Ok(line),
            None => self.error(format!("this {} needs a line with \"{key}\"", self.kind)),
        }
    }

    fn number(&self, key: &str) -> Result<Option<f64>, String> {
        let line = self.find(key);
        line.map(|line| line.only(|words| words.number(1)))
            .transpose()
    }

    /// A number above 0.
    fn size(&self, key: &str) -> Result<Option<f64>, String> {
        let line = self.find(key);
        line.map(|line| line.only(|words| words.size(1)))
            .transpose()
    }

    fn need_size(&self, key: &str) -> Result<f64, String> {
        self.need(key)?.only(|words| words.size(1))
    }

    fn vector(&self, key: &str) -> Result<Option<Vec3>, String> {
        let line = self.find(key);
        line.map(|line| line.only(Words::vector)).transpose()
    }

    fn need_vector(&self, key: &str) -> Result<Vec3, String> {
        self.need(key)?.only(Words::vector)
    }
}

impl<'a> Line<'a> {
    fn error<T>(&self, reason: impl AsRef<str>) -> Result<T, String> {
        error_at(self.number, reason)
    }

    /// Reads the values. There must be nothing else in the line.
    fn only<T>(&self, read: impl FnOnce(&mut Words<'a>) -> Result<T, String>) -> Result<T, String> {
        let mut words = Words {
            words: self.values.clone().into_iter(),
        };
        let value = read(&mut words).or_else(|reason| self.error(reason))?;
        match words.next() {
            Some(word) => self.error(format!("\"{word}\" is too much here")),
            None => Ok(value),
        }
    }

    fn whole_numbers<T: FromStr + Copy + Default, const N: usize>(&self) -> Result<[T; N], String> {
        self.only(|words| {
            let mut numbers = [T::default(); N];
            for number in &mut numbers {
                let word = words.need("whole number", N)?;
                *number = word
                    .parse()
                    .map_err(|_| format!("\"{word}\" is not a whole number that can be used"))?;
            }
            Ok(numbers)
        })
    }
}

/// The values of a line that were not read yet.
struct Words<'a> {
    words: std::vec::IntoIter<&'a str>,
}

impl<'a> Words<'a> {
    fn next(&mut self) -> Option<&'a str> {
        self.words.next()
    }

    /// The next word. If there is none, the error says what there should be
    /// and how many of them.
    fn need(&mut self, what: &str, count: usize) -> Result<&'a str, String> {
        let end = if count == 1 { "" } else { "s" };
        self.next()
            .ok_or_else(|| format!("here must be {count} {what}{end}"))
    }

    /// One of `count` numbers that belong together. Those that can be
    /// squared twice without getting lost are enough for any scene.
    fn number(&mut self, count: usize) -> Result<f64, String> {
        let word = self.need("number", count)?;
        match word.parse::<f64>() {
            Ok(number) if number.is_finite() => {
                if number.abs() > 1e9 {
                    Err(format!("{word} is too large, 1e9 is the most"))
                } else if number != 0.0 && number.abs() < 1e-9 {
                    Err(format!("{word} is too close to 0, 1e-9 is the least"))
                } else {
                    Ok(number)
                }
            }
            _ => Err(format!("\"{word}\" is not a number")),
        }
    }

    fn vector(&mut self) -> Result<Vec3, String> {
        Ok(Vec3::new(self.number(3)?, self.number(3)?, self.number(3)?))
    }

    fn direction(&mut self) -> Result<Vec3, String> {
        match self.vector()? {
            Vec3::ZERO => Err("0 0 0 is no direction".to_string()),
            direction => Ok(direction),
        }
    }

    fn size(&mut self, count: usize) -> Result<f64, String> {
        match self.number(count)? {
            size if size > 0.0 => Ok(size),
            size => Err(format!("this must be above 0, not {size}")),
        }
    }

    fn positive(&mut self) -> Result<f64, String> {
        match self.number(1)? {
            number if number >= 0.0 => Ok(number),
            number => Err(format!("this must be 0 or more, not {number}")),
        }
    }

    fn share(&mut self) -> Result<f64, String> {
        match self.number(1)? {
            share if (0.0..=1.0).contains(&share) => Ok(share),
            share => Err(format!("this must be from 0 to 1, not {share}")),
        }
    }

    /// Red, green and blue, as three amounts of light or in the form #rrggbb.
    fn any_color(&mut self) -> Result<Color, String> {
        const FORMS: &str = "a colour is 3 numbers or has the form #ff8000";
        let first = self.words.as_slice().first().copied().unwrap_or_default();
        if let Some(digits) = first.strip_prefix('#') {
            self.next();
            let valid = digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
            return match u32::from_str_radix(digits, 16) {
                Ok(number) if valid => {
                    let [_, red, green, blue] = number.to_be_bytes().map(srgb::to_light);
                    Ok(Vec3::new(red, green, blue))
                }
                _ => Err(format!("\"{first}\" is not a colour: {FORMS}")),
            };
        }
        self.vector().map_err(|error| format!("{error}: {FORMS}"))
    }

    /// The colour of a lamp or the sky.
    fn light(&mut self) -> Result<Color, String> {
        let color = self.any_color()?;
        if color.min(Color::ZERO) != Color::ZERO {
            return Err("the parts of a light must be 0 or more".to_string());
        }
        Ok(color)
    }

    /// The colour of a surface.
    fn color(&mut self) -> Result<Color, String> {
        let color = self.any_color()?;
        let white = Vec3::new(1.0, 1.0, 1.0);
        if color.max(Color::ZERO).min(white) != color {
            return Err("the parts of the colour of a surface must be from 0 to 1".to_string());
        }
        Ok(color)
    }

    fn texture(&mut self, pictures: &mut Pictures) -> Result<Texture, String> {
        match self.words.as_slice().first() {
            Some(&"checks") => {
                self.next();
                let (one, other) = (self.color()?, self.color()?);
                Ok(Texture::checks(one, other, self.size(1)?))
            }
            Some(&"marble") => {
                self.next();
                let (stone, veins) = (self.color()?, self.color()?);
                Ok(Texture::marble(stone, veins, self.size(1)?))
            }
            Some(&"picture") => {
                self.next();
                let name = self.next().ok_or("here must be the name of a file")?;
                let (across, up) = if self.words.as_slice().is_empty() {
                    (1.0, 1.0)
                } else {
                    (self.size(2)?, self.size(2)?)
                };
                Ok(Texture::picture(pictures.get(name)?, across, up))
            }
            _ => Ok(Texture::from(self.color()?)),
        }
    }
}
