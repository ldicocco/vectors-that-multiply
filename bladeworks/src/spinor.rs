//! The spin of an electron, every other system with two states, and the electron of
//! Dirac (Volume 3, Chapters 13 to 15).
//!
//! The state of a spin is an [`Even3`]: a rotor of space, possibly with a length. The
//! state of Dirac's electron is an even element of the algebra of spacetime.

use std::f64::consts::PI;

use crate::plane::Even2;
use crate::space::{Bivector3, Even3, Rotor3, Vector3};
use crate::spacetime::Spacetime;

// ANCHOR: column
/// The two complex numbers of a state in the notation of Pauli.
///
/// The complex numbers of this library are the [`Even2`] of the plane.
pub fn column(state: Even3) -> [Even2; 2] {
    let Bivector3 { yz, zx, xy } = state.bivector;
    [Even2::new(state.scalar, xy), Even2::new(-zx, yz)]
}

/// The state that belongs to two complex numbers.
pub fn from_column([up, down]: [Even2; 2]) -> Even3 {
    Even3 {
        scalar: up.scalar,
        bivector: Bivector3::new(down.bivector.xy, -down.scalar, up.bivector.xy),
    }
}
// ANCHOR_END: column

// ANCHOR: spin
/// The direction of the spin, `ψ e3 ψ̃`. Its length is the density of the state.
pub fn spin(state: Even3) -> Vector3 {
    (state * Vector3::E3 * state.reverse()).vector
}

/// A state with its spin along a direction, or `None` for the vector zero.
pub fn state_along(direction: Vector3) -> Option<Even3> {
    let n = direction.normalized()?;
    // There is no shortest way from `e3` to `-e3`. Take the one over `e1`.
    let turn =
        Rotor3::between(Vector3::E3, n).or_else(|| Rotor3::new(Bivector3::E31, PI))?;
    Some(turn.into())
}
// ANCHOR_END: spin

// ANCHOR: amplitude
/// The amplitude `⟨a|b⟩`: how much of the state `a` is in the state `b`.
pub fn amplitude(a: Even3, b: Even3) -> Even2 {
    let product = a.reverse() * b;
    Even2::new(product.scalar, product.bivector.xy)
}
// ANCHOR_END: amplitude

// ANCHOR: measure
/// The part of a state that is "up" along the unit vector `n`: `½(ψ + n ψ e3)`.
pub fn part_along(state: Even3, n: Vector3) -> Even3 {
    (state + n * state * Vector3::E3) * 0.5
}

/// The probability of the answer "up" along the unit vector `n`.
pub fn probability(state: Even3, n: Vector3) -> f64 {
    part_along(state, n).length_squared() / state.length_squared()
}
// ANCHOR_END: measure

// ANCHOR: precession
/// What a constant field does to a spin in some time: `e^(IBt/2)`.
///
/// The field is given as `κB`, the rate of turning, with the gyromagnetic ratio `κ`.
pub fn precession(field: Vector3, time: f64) -> Rotor3 {
    // For a positive ratio, the spin turns clockwise around the field.
    Rotor3::exp(field.plane() * -time)
}
// ANCHOR_END: precession

// ANCHOR: dirac
/// The plane that takes the place of the imaginary unit: `Iσ3 = γ2 γ1`.
pub fn phase_plane() -> Spacetime {
    Spacetime::basis(2) * Spacetime::basis(1)
}

/// The phase factor `e^(φ Iσ3)`. It belongs on the right side of a state.
pub fn phase(angle: f64) -> Spacetime {
    let (sin, cos) = angle.sin_cos();
    phase_plane() * sin + Spacetime::from(cos)
}

/// The flow of the probability, `ψ γ0 ψ̃`.
pub fn flow(state: Spacetime) -> Spacetime {
    state * Spacetime::basis(0) * state.reverse()
}
// ANCHOR_END: dirac

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algebra::Sta;
    use crate::assert_close;
    use crate::random::Random;
    use crate::versor::Versor;

    fn state(random: &mut Random) -> Even3 {
        Even3 {
            scalar: random.between(-1.0, 1.0),
            bivector: random.vector3().plane() * 0.1,
        }
    }

    #[test]
    fn a_column_is_the_same_state() {
        let mut random = Random::new(1301);
        let psi = state(&mut random);
        assert_eq!(from_column(column(psi)), psi);
        // Up and down along `e3`.
        let up = [Even2::ONE, Even2::from(0.0)];
        assert_eq!(column(state_along(Vector3::E3).unwrap()), up);
        let down = [Even2::from(0.0), Even2::ONE];
        assert_close!(state_along(-Vector3::E3).unwrap(), from_column(down));
        assert_eq!(state_along(Vector3::default()), None);
    }

    #[test]
    fn the_spin_has_the_length_of_the_density() {
        let mut random = Random::new(1303);
        for _ in 0..20 {
            let psi = state(&mut random);
            assert_close!(spin(psi).length(), psi.length_squared());
            let n = random.vector3().normalized().unwrap();
            assert_close!(spin(state_along(n).unwrap()), n);
        }
    }

    #[test]
    fn a_spin_precesses_around_the_field() {
        let mut random = Random::new(1401);
        let (field, s) = (random.vector3() * 0.1, random.vector3());
        // `ds/dt = s × κB`, from a very short time.
        let dt = 1e-6;
        let later = precession(field, dt).rotate(s);
        let rate = (later - precession(field, -dt).rotate(s)) / (2.0 * dt);
        assert!((rate - s.cross(field)).length() < 1e-8);
        assert_close!(precession(field, 5.0).rotate(field), field);
    }

    #[test]
    fn the_probabilities_follow_from_the_spin() {
        let mut random = Random::new(1305);
        for _ in 0..20 {
            let psi = state(&mut random);
            let n = random.vector3().normalized().unwrap();
            let s = spin(psi) / psi.length_squared();
            assert_close!(probability(psi, n), (1.0 + n.dot(s)) / 2.0);
            assert_close!(probability(psi, n) + probability(psi, -n), 1.0);
            // The same number from the amplitude.
            let up = amplitude(state_along(n).unwrap(), psi).length_squared();
            assert_close!(up / psi.length_squared(), probability(psi, n));
            // What is left after the answer "up" has its spin along `n`.
            let left = part_along(psi, n);
            assert_close!(spin(left), n * left.length_squared());
        }
    }

    #[test]
    fn the_flow_of_a_rotor_is_a_velocity_and_does_not_depend_on_the_phase() {
        let mut random = Random::new(15);
        for _ in 0..50 {
            let boost = Versor::<Sta>::boost(random.vector3() * 0.1);
            let state = Spacetime::from(boost) * phase(random.between(-3.0, 3.0));
            assert_close!(flow(state), boost.velocity());
        }
        assert_close!(phase(PI), Spacetime::from(-1.0));
    }
}
