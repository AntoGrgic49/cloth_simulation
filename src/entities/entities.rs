//! Creation of the cloth and the cube

#[derive(Debug, Clone, Copy)] //auto-implement debug, clone and copy
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub position: Position,
    pub previous_position: Position, //used to derive velocity
    pub mass: f32,
}


//for later, maybe make diff elasticieties for each
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpringKind {
    Structural, //direct neighbors, for stretching
    Shear,      //diagonals
    Bend,       //two steps away,for bending
}


#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub a: u32,
    pub b: u32,
    pub rest_length: f32,
    pub kind: SpringKind,
}

#[derive(Debug, Clone)]
pub struct Cloth {
    pub particles: Vec<Particle>,
    pub springs: Vec<Spring>,
    pub triangles: Vec<[usize; 3]>, //surface of the cloth, used for rendering 
    pub elasticity: f32,
}

pub fn create_cube(length: f32, center: Position, mass: f32) -> Vec<Particle> {
    let half = length / 2.0;
    let mut cube: Vec<Particle> = Vec::new();

    for dx in [-half, half] {
        for dy in [-half, half] {
            for dz in [-half, half] {
                let position = Position {
                    x: center.x + dx,
                    y: center.y + dy,
                    z: center.z + dz,
                };
                cube.push(Particle {
                    position,
                    previous_position: position,
                    mass,
                });
            }
        }
    }

    cube
}

pub fn create_cloth(length: f32, center: Position, density: usize, elasticity: f32, total_mass: f32) -> Cloth {
    let density = density.max(2); // at least 2, otherwise we divide by 0 (and it makes no sense)
    let elasticity = elasticity.clamp(0.0, 1.0);

    let half = length / 2.0;
    let spacing = length / (density - 1) as f32;
    let diagonal = spacing * 2.0_f32.sqrt();

    //the total mass is shared equally, so the cloth weighs the same at any density
    let mass = total_mass / (density * density) as f32;

    let mut particles: Vec<Particle> = Vec::with_capacity(density * density);
    let mut springs: Vec<Spring> = Vec::new();
    let mut triangles: Vec<[usize; 3]> = Vec::with_capacity(2 * (density - 1) * (density - 1));

    //cloth modeled as a graph: vertices = particles, edges = springs

    //create grid
    for row in 0..density {
        for col in 0..density {
            let position = Position {
                x: center.x - half + col as f32 * spacing,
                y: center.y,
                z: center.z - half + row as f32 * spacing,
            };
            particles.push(Particle {
                position,
                previous_position: position,
                mass,
            });
        }
    }

    let index = |row: usize, col: usize| row * density + col;

    //create springs
    for row in 0..density {
        for col in 0..density {
            let i = index(row, col) as u32;

            //structural: adjacent neighbors
            if col + 1 < density {
                springs.push(Spring {
                    a: i,
                    b: index(row, col + 1) as u32,
                    rest_length: spacing,
                    kind: SpringKind::Structural,
                });
            }
            if row + 1 < density {
                springs.push(Spring {
                    a: i,
                    b: index(row + 1, col) as u32,
                    rest_length: spacing,
                    kind: SpringKind::Structural,
                });
            }

            //sher: diagonals
            if row + 1 < density && col + 1 < density {
                springs.push(Spring {
                    a: i,
                    b: index(row + 1, col + 1) as u32,
                    rest_length: diagonal,
                    kind: SpringKind::Shear,
                });
            }
            if row + 1 < density && col > 0 {
                springs.push(Spring {
                    a: i,
                    b: index(row + 1, col - 1) as u32,
                    rest_length: diagonal,
                    kind: SpringKind::Shear,
                });
            }

            //bend: two steps adiacent
            if col + 2 < density {
                springs.push(Spring {
                    a: i,
                    b: index(row, col + 2) as u32,
                    rest_length: 2.0 * spacing,
                    kind: SpringKind::Bend,
                });
            }
            if row + 2 < density {
                springs.push(Spring {
                    a: i,
                    b: index(row + 2, col) as u32,
                    rest_length: 2.0 * spacing,
                    kind: SpringKind::Bend,
                });
            }
        }
    }

    //create triangles, 2 for each square
    for row in 0..density - 1 {
        for col in 0..density - 1 {
            let a = index(row, col);
            let b = index(row, col + 1);
            let c = index(row + 1, col);
            let d = index(row + 1, col + 1);
            triangles.push([a, b, d]);
            triangles.push([a, d, c]);
        }
    }

    Cloth {
        particles,
        springs,
        triangles,
        elasticity,
    }
}