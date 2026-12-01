//! computes the string contrains of the cloth

use crate::entities::entities::Cloth;

pub fn satisfy_springs(cloth: &mut Cloth, stiffness: f32) {
    for spring in &cloth.springs {
        let ia = spring.a as usize;
        let ib = spring.b as usize;

        let a = cloth.particles[ia].position;
        let b = cloth.particles[ib].position;

        let dx = b.x - a.x;  //calculate the distances
        let dy = b.y - a.y;
        let dz = b.z - a.z;

        //computing the square root to find the factor for every particle is expensive --> since the stretch is quite low we never compute the square root and use tailor expansion of distance (sqr(r)) at point r = rest^2. 
        //we then insert the expansion of distance in 0.5*(1 − r / distance) and we get:
        //factor = (0.5 - rest_squared / (squared + rest_squared)) * stiffness
        let squared = dx * dx + dy * dy + dz * dz;
        let rest_squared = spring.rest_length * spring.rest_length;

        //if distance is not == 0, rest length correct proportionaly to stiftness and how much it is strecht
        let factor = (0.5 - rest_squared / (squared + rest_squared)) * stiffness;

        let pa = &mut cloth.particles[ia].position;
        pa.x += dx * factor;
        pa.y += dy * factor;
        pa.z += dz * factor;

        let pb = &mut cloth.particles[ib].position;
        pb.x -= dx * factor;
        pb.y -= dy * factor;
        pb.z -= dz * factor;
    }
}