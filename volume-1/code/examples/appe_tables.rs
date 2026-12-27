// harness: run
//! The multiplication tables of Appendix E, printed by the library.
//!
//! Run with: `cargo run --example appe_tables`

use bladeworks::Algebra;
use bladeworks::algebra::{G2, G3, Pga2, blade_name, blade_product, blades};

/// Prints the table of an algebra: the row's blade times the column's blade.
fn table<A: Algebra>(title: &str) {
    let width = A::BASIS.len() + 3;
    let cell = |text: String| format!("{text:>width$}");
    let name = |sign, blade| match (sign, blade_name::<A>(blade).as_str()) {
        (0, _) => "0".to_owned(),
        (1, "") => "1".to_owned(),
        (_, "") => "-1".to_owned(),
        (1, name) => name.to_owned(),
        (_, name) => format!("-{name}"),
    };
    let blades = blades::<A>();
    let heads: String = blades.iter().map(|&b| cell(name(1, b))).collect();
    println!("{title}\n{}  |{heads}", cell(String::new()));
    println!("{}", "-".repeat((blades.len() + 1) * width + 3));
    for &row in &blades {
        let cells: String = blades
            .iter()
            .map(|&column| blade_product::<A>(row, column))
            .map(|(sign, blade)| cell(name(sign, blade)))
            .collect();
        println!("{}  |{cells}", cell(name(1, row)));
    }
    println!();
}

fn main() {
    table::<G2>("G2: the plane");
    table::<G3>("G3: space");
    table::<Pga2>("Pga2: the projective plane");
}
