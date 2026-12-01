//! renders the graphics

use macroquad::hash;
use macroquad::prelude::*;
use macroquad::ui::{root_ui, widgets};

use crate::entities::entities::{Cloth, Position};

const FLOOR_SIZE: f32 = 12.0;

const BACKGROUND_COLOR: Color = Color::new(0.80, 0.88, 0.94, 1.0); //light blue
const FLOOR_COLOR: Color = Color::new(0.72, 0.84, 0.70, 1.0); //light green
const CUBE_COLOR: Color = Color::new(0.60, 0.61, 0.63, 1.0);  //gray
const CUBE_EDGE_COLOR: Color = Color::new(0.44, 0.45, 0.47, 1.0); //dark gray
const CLOTH_COLOR: Color = Color::new(0.52, 0.40, 0.64, 1.0); //purple

//lighting
const LIGHT_DIRECTION: Vec3 = Vec3::new(0.4, 1.0, 0.3); //light direction
const AMBIENT: f32 = 0.45; //brightness of surfaces facing away from the light
const DIFFUSE: f32 = 0.55; //extra brightness of surfaces facing the light

//Can't draw more than 5k geometries at once, so 1600 triangles * 3 vertices = 4800
const TRIANGLES_PER_CHUNK: usize = 1600;

const WIND_SLIDER_MAX: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderMode {
    Surface,   //triangle mesh
    Wireframe, //springs as lines
}

fn to_vec3(p: Position) -> Vec3 { //convers my position to vec3
    vec3(p.x, p.y, p.z)
}

//darkens a color depending on how much the surface faces the light (0.0 to 1.0)
fn shade(color: Color, facing: f32) -> Color {
    let brightness = AMBIENT + DIFFUSE * facing;
    Color::new(color.r * brightness, color.g * brightness, color.b * brightness, color.a)
}

pub fn draw_scene(cloth: &Cloth, cube_center: Position, cube_length: f32, floor_y: f32, mode: RenderMode) {
    clear_background(BACKGROUND_COLOR);

    set_camera(&Camera3D {
        position: vec3(6.0, 6.0, 6.0),
        target: vec3(0.0, 1.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),  //whatdirection is up
        ..Default::default()
    });

    let light = LIGHT_DIRECTION.normalize();

    draw_floor(floor_y);
    draw_cube_shape(cube_center, cube_length, light);

    match mode {
        RenderMode::Surface => draw_cloth(cloth, light), //needs light but more efficient calculations
        RenderMode::Wireframe => draw_cloth_lines(cloth), //no need for light
    }
}

//clickable panel to change settings while running; writes directly into variable
pub fn draw_controls(mode: &mut RenderMode, wind_strength: &mut f32, elasticity: &mut f32) {
    set_default_camera();

    //hash!() computes an hash based on it's position on source code --> a specific hash is always the same (need to recognize if slider has been moved)
    widgets::Window::new(hash!(), vec2(10.0, 10.0), vec2(320.0, 110.0)).label("Controls").ui(&mut *root_ui(), |ui| { //root_ui() returns a guard to the global ui, then the closure sets the widgets
            ui.slider(hash!(), "wind", -WIND_SLIDER_MAX..WIND_SLIDER_MAX, wind_strength);
            ui.slider(hash!(), "elasticity", 0.0..1.0, elasticity);

            let mut wireframe = *mode == RenderMode::Wireframe;
            ui.checkbox(hash!(), "wireframe", &mut wireframe);
            *mode = if wireframe { RenderMode::Wireframe } else { RenderMode::Surface };
        });
}

fn draw_floor(floor_y: f32) {
    draw_plane(vec3(0.0, floor_y, 0.0), vec2(FLOOR_SIZE / 2.0, FLOOR_SIZE / 2.0), None, FLOOR_COLOR);
}

fn draw_cube_shape(center: Position, length: f32, light: Vec3) {
    let c = to_vec3(center);
    let half = length / 2.0;

    //for each face: normal, u, v
    let faces = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::NEG_X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::X, Vec3::Y),
    ];

    let mut vertices: Vec<Vertex> = Vec::with_capacity(24); //6 faces * 4 corners each. Can't overlap cause corner from one face has different color than on other face 
    let mut indices: Vec<u16> = Vec::with_capacity(36); //6 faces, 2 triangles pro face, 3 indices pro triangle 

    for (normal, u, v) in faces {
        //calculate color for each face
        let color = shade(CUBE_COLOR, normal.dot(light).max(0.0));
        let face_center = c + normal * half;

        let corners = [
            face_center - u * half - v * half,
            face_center + u * half - v * half,
            face_center + u * half + v * half,
            face_center - u * half + v * half,
        ];

        let start = vertices.len() as u16;
        for p in corners {
            vertices.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, color));
        }
        indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]); //pushes each slice element in vec
    }

    draw_mesh(&Mesh { vertices, indices, texture: None });
    draw_cube_wires(c, vec3(length, length, length), CUBE_EDGE_COLOR); //draw edjes of cube
}

fn draw_cloth(cloth: &Cloth, light: Vec3) {
    let positions: Vec<Vec3> = cloth.particles.iter().map(|p| to_vec3(p.position)).collect();

    //normals --> vec where each element's value correspond to the average normal of all triangle's normal the particle with the same index as the element is linked to.
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for &[a, b, c] in &cloth.triangles {
        let normal = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        normals[a] += normal;
        normals[b] += normal;
        normals[c] += normal;
    }

    //color per particle, computed once and reused by every triangle that touches it
    let colors: Vec<Color> = normals.iter().map(|n| {
            let facing = n.normalize_or_zero().dot(light).abs(); //normalize, dot product, abs
            shade(CLOTH_COLOR, facing)
        }).collect();

    for chunk in cloth.triangles.chunks(TRIANGLES_PER_CHUNK) { //devides the triangles so that the drawing elements don't exceede 5k
        let mut vertices: Vec<Vertex> = Vec::with_capacity(chunk.len() * 3);

        for triangle in chunk {
            for &i in triangle {
                let p = positions[i];
                vertices.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, colors[i])); //already in ordere
            }
        }

        let indices: Vec<u16> = (0..vertices.len() as u16).collect(); //needed for draw_mesh(), since vertices is already ordered normal increment

        draw_mesh(&Mesh { vertices, indices, texture: None });
    }
}

fn draw_cloth_lines(cloth: &Cloth) {
    for spring in &cloth.springs {
        let a = to_vec3(cloth.particles[spring.a as usize].position);
        let b = to_vec3(cloth.particles[spring.b as usize].position);
        draw_line_3d(a, b, CLOTH_COLOR);
    }
}