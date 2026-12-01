//! computes gravity and wind forces on particles

use crate::entities::entities::{Particle, Position};

const GRAVITY: f32 = -9.81;

//wind blows along x
const WIND_DIRECTION: Position = Position { x: 1.0, y: 0.0, z: 0.0 };
const GUST_FREQUENCY: f32 = 1.5;     // how fast gusts come and go over time
const GUST_SPATIAL_SCALE: f32 = 1.0; // how quickly the gust phase changes along x

fn gravity(particle: &Particle) -> Position {
    Position {
        x: 0.0,
        y: particle.mass * GRAVITY, //mass * acceleration == force
        z: 0.0,
    }
}

fn wind(particle: &Particle, time: f32, wind_strength: f32) -> Position { //modeled as a sin function in x direction
    let phase = time * GUST_FREQUENCY - particle.position.x * GUST_SPATIAL_SCALE; //phi
    let strength = wind_strength * (1.0 + 0.5 * phase.sin()); //W_strength * (1 to 0)

    Position { 
        x: WIND_DIRECTION.x * strength,
        y: WIND_DIRECTION.y * strength,  //in case i want to change direction
        z: WIND_DIRECTION.z * strength,
    }
}

pub fn total_force(particle: &Particle, time: f32, wind_strength: f32) -> Position {
    let g = gravity(particle);
    let w = wind(particle, time, wind_strength);

    Position {
        x: g.x + w.x,
        y: g.y + w.y,
        z: g.z + w.z,
    }
}