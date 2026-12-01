//! converts forceson particles to delta positions

use crate::entities::entities::{Particle, Position};

const DAMPING: f32 = 0.98; //with no damping the cloth keeps mooving even when no external forces are applied (micro corrction of inner forces propagate, 0.98 seems the best value).

pub fn verlet(particle: &mut Particle, force: Position, dt: f32) { //verlet is one of the two teqniques to do cloth simulation, the other is euler where you activly thret inner spring as forces --> euler is less stable so i chose verlet
    let ax = force.x / particle.mass; //F = m * a --> get acceleration
    let ay = force.y / particle.mass;
    let az = force.z / particle.mass;

    let current = particle.position;
    let previous = particle.previous_position;
    let dt2 = dt * dt;

    particle.position = Position {
        x: current.x + (current.x - previous.x) * DAMPING + ax * dt2,  //pos = x + v*t + a*t^2 --> v*t = m/s*s = m (distance ) = cur - prev
        y: current.y + (current.y - previous.y) * DAMPING + ay * dt2,  //we damp the velocity 
        z: current.z + (current.z - previous.z) * DAMPING + az * dt2,
    };
    particle.previous_position = current;
}