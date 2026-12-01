//! defines the simulation steps

use crate::collision::cube::collide_with_cube;
use crate::collision::floor::collide_with_floor;
use crate::entities::entities::{Cloth, Position};

use super::constraints::satisfy_springs;
use super::forces::total_force;
use super::integration::verlet;

//the simulation needs at least 1200 constrains passes each sec to be realistic, so we need a dt of 1/600 (2 iteration for every dt)
const MAX_PHYSICS_DT: f32 = 1.0 / 600.0;
const CONSTRAINT_ITERATIONS: usize = 2;

//elasticity is defined as the fraction of strech left after this much time --> time dependet
const ELASTICITY_REFERENCE_TIME: f32 = 1.0 / 60.0;

//stiffness/dt so that elasticity in 1 sec is correct
fn per_pass_stiffness(elasticity: f32, step_dt: f32) -> f32 {
    let passes = CONSTRAINT_ITERATIONS as f32 * (ELASTICITY_REFERENCE_TIME / step_dt);
    1.0 - elasticity.powf(1.0 / passes)
}

pub fn update( //add stiftness and change dt, time, wind strength to be proportional to particle num and simulation time
    cloth: &mut Cloth,
    dt: f32,
    time: f32,
    wind_strength: f32,
    cube_center: Position,
    cube_length: f32,
    floor_y: f32,
) {
    //as many steps as needed so that none is longer than MAX_PHYSICS_DT
    let steps = (dt / MAX_PHYSICS_DT).ceil().max(1.0) as usize; //lenth (in real time) of one frame/how much length in time at max is one step == how many steps i need in one frame
    let step_dt = dt / steps as f32; //length in time of one step

    let stiffness = per_pass_stiffness(cloth.elasticity, step_dt);

    //wind_strength is the total force on the cloth; distributed in all particles
    let particle_wind = wind_strength / cloth.particles.len() as f32;

    for i in 0..steps {
        let step_starting_time = time + i as f32 * step_dt;
        step(cloth, step_dt, step_starting_time, particle_wind, stiffness, cube_center, cube_length, floor_y);
    }
}

fn step(
    cloth: &mut Cloth,
    dt: f32,
    time: f32,
    wind_strength: f32,
    stiffness: f32,
    cube_center: Position,
    cube_length: f32,
    floor_y: f32,
) {

    //calculate forces once, then check internal constrains and collision twice
    for particle in &mut cloth.particles { //forces --> first check
        let force = total_force(particle, time, wind_strength);
        verlet(particle, force, dt);
    }

    for _ in 0..CONSTRAINT_ITERATIONS { //spring forces (structure of cloth)
        satisfy_springs(cloth, stiffness);
        for particle in &mut cloth.particles {     //collisions
            collide_with_cube(particle, cube_center, cube_length);
            collide_with_floor(particle, floor_y);
        }

    }

    

}