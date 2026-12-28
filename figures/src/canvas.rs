//! A small SVG writer for geometric figures.
//!
//! Positions are vectors of the plane, in the figure's own units, with `e2` pointing
//! up. Numbers are rounded to two decimals, so that the files are the same on every
//! machine.

use std::fmt::{self, Write};

use bladeworks::plane::{Rotor2, Vector2};

/// The colors of the book, one per kind of object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Vector,
    Bivector,
    Motion,
    Neutral,
    Faint,
}

impl Color {
    fn hex(self) -> &'static str {
        match self {
            Self::Vector => "#1d4ed8",
            Self::Bivector => "#15803d",
            Self::Motion => "#c2410c",
            Self::Neutral => "#475569",
            Self::Faint => "#cbd5e1",
        }
    }
}

/// Where a label sits relative to its position.
#[derive(Clone, Copy, Debug)]
pub enum Anchor {
    Left,
    Center,
    Right,
}

/// A drawing, `width` by `height` units large.
#[derive(Clone, Debug)]
pub struct Canvas {
    /// The lower left corner.
    corner: Vector2,
    size: Vector2,
    /// Points per unit.
    scale: f64,
    body: String,
}

impl Canvas {
    pub fn new(corner: Vector2, size: Vector2, scale: f64) -> Self {
        Self {
            corner,
            size,
            scale,
            body: String::new(),
        }
    }

    /// The position in SVG's coordinates, whose second axis points down.
    fn place(&self, position: Vector2) -> Point {
        let from_corner = position - self.corner;
        Point(
            from_corner.x * self.scale,
            (self.size.y - from_corner.y) * self.scale,
        )
    }

    fn write(&mut self, element: fmt::Arguments) {
        // Writing to a `String` cannot fail.
        self.body.write_fmt(element).expect("a string grows");
        self.body.push('\n');
    }

    fn points(&self, points: impl IntoIterator<Item = Vector2>) -> String {
        let places = points.into_iter().map(|p| self.place(p).to_string());
        places.collect::<Vec<_>>().join(" ")
    }

    pub fn line(&mut self, from: Vector2, to: Vector2, color: Color) {
        self.path([from, to], color, 1.4, "");
    }

    /// A thick line, such as a link of a machine.
    pub fn bar(&mut self, from: Vector2, to: Vector2, color: Color) {
        self.path([from, to], color, 5.0, "");
    }

    pub fn dashed(&mut self, from: Vector2, to: Vector2, color: Color) {
        self.path([from, to], color, 1.0, "4 3");
    }

    pub fn curve(&mut self, points: impl IntoIterator<Item = Vector2>, color: Color) {
        self.path(points, color, 1.6, "");
    }

    /// Many short lines in one stroke, such as the pieces of a contour.
    pub fn pieces(
        &mut self,
        pieces: impl IntoIterator<Item = [Vector2; 2]>,
        color: Color,
    ) {
        let lines = pieces
            .into_iter()
            .map(|[a, b]| format!("M{}L{}", self.place(a), self.place(b)));
        let lines = lines.collect::<String>();
        self.write(format_args!(
            r#"<path d="{lines}" stroke="{}" stroke-width="1.4" stroke-linecap="round"/>"#,
            color.hex()
        ));
    }

    fn path(
        &mut self,
        points: impl IntoIterator<Item = Vector2>,
        color: Color,
        width: f64,
        dashes: &str,
    ) {
        let points = self.points(points);
        self.write(format_args!(
            r#"<polyline points="{points}" fill="none" stroke="{}" stroke-width="{width}" stroke-dasharray="{dashes}" stroke-linejoin="round" stroke-linecap="round"/>"#,
            color.hex()
        ));
    }

    /// A filled area, with a thin outline.
    pub fn area(&mut self, corners: impl IntoIterator<Item = Vector2>, color: Color) {
        let points = self.points(corners);
        self.write(format_args!(
            r#"<polygon points="{points}" fill="{0}" fill-opacity="0.16" stroke="{0}" stroke-width="0.8" stroke-linejoin="round"/>"#,
            color.hex()
        ));
    }

    /// Many rectangles in one color, each from a lower left to an upper right corner.
    pub fn cells(
        &mut self,
        cells: impl IntoIterator<Item = [Vector2; 2]>,
        color: Color,
        opacity: f64,
    ) {
        let cells = cells.into_iter().map(|[low, high]| {
            let (low, high) = (self.place(low), self.place(high));
            let [x, y] = [low.0, high.1];
            let [width, height] = [high.0 - low.0, low.1 - high.1];
            format!("M{x:.2},{y:.2}h{width:.2}v{height:.2}h-{width:.2}z")
        });
        let cells = cells.collect::<String>();
        self.write(format_args!(
            r#"<path d="{cells}" fill="{}" fill-opacity="{opacity}"/>"#,
            color.hex()
        ));
    }

    /// A filled area with a hole in it.
    pub fn area_with_hole(
        &mut self,
        outside: impl IntoIterator<Item = Vector2>,
        hole: impl IntoIterator<Item = Vector2>,
        color: Color,
    ) {
        let (outside, hole) = (self.points(outside), self.points(hole));
        self.write(format_args!(
            r#"<path d="M{outside}Z M{hole}Z" fill-rule="evenodd" fill="{0}" fill-opacity="0.16" stroke="{0}" stroke-width="0.8" stroke-linejoin="round"/>"#,
            color.hex()
        ));
    }

    /// An arrow whose tip ends exactly at `to`.
    pub fn arrow(&mut self, from: Vector2, to: Vector2, color: Color) {
        let Some(direction) = (to - from).normalized() else {
            return;
        };
        self.path([from, to - direction * (6.0 / self.scale)], color, 2.0, "");
        self.tip(to, direction, color);
    }

    /// An arrowhead at `at` that points along the unit vector `direction`.
    fn tip(&mut self, at: Vector2, direction: Vector2, color: Color) {
        let back = at - direction * (10.0 / self.scale);
        let side = Rotor2::new(std::f64::consts::FRAC_PI_2).rotate(direction)
            * (3.8 / self.scale);
        let points = self.points([at, back + side, back - side]);
        self.write(format_args!(
            r#"<polygon points="{points}" fill="{}"/>"#,
            color.hex()
        ));
    }

    /// An arc with an arrowhead, from one angle to another, in radians.
    pub fn turn(
        &mut self,
        center: Vector2,
        radius: f64,
        from: f64,
        to: f64,
        color: Color,
    ) {
        let at = |angle: f64| center + radius * Vector2::new(angle.cos(), angle.sin());
        let steps = 48;
        let along = |i: i32| from + (to - from) * f64::from(i) / f64::from(steps);
        self.path((0..=steps).map(|i| at(along(i))), color, 1.6, "");
        // The tip follows the chord of its own length, not the tangent.
        let before = to - (to - from).signum() * (8.0 / self.scale / radius);
        if let Some(direction) = (at(to) - at(before)).normalized() {
            self.tip(at(to), direction, color);
        }
    }

    pub fn dot(&mut self, at: Vector2, color: Color) {
        let Point(x, y) = self.place(at);
        self.write(format_args!(
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="3" fill="{}"/>"#,
            color.hex()
        ));
    }

    /// Many tiny dots.
    pub fn specks(&mut self, points: impl IntoIterator<Item = Vector2>, color: Color) {
        let marks = points.into_iter().map(|p| format!("M{}h0", self.place(p)));
        let marks = marks.collect::<String>();
        self.write(format_args!(
            r#"<path d="{marks}" stroke="{}" stroke-width="1.5" stroke-linecap="round"/>"#,
            color.hex()
        ));
    }

    /// A label. Mathematics uses Unicode's bold and italic letters: 𝐚, 𝐞₁, θ.
    pub fn label(&mut self, at: Vector2, text: &str, anchor: Anchor, color: Color) {
        let Point(x, y) = self.place(at);
        let anchor = match anchor {
            Anchor::Left => "start",
            Anchor::Center => "middle",
            Anchor::Right => "end",
        };
        self.write(format_args!(
            r#"<text x="{x:.2}" y="{:.2}" text-anchor="{anchor}" fill="{}">{text}</text>"#,
            y + 4.5,
            color.hex()
        ));
    }

    /// The complete SVG document.
    pub fn into_svg(self) -> String {
        let Vector2 { x, y } = self.size * self.scale;
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{x:.0}\" height=\"{y:.0}\" \
             viewBox=\"0 0 {x:.0} {y:.0}\" font-family=\"STIX Two Math, Cambria Math, serif\" \
             font-size=\"14\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n{}</svg>\n",
            self.body
        )
    }
}

/// A position in SVG's coordinates.
struct Point(f64, f64);

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Adding 0.0 turns a rounded -0 into 0.
        let round = |x: f64| (x * 100.0).round() / 100.0 + 0.0;
        write!(f, "{:.2},{:.2}", round(self.0), round(self.1))
    }
}
