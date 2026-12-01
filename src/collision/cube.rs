//! cube collision

use crate::entities::entities::{Particle, Position};

const MARGIN: f32 = 0.04; //for edjes

const FRICTION: f32 = 0.3; //oterwise slips

fn apply_friction(previous: &mut f32, position: f32) { //correct past cause we need vel to change, but current pos should be correct
    *previous = position - (position - *previous) * (1.0 - FRICTION);
}

pub fn collide_with_cube(particle: &mut Particle, center: Position, length: f32) {
    let half = length / 2.0 + MARGIN;

    let dx = particle.position.x - center.x; //particle position relative to cube
    let dy = particle.position.y - center.y;
    let dz = particle.position.z - center.z;

    
    if dx.abs() >= half || dy.abs() >= half || dz.abs() >= half { //outside on at least one axis --> the particle is not in the cube
        return;
    }

    
    let px = half - dx.abs(); //how deep the particle is inside, per axis --> the smallest = probably the side where it should be
    let py = half - dy.abs();
    let pz = half - dz.abs();


    if px < py && px < pz { //push out through the nearest face
        particle.position.x = center.x + half * dx.signum(); //signum gives the sign
        apply_friction(&mut particle.previous_position.y, particle.position.y); 
        apply_friction(&mut particle.previous_position.z, particle.position.z);
    } else if py < pz {
        particle.position.y = center.y + half * dy.signum();
        apply_friction(&mut particle.previous_position.x, particle.position.x);
        apply_friction(&mut particle.previous_position.z, particle.position.z);
    } else {
        particle.position.z = center.z + half * dz.signum();
        apply_friction(&mut particle.previous_position.x, particle.position.x);
        apply_friction(&mut particle.previous_position.y, particle.position.y);
    }
}