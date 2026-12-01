use macroquad::prelude::*;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

mod collision;
mod entities;
mod physics;
mod rendering;

use entities::entities::{create_cloth, Particle, Position};
use physics::simulation::update;
use rendering::renderer::{draw_controls, draw_scene, RenderMode};

const FPS: f64 = 60.0;

//wind
const START_WIND_STRENGTH: f32 = 0.0; //in x positive direction 

//cloth
const CLOTH_LENGTH: f32 = 5.0; //length of one side
const CLOTH_CENTER: Position = Position { x: 0.0, y: 3.0, z: 0.0 };
const CLOTH_DENSITY: usize = 80; //particles per side, total particle = cloth density^2
const CLOTH_ELASTICITY: f32 = 0.5; //0.0 = compleatly anaelastic, 1 = no strength
const CLOTH_MASS: f32 = 1.0; //total mass of cloth shared equally among all particles

//rendering
const START_RENDER_MODE: RenderMode = RenderMode::Surface;//Rendering mode

//settings sent from the main thread (UI) to the physics thread every frame
#[derive(Debug, Clone, Copy)]
struct Settings {
    wind_strength: f32,
    elasticity: f32,
}

#[macroquad::main("Cloth Simulation")]
async fn main() {
    let frame_duration = Duration::from_secs_f64(1.0 / FPS); 
    let dt = (1.0 / FPS) as f32;

    let cube_center = Position { x: 0.0, y: 0.0, z: 0.0 };
    let cube_length = 2.0;
    let floor_y = cube_center.y - cube_length / 2.0;

    //Create a cloth, then copy. 2 different onse, one for render, one for physics
    let mut render_cloth = create_cloth(CLOTH_LENGTH, CLOTH_CENTER, CLOTH_DENSITY, CLOTH_ELASTICITY, CLOTH_MASS);
    let mut physics_cloth = render_cloth.clone();

    //Opens two channels to comunicate between threads, one from render to physics for setting (sent at the beggining of each frame), one from physics to render with particles positions
    let (settings_tx, settings_rx) = mpsc::channel::<Settings>();
    let (particles_tx, particles_rx) = mpsc::channel::<(Vec<Particle>, Duration)>();

    //physics thread, waits for settings, computes one frame, sends the particles back
    //one physics makes always 600 simulations a second (second of simulation time), independedt of the framerate, so steps for frame is dynamic (calculated in simulation.rs)
    thread::spawn(move || {
        let mut time: f32 = 0.0; //simulated time in seconds (used for wind)

        for settings in settings_rx { //wait for the setting to be sent
            let start = Instant::now();

            physics_cloth.elasticity = settings.elasticity;
            update(&mut physics_cloth, dt, time, settings.wind_strength, cube_center, cube_length, floor_y);
            time += dt;

            let physics_time = start.elapsed(); //duration of physics frame

            //stop if the main thread is gone (window closed)
            if particles_tx.send((physics_cloth.particles.clone(), physics_time)).is_err() { //try send back, if can't abort
                break;
            }
        }
    });

    let mut render_mode = START_RENDER_MODE;
    let mut wind_strength = START_WIND_STRENGTH;

    //start the physics on the first frame
    settings_tx.send(Settings { wind_strength, elasticity: render_cloth.elasticity }).expect("physics thread stopped");

    //efficiency measure
    let mut physics_time = Duration::ZERO;
    let mut render_time = Duration::ZERO;
    let mut wait_time = Duration::ZERO;
    let mut frame_count = 0;


    //Iterate every frame, rendering happens every frame
    loop {
        let frame_start = Instant::now();

        //draw the current state
        draw_scene(&render_cloth, cube_center, cube_length, floor_y, render_mode);
        draw_controls(&mut render_mode, &mut wind_strength, &mut render_cloth.elasticity);
        next_frame().await; //flushes the fram to screen

        let after_render = Instant::now(); //duration of render frame

        //take the next state, waits if the physics is not done yet
        let (particles, frame_physics_time) = particles_rx.recv().expect("physics thread stopped");
        render_cloth.particles = particles;
        let after_wait = Instant::now();

        //let the physics start on the following frame with the current settings
        settings_tx
            .send(Settings { wind_strength, elasticity: render_cloth.elasticity })
            .expect("physics thread stopped");

        physics_time += frame_physics_time;
        render_time += after_render - frame_start;
        wait_time += after_wait - after_render;
        frame_count += 1;

        if frame_count == FPS as u32 {
            println!(
                "physics: {:.2} ms, rendering: {:.2} ms, waiting for physics: {:.2} ms (average per frame)",
                physics_time.as_secs_f64() * 1000.0 / frame_count as f64,
                render_time.as_secs_f64() * 1000.0 / frame_count as f64,
                wait_time.as_secs_f64() * 1000.0 / frame_count as f64,
            );
            physics_time = Duration::ZERO;
            render_time = Duration::ZERO;
            wait_time = Duration::ZERO;
            frame_count = 0;
        }

        //sleep till next frame
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            thread::sleep(frame_duration - elapsed);
        }
    }
}