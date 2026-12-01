# Cloth Simulation

A real-time 3D cloth simulation written in Rust. A square cloth falls onto a cube, drapes over its edges and settles on the floor, while wind and elasticity can be changed live from an on-screen control panel.

The physics is written from scratch; rendering and the window are handled by [macroquad](https://github.com/not-fl3/macroquad).

## Features

- Particle-based cloth with structural, shear and bend springs
- Verlet integration with position-based spring constraints
- Fixed physics time step (1/600 s), independent of the frame rate
- Collisions with the cube and the floor, including friction
- Gusting wind that travels across the cloth
- Smooth shaded surface rendering, or a wireframe view of the springs
- Physics and rendering run on separate threads

## Getting started

You need a recent Rust toolchain (edition 2024). Then:

```bash
git clone https://github.com/AntoGrgic49/cloth_simulation.git
cd cloth_simulation
cargo run --release
```

Always use `--release`: the debug build is many times slower and will not run in real time.

## Controls

A **Controls** panel in the top-left corner (it can be dragged by its title bar):

| Control | Effect |
|---|---|
| **wind** slider | Wind strength from -20 to 20, along the x axis. Negative values blow in the opposite direction. |
| **elasticity** slider | 0.0 = as stiff as possible, 1.0 = springs have no effect and the cloth falls apart. |
| **wireframe** checkbox | Switches between the shaded surface and the springs drawn as lines. |

The terminal prints how long physics and rendering take per frame.

## Configuration

The main parameters are constants at the top of `src/main.rs` and can be modified manually as desired:

| Constant | Meaning |
|---|---|
| `FPS` | Target frame rate |
| `START_WIND_STRENGTH` | Wind strength at start |
| `CLOTH_LENGTH` | Length of one side of the cloth |
| `CLOTH_CENTER` | Starting position of the cloth |
| `CLOTH_DENSITY` | Particles per side (total particles = density²) |
| `CLOTH_ELASTICITY` | Elasticity at start |
| `CLOTH_MASS` | Total mass, shared equally among all particles |

Solver settings (`MAX_PHYSICS_DT`, `CONSTRAINT_ITERATIONS`) are in `src/physics/simulation.rs`. A higher density or smaller time step gives a more detailed and accurate cloth, at a higher computational cost.

## How it works

**The cloth** is a square grid of particles connected by springs, modeled as a graph:

- *structural* springs between direct neighbors resist stretching
- *shear* springs along the diagonals keep the squares from skewing
- *bend* springs two particles apart resist sharp folds

**Each physics step:**

1. **Forces and movement.** Gravity and wind are applied, and each particle is moved with Verlet integration, which derives the velocity from the previous position instead of storing it.
2. **Constraints.** For every spring, the two particles are moved toward or away from each other to restore its rest length (position-based dynamics, Gauss-Seidel style). The square root in the distance calculation is replaced by Jakobsen's approximation.
3. **Collisions.** Particles inside the cube are pushed out through the nearest face; particles below the floor are lifted onto it. Friction slows sliding on contact.

The physics runs in steps of at most 1/600 s, with as many steps per frame as needed. Elasticity is defined in physical time (the fraction of a spring's stretch left after 1/60 s), so the cloth behaves the same at any frame rate.

**Rendering:** the cloth is drawn as a triangle mesh. A normal is computed for each particle from the surrounding triangles, and its brightness comes from simple diffuse lighting, giving smooth shading across the folds.

**Threading:** the physics runs on its own thread and computes the next frame while the main thread draws the current one. The two threads exchange settings and particle positions through channels.

## Project structure

```
src/
├── main.rs              window, main loop, physics thread, constants
├── entities/            cloth, particles and springs, and their creation
├── physics/
│   ├── forces.rs        gravity and wind
│   ├── integration.rs   Verlet integration
│   ├── constraints.rs   spring constraints
│   └── simulation.rs    time stepping and order of the physics steps
├── collision/
│   ├── cube.rs          cube collision
│   └── floor.rs         floor collision
└── rendering/
    └── renderer.rs      scene drawing, lighting and control panel
```

## License

This project is licensed under the [MIT License](LICENSE).