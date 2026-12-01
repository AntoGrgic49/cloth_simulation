//! floor collision

use crate::entities::entities::Particle;

const MARGIN: f32 = 0.04;

const FRICTION: f32 = 0.3;

fn apply_friction(previous: &mut f32, position: f32) {
    *previous = position - (position - *previous) * (1.0 - FRICTION);
}

pub fn collide_with_floor(particle: &mut Particle, floor_y: f32) {
    let min_y = floor_y + MARGIN;

    if particle.position.y < min_y {  //if is under, put on
        particle.position.y = min_y;
        apply_friction(&mut particle.previous_position.x, particle.position.x);
        apply_friction(&mut particle.previous_position.z, particle.position.z);
    }
}